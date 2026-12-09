//! Sprint slide: drop low for a moment while keeping sprint momentum.

use game_core::actions::Actions;

use super::config::SlideConfig;
use crate::player::{CROUCH_SPEED, Player};

/// Slide state: active timer, cooldown, and the crouch-key edge.
#[derive(Clone, Debug, Default)]
pub struct SlideState {
    active: bool,
    elapsed: f32,
    cooldown: f32,
    last_crouch: bool,
}

impl SlideState {
    /// True while the slide is running.
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Seconds left before another slide may start.
    pub fn cooldown(&self) -> f32 {
        self.cooldown
    }

    /// Starts a slide on a fresh crouch press while sprinting fast on the ground.
    pub fn try_start(&mut self, player: &Player, actions: &Actions, cfg: &SlideConfig) -> bool {
        let pressed = actions.crouch && !self.last_crouch;
        self.last_crouch = actions.crouch;
        if self.active || self.cooldown > 0.0 || !pressed {
            return false;
        }
        if !player.on_floor || player.in_deep_water || !actions.sprint {
            return false;
        }
        if player.horizontal_speed() < cfg.min_speed {
            return false;
        }
        self.active = true;
        self.elapsed = 0.0;
        true
    }

    /// Advances the slide and its cooldown by `dt`. Returns the multiplier to
    /// apply to the crouch speed while sliding (high first, then slowing).
    pub fn step(&mut self, dt: f32, cfg: &SlideConfig) -> Option<f32> {
        let dt = dt.max(0.0);
        if self.cooldown > 0.0 {
            self.cooldown = (self.cooldown - dt).max(0.0);
        }
        if !self.active {
            return None;
        }
        self.elapsed += dt;
        let t = (self.elapsed / cfg.seconds.max(0.01)).clamp(0.0, 1.0);
        if t >= 1.0 {
            self.active = false;
            self.cooldown = cfg.cooldown_seconds;
            return None;
        }
        let speed = cfg.start_speed + (cfg.end_speed - cfg.start_speed) * t;
        Some((speed / CROUCH_SPEED).max(0.0))
    }

    /// Ends the slide now (crouch released, death, riding).
    pub fn cancel(&mut self) {
        self.active = false;
        self.elapsed = 0.0;
    }
}
