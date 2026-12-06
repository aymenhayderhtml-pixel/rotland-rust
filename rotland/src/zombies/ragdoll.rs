//! Ragdoll frame steps (R86): admits near zombies killed by a hit, steps the bodies, freezes
//! settled ones into corpses and keeps the corpse cap. Rules: `game::ragdoll`; state: `ragdoll_state.rs`.

use std::collections::HashSet;
use std::time::Instant;

use game::ragdoll::{corpses_to_drop, joint_anchors, joint_globals, joint_offsets, plan_segments_omitting, RagdollConfig, SettleTracker};
use game::zombie::AnimClip;
use glam::{Mat4, Quat, Vec2, Vec3};
use physics::{RagdollGround, RagdollSeg};

use super::ragdoll_state::RagdollBody;
use super::rendering::DIE_HOLD_EPSILON;
use super::types::resolved_clip_name;
use super::Zombies;

impl Zombies {
    /// One ragdoll step per frame, after the zombies moved: admit, step the bodies, read poses,
    /// freeze settled bodies, prune removed zombies and keep the corpse cap.
    pub(super) fn ragdoll_frame(&mut self, dt: f32, player: Option<Vec3>, terrain: &physics::PhysicsWorld) {
        let Some(cfg) = self.ragdolls.cfg.clone() else {
            return;
        };
        let t0 = Instant::now();
        self.ragdoll_admit(&cfg, player, terrain);
        if dt > 0.0 && self.ragdolls.world.live() > 0 {
            self.ragdolls.world.step(dt);
            self.ragdolls.pool.tick(dt);
        }
        self.ragdoll_read(&cfg, dt);
        self.ragdoll_prune(&cfg);
        engine::timing::record_phase("ragdoll", t0.elapsed().as_secs_f64() * 1000.0);
    }

    /// Dead zombies killed this frame near the player get a body (if there is room in the cap).
    fn ragdoll_admit(&mut self, cfg: &RagdollConfig, player: Option<Vec3>, terrain: &physics::PhysicsWorld) {
        let cap = self.ragdolls.pool.cap();
        for i in 0..self.list.len() {
            let Some(impulse) = self.list[i].death_impulse.take() else {
                continue;
            };
            let z = &self.list[i];
            let near = player.is_some_and(|p| Vec2::new(z.position.x - p.x, z.position.z - p.z).length() <= cfg.near_distance_m);
            if cap == 0 || z.is_far || !near {
                continue;
            }
            let zid = z.id;
            let Some((body, globals)) = self.ragdoll_spawn(i, impulse, cfg, terrain) else {
                continue;
            };
            self.ragdolls.bodies.insert(zid, body);
            self.ragdolls.poses.insert(zid, globals);
            if let Some(oldest) = self.ragdolls.pool.admit(zid) {
                self.ragdolls.freeze(oldest);
            }
        }
    }

