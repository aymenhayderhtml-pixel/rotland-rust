//! The scripted pull-up onto a ledge.

use glam::Vec3;
use physics::PhysicsWorld;

use super::MANTLE_CLIP;
use super::config::MantleConfig;
use super::probe::{MantlePlan, find_mantle};
use crate::player::Player;

/// Part of the pull-up spent rising before moving forward onto the ledge. // new: DECISIONS 2026-12-09
const RISE_FRACTION: f32 = 0.6;

/// Active mantle movement state for the player.
#[derive(Clone, Debug, Default)]
pub struct MantleState {
    plan: Option<MantlePlan>,
    elapsed: f32,
    forward: Vec3,
    speed_after: f32,
}

impl MantleState {
    /// True while a scripted mantle is in progress.
    pub fn is_active(&self) -> bool {
        self.plan.is_some()
    }

    /// Starts a mantle if allowed: in the air (after a jump), not crouching,
    /// not in deep water, forward input >= `minForwardInput`, and a ledge
    /// `minLedgeHeight..=maxLedgeHeight` ahead along `player.yaw`.
    /// Returns the reused climb clip to play when it starts.
    pub fn try_start(
        &mut self,
        player: &mut Player,
        physics: &PhysicsWorld,
        forward_input: f32,
        cfg: &MantleConfig,
    ) -> Option<&'static str> {
        if self.is_active()
            || player.on_floor
            || player.crouching
            || player.in_deep_water
            || forward_input < cfg.min_forward_input
        {
            return None;
        }

        let forward = game_core::dir::yaw_forward(player.yaw);
        let plan = find_mantle(physics, player.position, forward, cfg)?;

        self.plan = Some(plan);
        self.elapsed = 0.0; // new: DECISIONS 2026-12-09
        self.forward = forward;
        self.speed_after = cfg.speed_after;
        player.velocity = Vec3::ZERO;
        Some(MANTLE_CLIP)
    }

    /// Moves the player along the pull-up path. Returns true while still mantling.
    /// On the last frame puts the feet on the ledge, sets a small forward speed
    /// and marks the player on the floor.
    pub fn step(&mut self, player: &mut Player, dt: f32) -> bool {
        let Some(plan) = self.plan else {
            return false;
        };
        if dt <= 0.0 || !dt.is_finite() {
            return true;
        }

        self.elapsed += dt;
        if self.elapsed >= plan.seconds || plan.seconds <= 0.0 {
            player.position = plan.land;
            player.velocity = self.forward * self.speed_after;
            player.on_floor = true;
            self.plan = None;
            return false;
        }

        // Smoothstep time, then rise straight up first and move onto the ledge second.
        let raw_t = (self.elapsed / plan.seconds).clamp(0.0, 1.0);
        let t = raw_t * raw_t * (3.0 - 2.0 * raw_t);
        let pos = if t <= RISE_FRACTION {
            let u = t / RISE_FRACTION;
            let y = plan.start.y + (plan.top.y - plan.start.y) * u;
            Vec3::new(plan.start.x, y, plan.start.z)
        } else {
            let u = (t - RISE_FRACTION) / (1.0 - RISE_FRACTION);
            let from = Vec3::new(plan.start.x, plan.top.y, plan.start.z);
            let to = Vec3::new(plan.land.x, plan.land.y, plan.land.z);
            from.lerp(to, u)
        };

        player.position = pos;
        player.velocity = Vec3::ZERO;
        player.on_floor = false;
        true
    }

    /// Aborts any active mantle immediately.
    pub fn cancel(&mut self) {
        self.plan = None;
        self.elapsed = 0.0; // new: DECISIONS 2026-12-09
    }
}
