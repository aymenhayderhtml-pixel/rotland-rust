//! Per-frame zombie simulation loop, split out of `mod.rs` with R81 far-zombie kinematic LOD.

use std::time::Instant;

use game::far_lod::{advance_schedule, kinematic_step, FarStepDecision};
use game::zombie::{AnimClip, BrainInput, HerdZombie, Noise};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;

use super::specials::{self, PendingCall};
use super::types::{resolved_clip_name, ZombieFrame, FLOW_EVERY, GRAVITY};
use super::Zombies;

impl Zombies {
    /// Runs every brain and body for one frame using stored safe zone / unreachable settings.
    pub fn update(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        noises: &[Noise],
        physics: &PhysicsWorld,
    ) -> ZombieFrame {
        let unreachable = self.player_unreachable;
        let safe = self.player_in_safe_zone;
        self.update_world(dt, player, noises, physics, unreachable, safe, None, None)
    }

    /// Full update taking explicit unreachable/safe-zone flags, lake water depth, and fast terrain sampler.
    #[allow(clippy::too_many_arguments)]
    pub fn update_world(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        noises: &[Noise],
        physics: &PhysicsWorld,
        player_unreachable: bool,
        player_in_safe_zone: bool,
        water_depth: Option<&dyn Fn(Vec3) -> f32>,
        terrain_height: Option<&dyn Fn(f32, f32) -> Option<f32>>,
    ) -> ZombieFrame {
        let mut frame = ZombieFrame::default();
        self.frame_index = self.frame_index.wrapping_add(1);
        self.game_time += dt as f64;
        self.player_unreachable = player_unreachable;
        self.player_in_safe_zone = player_in_safe_zone;

        let effective_player = if player_in_safe_zone { None } else { player };
        self.influence_frame(dt, effective_player, noises);

        self.flow_timer -= dt;
        if self.flow_timer <= 0.0 {
            if let Some(p) = effective_player {
                self.flow.rebuild(physics, p);
                self.flow_timer = FLOW_EVERY;
            } else if let Some(p) = player {
                self.flow.scan_only(physics, p);
                self.flow_timer = FLOW_EVERY;
            }
        }

        // 0. Update active hordes
        self.hordes.remove_dead_with(|id| {
            self.list.iter().any(|z| z.id == id && !z.health.is_dead())
        });
        for horde in self.hordes.hordes_mut() {
            if let Some(leader) = self.list.iter().find(|z| z.id == horde.leader && !z.health.is_dead()) {
                horde.set_leader_pos(leader.position);
            }
        }
        self.hordes.merge_meeting(self.defs.behaviour.horde_spacing * 4.0);

        // 1. Rebuild spatial grid of active zombies once per frame into reused buffer
        self.spatial_grid.clear();
        for z in &self.list {
            if !z.health.is_dead() {
                let walk = z.last_out.map_or(Vec3::ZERO, |o| o.velocity);
                self.spatial_grid.insert(
                    HerdZombie::new(z.position, z.brain.state(), z.brain.last_seen()).with_velocity(walk),
                );
            }
        }

        // 2. Collect recent corpse positions into reused buffer
        self.corpses.recent_positions(
            self.defs.behaviour.corpse_spot_seconds,
            self.game_time,
            &mut self.corpse_buf,
        );

        let mut nearby_buf = std::mem::take(&mut self.nearby_buf);
        let facing = self.player_facing;
        let mut calls: Vec<PendingCall> = Vec::new();
        let mut roll_state = (self.game_time.to_bits() ^ self.rng) | 1;

        Self::tick_hit_flash(&mut self.list, dt);
        Self::tick_shove(&mut self.list, &self.shove_cfg, dt);
        self.influence_breaches(dt);
        let (mut cpu_ai, mut cpu_move, mut cpu_anim) = (0.0f64, 0.0f64, 0.0f64);

        // R88: sound from each zombie's place: downwind farther, upwind shorter, rain muffles (per zombie copy)
        let shaped = self.noise_muffle > 0.0 || self.wind.length() >= self.wind_cfg.min_wind_mps;
        let mut carried: Vec<Noise> = Vec::new();
        for z in &mut self.list {
            let dead = z.health.is_dead();
            let dist_xz = player.map(|p| Vec2::new(z.position.x - p.x, z.position.z - p.z).length());
            let pile_ov = self.pile_overrides.get(&z.id).copied();
            let force_step =
                dead || z.pending_hit.is_some() || z.idle_lock_timer > 0.0 || pile_ov.is_some();
            let (step_dt, is_far) = match advance_schedule(
                &mut z.is_far,
                &mut z.far_dt_acc,
                dist_xz,
                dt,
                self.frame_index,
                z.id,
                force_step,
                &self.far_cfg,
            ) {
                FarStepDecision::Skip => {
                    if let Some(last) = z.last_out.as_mut() {
                        last.attack_hit = None;
                        last.scream = false;
                        last.teleport = None;
                    }
                    specials::maybe_bloater_burst(z, false, &mut frame);
                    continue;
                }
                FarStepDecision::Step { dt: s_dt, is_far } => (s_dt, is_far),
            };

            let t_ai = Instant::now();
            z.brain.set_player_facing(facing);
            z.brain.set_hunt_goal(self.influence.hunt_goal(z.position));
            z.brain.set_far_kinematic(is_far);
            if !is_far {
                self.spatial_grid.query_nearby(z.position, &mut nearby_buf);
            } else {
                nearby_buf.clear();
            }

            let took_hit = z.pending_hit.take();
            let is_leg_hit = took_hit.as_ref().is_some_and(|h| h.leg_hit);
            let horde_steer = self
                .hordes
                .hordes()
                .iter()
                .find(|h| h.contains(z.id))
                .map(|h| h.steer_member(z.id, z.position, |pos| self.flow.direction(pos)));
            z.brain.set_horde_steer(horde_steer);

            let input = BrainInput {
                position: z.position,
                yaw: z.yaw,
                on_floor: z.on_floor,
                target: effective_player,
                heard: if shaped && !noises.is_empty() {
                    carried.clear();
                    carried.extend(noises.iter().map(|n| Noise {
                        position: n.position,
                        radius: n.radius
                            * self.wind_cfg.noise_factor(self.wind, flat(n.position), flat(z.position))
                            * (1.0 - self.noise_muffle),
                    }));
                    &carried
                } else {
                    noises
                },
                flow_dir: effective_player.and_then(|_| self.flow.direction(z.position)),
                took_damage: took_hit,
                is_dead: dead,
                world: physics,
                nearby_zombies: &nearby_buf,
                corpses: &self.corpse_buf,
                target_unreachable: player_unreachable,
                leg_hit: is_leg_hit,
                player_in_safe_zone,
                water_depth,
            };
            let mut out = z.brain.update(&input, step_dt);
            if z.herd_route.is_some()
                && !dead
                && matches!(
                    z.brain.state(),
                    game::zombie::ZombieState::Idle | game::zombie::ZombieState::Wander
                )
                && let Some(h) = self.hordes.hordes().iter().find(|h| h.contains(z.id))
            {
                let steer = h.steer_member(z.id, z.position, |_| None);
                out.velocity = steer;
                out.anim = AnimClip::Walk;
                if steer.x * steer.x + steer.z * steer.z > 1e-4 {
                    out.yaw = (-steer.x).atan2(-steer.z);
                }
            }
            z.last_out = Some(out);
            cpu_ai += ms_since(t_ai);

            if z.idle_lock_timer > 0.0 && !dead {
                // Showcase spawns (`--spawn-zombie`) stand still for a few seconds (R32-07).
                z.idle_lock_timer = (z.idle_lock_timer - step_dt).max(0.0);
                out.velocity = Vec3::ZERO;
                out.yaw = z.yaw;
                out.anim = AnimClip::Idle;
                out.attack_hit = None;
                out.scream = false;
            } else if let (Some(cfg), Some(p), false, true) =
                (self.special_cfg.as_deref(), effective_player, dead, z.special.is_some())
            {
                let roll = specials::next_roll(&mut roll_state);
                specials::step(z, cfg, physics, p, step_dt, roll, &mut out, &mut frame, &mut calls);
            }
            specials::maybe_bloater_burst(z, false, &mut frame);
            if let Some(bite) = out.attack_hit {
                frame.bites.push(bite);
            }
            if out.scream {
                frame.noises.push(Noise {
                    position: z.position,
                    radius: self.defs.behaviour.scream_alert_radius,
                });
                frame.screams.push(z.position);
                if z.kind == "screamer" || z.brain.is_screamer() {
                    calls.push(PendingCall {
                        source: z.id,
                        origin: z.position,
                        target: effective_player.unwrap_or(z.position),
                        radius: specials::LEGACY_CALL_RADIUS,
                        max: usize::MAX,
                    });
                }
            }

            let walk = if dead {
                Vec3::ZERO
            } else {
                Vec3::new(out.velocity.x, 0.0, out.velocity.z)
            };
            z.knock *= (1.0 - 6.0 * step_dt).max(0.0);

            let t_move = Instant::now();
            if let Some(ov) = pile_ov
                && !dead
            {
                z.position = ov.position;
                z.velocity = Vec3::ZERO;
                z.on_floor = false;
                out.yaw = ov.yaw;
                out.anim = if ov.crossing {
                    AnimClip::Walk
                } else {
                    AnimClip::Bang
                };
            } else if is_far && !dead && z.knock.length_squared() < 1e-4 {
                let flow = &mut self.flow;
                let fallback_height = |x: f32, z_pos: f32| physics.ground_height(x, z_pos);
                let height_fn: &dyn Fn(f32, f32) -> Option<f32> =
                    terrain_height.unwrap_or(&fallback_height);
                let moved = kinematic_step(
                    z.position,
                    walk,
                    step_dt,
                    &self.far_cfg,
                    &mut |p| flow.is_cell_blocked(physics, p),
                    height_fn,
                );
                specials::note_wall(z, walk, moved.position, step_dt);
                z.position = moved.position;
                z.velocity = moved.velocity;
                z.on_floor = moved.on_floor;
            } else {
                let fall = if z.on_floor {
                    -1.0
                } else {
                    z.velocity.y - GRAVITY * step_dt
                };
                let wanted = walk + z.knock + Vec3::new(0.0, fall, 0.0);
                let mover = if z.brain.is_crawler() {
                    &self.crawler_mover
                } else {
                    &self.mover
                };
                let moved = mover.move_and_slide(physics, z.position, wanted, step_dt);
                specials::note_wall(z, walk, moved.position, step_dt);
                z.position = moved.position;
                z.velocity = moved.velocity;
                z.on_floor = moved.on_floor;
            }
            cpu_move += ms_since(t_move);

            z.yaw = out.yaw;
            let t_anim = Instant::now();
            let prev_anim = z.anim;
            if out.anim != z.anim {
                z.anim = out.anim;
                z.anim_time = if game::zombie::variation::keeps_phase(out.anim) {
                    z.anim_phase
                } else {
                    0.0
                };
            }
            z.anim_time += step_dt;
            let look = &self.looks[z.look];
            let name = resolved_clip_name(z, look);
            let speed = Vec2::new(z.velocity.x, z.velocity.z).length();
            let rate = self.anim_cfg.ref_speed(name).map_or(1.0, |ref_s| {
                game::zombie::anim_fade::locomotion_rate(speed, ref_s, &self.anim_cfg)
            });
            let fade_secs = self.anim_cfg.fade_seconds_for(prev_anim, z.anim);
            z.fade.update(step_dt, game::zombie::anim_fade::clip_key(name), rate, fade_secs);
            cpu_anim += ms_since(t_anim);
            if dead {
                z.dead_for += step_dt;
            }
        }

        for (name, ms) in [("zombie AI", cpu_ai), ("zombie moves", cpu_move), ("zombie anim", cpu_anim)] {
            engine::timing::record_phase(name, ms);
        }
        specials::apply_calls(&mut self.list, &calls);

        self.nearby_buf = nearby_buf;
        self.ragdoll_frame(dt, player, physics);
        let life = self.ragdolls.corpse_seconds();
        self.list.retain(|z| z.dead_for < life);
        self.gore_frame(dt);

        self.tracker.evaluate(
            self.hordes.hordes(),
            &self.list,
            player,
            player_in_safe_zone,
            self.camp_center,
            self.camp_wall_radius,
            60.0, // data: hud.json horde_events near_distance_m
            30.0, // data: hud.json horde_events special_seen_distance_m
            5,    // data: hud.json horde_events horde_min_size
            &mut frame.events,
        );

        frame
    }
}

/// Milliseconds since `start` (R79 CPU timers for the benchmark's per-phase split).
fn ms_since(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// R88: the ground-plane (x, z) point of a position.
fn flat(p: Vec3) -> glam::Vec2 {
    glam::Vec2::new(p.x, p.z)
}
