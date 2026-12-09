//! Frame-level phases of the zombie update: input, flow field, hordes/grid, loop context and tail.

use game::zombie::{HerdZombie, Noise};
use glam::Vec3;
use physics::PhysicsWorld;

use crate::zombies::types::FLOW_EVERY;
use crate::zombies::Zombies;

/// Everything the per-zombie loop reads that does not come from `Zombies` itself.
pub(super) struct LoopCtx<'a> {
    pub dt: f32,
    pub player: Option<Vec3>,
    pub facing: Vec3,
    pub effective_player: Option<Vec3>,
    pub noises: &'a [Noise],
    pub physics: &'a PhysicsWorld,
    pub player_unreachable: bool,
    pub player_in_safe_zone: bool,
    pub water_depth: Option<&'a dyn Fn(Vec3) -> f32>,
    pub terrain_height: Option<&'a dyn Fn(f32, f32) -> Option<f32>>,
    /// R88: true when wind or rain changes how noises are heard this frame.
    pub shaped: bool,
}

/// Mutable accumulators carried across the per-zombie loop.
pub(super) struct LoopAcc {
    pub nearby_buf: Vec<HerdZombie>,
    pub carried: Vec<Noise>,
    pub calls: Vec<crate::zombies::specials::PendingCall>,
    pub roll_state: u64,
    pub cpu_ai: f64,
    pub cpu_move: f64,
    pub cpu_anim: f64,
}

impl LoopAcc {
    pub(super) fn new(nearby_buf: Vec<HerdZombie>, roll_state: u64) -> Self {
        Self {
            nearby_buf,
            carried: Vec::new(),
            calls: Vec::new(),
            roll_state,
            cpu_ai: 0.0,
            cpu_move: 0.0,
            cpu_anim: 0.0,
        }
    }
}

impl Zombies {
    /// Advances the frame clock and stored flags, runs the influence pass and returns the
    /// player target the rest of the frame uses.
    pub(super) fn begin_frame(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        noises: &[Noise],
        player_unreachable: bool,
        player_in_safe_zone: bool,
    ) -> Option<Vec3> {
        self.frame_index = self.frame_index.wrapping_add(1);
        self.game_time += dt as f64;
        self.player_unreachable = player_unreachable;
        self.player_in_safe_zone = player_in_safe_zone;

        let effective_player = if player_in_safe_zone { None } else { player };
        self.influence_frame(dt, effective_player, noises);
        effective_player
    }

    /// Rebuilds (or scans) the flow field on its timer.
    pub(super) fn update_flow(
        &mut self,
        dt: f32,
        effective_player: Option<Vec3>,
        player: Option<Vec3>,
        physics: &PhysicsWorld,
    ) {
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
    }

    /// Updates active hordes, the spatial grid and the recent corpse buffer.
    pub(super) fn update_hordes_and_grid(&mut self) {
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
    }

    /// Ragdolls, corpses and the HUD event tracker after the zombie loop.
    pub(super) fn finish_frame(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        physics: &PhysicsWorld,
        frame: &mut crate::zombies::types::ZombieFrame,
    ) {
        self.step_acid(dt, player, physics, frame);
        self.ragdoll_frame(dt, player, physics);
        let life = self.ragdolls.corpse_seconds();
        self.list.retain(|z| z.dead_for < life);
        self.gore_frame(dt);

        self.tracker.evaluate(
            self.hordes.hordes(),
            &self.list,
            player,
            self.player_in_safe_zone,
            self.camp_center,
            self.camp_wall_radius,
            60.0, // data: hud.json horde_events near_distance_m
            30.0, // data: hud.json horde_events special_seen_distance_m
            5,    // data: hud.json horde_events horde_min_size
            &mut frame.events,
        );
    }

    /// V10 Z1: steps the spitters' acid blobs and puddles. A landed blob becomes a puddle; the
    /// puddles hurt the player (the caller applies `acid_player_dps` / `acid_player_hit`) and the
    /// zombies standing in them.
    fn step_acid(
        &mut self,
        dt: f32,
        player: Option<Vec3>,
        physics: &PhysicsWorld,
        frame: &mut crate::zombies::types::ZombieFrame,
    ) {
        self.acid_blobs.append(&mut frame.acid_blobs);
        let mut landed = Vec::new();
        self.acid_blobs.retain_mut(|blob| {
            let (_, is_landed) = blob.step(dt);
            if is_landed {
                landed.push(blob.splash());
            }
            !is_landed
        });
        for mut splash in landed {
            // The puddle sits on the ground, even when the blob was aimed at a jumping player.
            if let Some(y) = physics.ground_height(splash.pos.x, splash.pos.z) {
                splash.pos.y = y;
            }
            self.acid.spawn(splash);
            frame.acid_splashes.push(splash);
        }
        self.acid.update(dt);
        if let Some(p) = player {
            frame.acid_player_dps = self.acid.damage_at(p).0;
            frame.acid_player_hit = frame
                .acid_splashes
                .iter()
                .filter(|s| s.hits(p))
                .map(|s| s.damage)
                .sum();
        }
        for z in &mut self.list {
            if z.health.is_dead() {
                continue;
            }
            let (_, zombie_dps) = self.acid.damage_at(z.position);
            if zombie_dps > 0.0 {
                let mut info = game::DamageInfo::new(zombie_dps * dt);
                info.damage_type = "acid".to_string();
                z.health.take_damage(info);
            }
        }
    }
}
