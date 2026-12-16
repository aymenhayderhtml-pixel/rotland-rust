//! Per-frame zombie simulation loop, split out of `mod.rs` with R81 far-zombie kinematic LOD.

use std::time::Instant;

use game::zombie::Noise;
use glam::Vec3;
use physics::PhysicsWorld;

use super::types::ZombieFrame;
use super::Zombies;

mod body;
mod frame;
mod ground_lift;
mod night_chase_glue;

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
        let effective_player = self.begin_frame(
            dt,
            player,
            noises,
            player_unreachable,
            player_in_safe_zone,
        );
        self.update_flow(dt, effective_player, player, physics);
        self.update_hordes_and_grid();
        self.run_zombie_loop(
            dt,
            player,
            noises,
            physics,
            player_unreachable,
            player_in_safe_zone,
            water_depth,
            terrain_height,
            effective_player,
            &mut frame,
        );
        self.finish_frame(dt, player, physics, &mut frame);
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
