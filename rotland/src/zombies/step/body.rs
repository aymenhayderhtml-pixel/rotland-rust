//! The per-zombie loop body, cut into schedule, brain, specials, movement and animation phases.

use std::time::Instant;

use game::far_lod::{advance_schedule, kinematic_step, FarStepDecision};
use game::zombie::{AnimClip, BrainInput, Noise};
use glam::{Vec2, Vec3};

use super::frame::{LoopAcc, LoopCtx};
use super::ground_lift::lift_target;
use super::{flat, ms_since};
use crate::zombies::specials::{self, PendingCall};
use crate::zombies::types::{resolved_clip_name, ZombieFrame, GRAVITY};
use crate::zombies::Zombies;

impl Zombies {
    /// Runs one frame of the per-zombie loop and records the phase timings.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn run_zombie_loop(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        noises: &[Noise],
        physics: &physics::PhysicsWorld,
        player_unreachable: bool,
        player_in_safe_zone: bool,
        water_depth: Option<&dyn Fn(Vec3) -> f32>,
        terrain_height: Option<&dyn Fn(f32, f32) -> Option<f32>>,
        effective_player: Option<Vec3>,
        frame: &mut ZombieFrame,
    ) {
        let mut acc = LoopAcc::new(
            std::mem::take(&mut self.nearby_buf),
            (self.game_time.to_bits() ^ self.rng) | 1,
        );
        let facing = self.player_facing;

        Self::tick_hit_flash(&mut self.list, dt);
        Self::tick_shove(&mut self.list, &self.shove_cfg, dt);
        self.influence_breaches(dt);

        // R88: sound from each zombie's place: downwind farther, upwind shorter, rain muffles (per zombie copy)
        let shaped = self.noise_muffle > 0.0 || self.wind.length() >= self.wind_cfg.min_wind_mps;
        let ctx = LoopCtx {
            dt,
            player,
            facing,
            effective_player,
            noises,
            physics,
            player_unreachable,
            player_in_safe_zone,
            water_depth,
            terrain_height,
            shaped,
        };

        for i in 0..self.list.len() {
            self.step_zombie(i, &ctx, &mut acc, frame);
        }

        for (name, ms) in [("zombie AI", acc.cpu_ai), ("zombie moves", acc.cpu_move), ("zombie anim", acc.cpu_anim)] {
            engine::timing::record_phase(name, ms);
        }
        specials::apply_calls(&mut self.list, &acc.calls);

        self.nearby_buf = std::mem::take(&mut acc.nearby_buf);
    }

    /// One zombie: schedule, brain, specials, move, animate.
    fn step_zombie(&mut self, i: usize, ctx: &LoopCtx, acc: &mut LoopAcc, frame: &mut ZombieFrame) {
        let dead = self.list[i].health.is_dead();
        let pile_ov = self.pile_overrides.get(&self.list[i].id).copied();
        let Some((step_dt, is_far)) = self.schedule(i, ctx, dead, pile_ov.is_some(), frame) else {
            return;
        };

        let mut out = self.run_brain(i, ctx, acc, step_dt, is_far, dead);
        self.run_specials(i, ctx, acc, step_dt, dead, &mut out, frame);
        self.move_step(i, ctx, acc, step_dt, is_far, dead, pile_ov, &mut out);
        self.anim_step(i, step_dt, dead, &out, acc);
    }

    /// Decides whether this zombie steps this frame, or only refreshes its last output.
    fn schedule(
        &mut self,
        i: usize,
        ctx: &LoopCtx,
        dead: bool,
        has_pile_override: bool,
        frame: &mut ZombieFrame,
    ) -> Option<(f32, bool)> {
        let z = &mut self.list[i];
        let dist_xz = ctx.player.map(|p| Vec2::new(z.position.x - p.x, z.position.z - p.z).length());
        let force_step = dead
            || z.pending_hit.is_some()
            || z.idle_lock_timer > 0.0
            || has_pile_override
            || z.always_step;
        match advance_schedule(
            &mut z.is_far,
            &mut z.far_dt_acc,
            dist_xz,
            ctx.dt,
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
                specials::maybe_bloater_burst(z, false, frame);
                None
            }
            FarStepDecision::Step { dt: s_dt, is_far } => Some((s_dt, is_far)),
        }
    }

    /// Builds the brain input, runs the brain and applies horde steering.
    fn run_brain(
        &mut self,
        i: usize,
        ctx: &LoopCtx,
        acc: &mut LoopAcc,
        step_dt: f32,
        is_far: bool,
        dead: bool,
    ) -> game::zombie::BrainOutput {
        let t_ai = Instant::now();
        let z = &mut self.list[i];
        z.brain.set_player_facing(ctx.facing);
        z.brain.set_hunt_goal(self.influence.hunt_goal(z.position));
        z.brain.set_far_kinematic(is_far);
        // V3 W4: Keen zombies have better senses: the notice range is multiplied by their notice mult.
        let notice = self.adapt.get(&z.id).map_or(1.0, |t| t.notice_mult);
        z.brain
            .set_player_visibility((self.player_visibility * notice).clamp(0.0, 1.0));
        if notice > 1.0
            && let Some(player) = ctx.effective_player
        {
            // The brain clamps visibility at 1, so a keen zombie also wakes up inside its wider range.
            let sight = self.defs.get(&z.kind).map_or(0.0, |d| d.sight_range) * notice;
            let (dx, dz) = (z.position.x - player.x, z.position.z - player.z);
            let idle = !matches!(
                z.brain.state(),
                game::zombie::ZombieState::Chase | game::zombie::ZombieState::Attack
            );
            if idle
                && dx * dx + dz * dz <= sight * sight
                && specials::sight_clear(ctx.physics, z.position, player)
            {
                z.brain.alert_chase(player);
            }
        }
        z.brain.set_night_chase(self.night_speed_mult, self.night_hearing_mult);
        if !is_far {
            self.spatial_grid.query_nearby(z.position, &mut acc.nearby_buf);
        } else {
            acc.nearby_buf.clear();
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
            target: ctx.effective_player,
            heard: if ctx.shaped && !ctx.noises.is_empty() {
                acc.carried.clear();
                acc.carried.extend(ctx.noises.iter().map(|n| Noise {
                    position: n.position,
                    radius: n.radius
                        * self.wind_cfg.noise_factor(self.wind, flat(n.position), flat(z.position))
                        * (1.0 - self.noise_muffle),
                }));
                &acc.carried
            } else {
                ctx.noises
            },
            flow_dir: ctx.effective_player.and_then(|_| self.flow.direction(z.position)),
            took_damage: took_hit,
            is_dead: dead,
            world: ctx.physics,
            nearby_zombies: &acc.nearby_buf,
            corpses: &self.corpse_buf,
            target_unreachable: ctx.player_unreachable,
            leg_hit: is_leg_hit,
            player_in_safe_zone: ctx.player_in_safe_zone,
            water_depth: ctx.water_depth,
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
        acc.cpu_ai += ms_since(t_ai);
        out
    }

    /// Idle lock, special-zombie step, bloater burst, bite and scream routing.
    #[allow(clippy::too_many_arguments)]
    fn run_specials(
        &mut self,
        i: usize,
        ctx: &LoopCtx,
        acc: &mut LoopAcc,
        step_dt: f32,
        dead: bool,
        out: &mut game::zombie::BrainOutput,
        frame: &mut ZombieFrame,
    ) {
        let z = &mut self.list[i];
        if z.idle_lock_timer > 0.0 && !dead {
            // Showcase spawns (`--spawn-zombie`) stand still for a few seconds (R32-07).
            z.idle_lock_timer = (z.idle_lock_timer - step_dt).max(0.0);
            out.velocity = Vec3::ZERO;
            out.yaw = z.yaw;
            out.anim = AnimClip::Idle;
            out.attack_hit = None;
            out.scream = false;
        } else if let (Some(cfg), Some(p), false, true) =
            (self.special_cfg.as_deref(), ctx.effective_player, dead, z.special.is_some())
        {
            let roll = specials::next_roll(&mut acc.roll_state);
            specials::step(z, cfg, ctx.physics, p, step_dt, roll, out, frame, &mut acc.calls);
        }
        specials::maybe_bloater_burst(z, false, frame);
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
                acc.calls.push(PendingCall {
                    source: z.id,
                    origin: z.position,
                    target: ctx.effective_player.unwrap_or(z.position),
                    radius: specials::LEGACY_CALL_RADIUS,
                    max: usize::MAX,
                });
            }
        }
    }

    /// Moves one zombie: pile override, far kinematic LOD or the near mover.
    #[allow(clippy::too_many_arguments)]
    fn move_step(
        &mut self,
        i: usize,
        ctx: &LoopCtx,
        acc: &mut LoopAcc,
        step_dt: f32,
        is_far: bool,
        dead: bool,
        pile_ov: Option<game::horde_tactics::PilePoseOverride>,
        out: &mut game::zombie::BrainOutput,
    ) {
        let z = &mut self.list[i];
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
            let fallback_height = |x: f32, z_pos: f32| ctx.physics.ground_height(x, z_pos);
            let height_fn: &dyn Fn(f32, f32) -> Option<f32> =
                ctx.terrain_height.unwrap_or(&fallback_height);
            let moved = kinematic_step(
                z.position,
                walk,
                step_dt,
                &self.far_cfg,
                &mut |p| flow.is_cell_blocked(ctx.physics, p),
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
            let moved = mover.move_and_slide(ctx.physics, z.position, wanted, step_dt);
            specials::note_wall(z, walk, moved.position, step_dt);
            z.position = moved.position;
            z.velocity = moved.velocity;
            z.on_floor = moved.on_floor;
            let (x, zp) = (z.position.x, z.position.z);
            let terrain = ctx.terrain_height.and_then(|h| h(x, zp));
            // Only a zombie with nothing under it: one on subway stairs stands below the street on purpose.
            if !z.on_floor && let Some(y) = lift_target(z.position.y, terrain, || ctx.physics.ground_height(x, zp)) {
                z.position.y = y;
                z.velocity.y = 0.0;
                z.on_floor = true;
            }
        }
        acc.cpu_move += ms_since(t_move);
    }

    /// Applies yaw, clip changes, animation rate/fade and the dead timer.
    fn anim_step(
        &mut self,
        i: usize,
        step_dt: f32,
        dead: bool,
        out: &game::zombie::BrainOutput,
        acc: &mut LoopAcc,
    ) {
        let z = &mut self.list[i];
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
        acc.cpu_anim += ms_since(t_anim);
        if dead {
            z.dead_for += step_dt;
        }
    }
}