    /// Builds the body of zombie `i` from its current pose. None if the rig lacks a bone or the
    /// physics world refuses (the zombie then keeps the cheap death).
    fn ragdoll_spawn(&mut self, i: usize, impulse: Vec3, cfg: &RagdollConfig, terrain: &physics::PhysicsWorld) -> Option<(RagdollBody, Vec<Mat4>)> {
        let z = &self.list[i];
        let look = &self.looks[z.look];
        let name = resolved_clip_name(z, look);
        let clip = look.clip(name).or_else(|| look.clip("idle"))?;
        let t = if z.anim == AnimClip::Die {
            z.fade.time().min(clip.duration - DIE_HOLD_EPSILON).max(0.0)
        } else {
            z.fade.time()
        };
        let local = look.rig.local_pose(clip, t);
        let globals_local = look.rig.globals(&local);
        // R87: segments of lost limbs (and whatever hangs off them) are left out of the body.
        let lost_names: Vec<String> = self
            .gore
            .per
            .get(&z.id)
            .map(|g| g.limbs.lost.iter().flat_map(|l| l.cut.subtree.iter().map(|&j| look.rig.joint_names()[j].clone())).collect())
            .unwrap_or_default();
        let plan = plan_segments_omitting(cfg, &|n: &str| look.rig.joint_index(n).map(|j| globals_local[j].w_axis.truncate()), &|n: &str| {
            lost_names.iter().any(|o| o == n)
        })?;

        let yaw_rot = Quat::from_rotation_y(z.yaw);
        let model = Mat4::from_translation(z.position) * Mat4::from_rotation_y(z.yaw);
        let segs: Vec<RagdollSeg> = plan
            .iter()
            .map(|p| RagdollSeg {
                center: z.position + yaw_rot.mul_vec3(p.center),
                rot: yaw_rot * p.rot,
                half_len: p.half_len,
                radius: p.radius,
                mass: p.mass,
                parent: p.parent,
                parent_anchor: p.parent_anchor,
                child_anchor: p.child_anchor,
                limit_rad: p.limit_rad,
            })
            .collect();
        let seg_world: Vec<Mat4> = segs.iter().map(|s| Mat4::from_rotation_translation(s.rot, s.center)).collect();
        let anchors = joint_anchors(look.rig.joint_names(), look.rig.parents(), &plan);
        let globals_world: Vec<Mat4> = globals_local.iter().map(|g| model * *g).collect();
        let offsets = joint_offsets(&seg_world, &anchors, &globals_world);

        // The hit pushes the pelvis; strong hits (shotgun, explosion) push harder. Speeds are capped.
        let pelvis_mass = plan[0].mass;
        let strong = impulse.length() >= cfg.strong_knock_m;
        let scale = cfg.impulse_scale * if strong { cfg.strong_impulse_scale } else { 1.0 };
        let kick_dv = (impulse * scale / pelvis_mass).clamp_length_max(cfg.max_speed_ms);
        let linear = z.velocity.clamp_length_max(cfg.max_speed_ms);
        let ground = ground_grid(cfg, terrain, z.position);
        let phys = self.ragdolls.world.spawn(&segs, &ground, linear, kick_dv * pelvis_mass)?;
        let body = RagdollBody::Active { phys, anchors, offsets, settle: SettleTracker::default() };
        Some((body, globals_world))
    }

    /// Steps the settle timers and stores every live body's joint pose. Settled bodies freeze.
    fn ragdoll_read(&mut self, cfg: &RagdollConfig, dt: f32) {
        let mut to_freeze = Vec::new();
        {
            let sys = &mut self.ragdolls;
            for (&zid, body) in sys.bodies.iter_mut() {
                let RagdollBody::Active { phys, anchors, offsets, settle } = body else {
                    continue;
                };
                let segs = sys.world.segment_matrices(*phys);
                sys.poses.insert(zid, joint_globals(&segs, anchors, offsets));
                let speed = sys.world.max_speed(*phys);
                if settle.step(dt, speed, cfg.settle_speed_ms, cfg.settle_seconds, cfg.max_ragdoll_seconds) {
                    to_freeze.push(zid);
                }
            }
        }
        for zid in to_freeze {
            self.ragdolls.freeze(zid);
        }
    }

    /// Drops ragdolls of zombies that left the list, and ends the oldest corpses above the cap.
    fn ragdoll_prune(&mut self, cfg: &RagdollConfig) {
        if !self.ragdolls.poses.is_empty() {
            let alive: HashSet<u64> = self.list.iter().map(|z| z.id).collect();
            let gone: Vec<u64> = self.ragdolls.poses.keys().filter(|k| !alive.contains(k)).copied().collect();
            for id in gone {
                self.ragdolls.freeze(id);
                self.ragdolls.bodies.remove(&id);
                self.ragdolls.poses.remove(&id);
            }
        }
        let dead: Vec<(u64, f32)> = self.list.iter().filter(|z| z.health.is_dead()).map(|z| (z.id, z.dead_for)).collect();
        if dead.len() > cfg.corpse_cap {
            let life = self.ragdolls.corpse_seconds();
            for id in corpses_to_drop(&dead, cfg.corpse_cap) {
                if let Some(z) = self.list.iter_mut().find(|z| z.id == id) {
                    z.dead_for = life;
                }
            }
        }
    }
}

/// Terrain heights under the body: a square of samples around `at` (the ground under a zombie
/// that is not on the terrain, e.g. no hit, uses its own feet height).
fn ground_grid(cfg: &RagdollConfig, terrain: &physics::PhysicsWorld, at: Vec3) -> RagdollGround {
    let n = cfg.ground_size();
    let cell = cfg.ground_cell_m;
    let origin = [at.x - cfg.ground_half_m, at.z - cfg.ground_half_m];
    let mut heights = Vec::with_capacity(n * n);
    for j in 0..n {
        for i in 0..n {
            let x = origin[0] + i as f32 * cell;
            let z = origin[1] + j as f32 * cell;
            heights.push(terrain.ground_height(x, z).unwrap_or(at.y));
        }
    }
    RagdollGround { origin, cell_m: cell, size: n, heights }
}
