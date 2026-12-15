//! Fatigue value 0..=100: rises with awake time and sprinting, slows stamina regen, passes
//! the player out at 100 and is cleared by sleep.

use super::config::FatigueConfig;

/// Fatigue value and the pending pass-out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FatigueState {
    value: f32,
    pass_out_hours: Option<f32>,
}

impl FatigueState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Current fatigue 0..=100.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Adds awake time (game hours) and sprint time (real seconds). Returns true when the
    /// player passes out this tick (fatigue reaches 100); the pass-out clears fatigue.
    pub fn tick(&mut self, cfg: &FatigueConfig, dt: f32, game_hours: f32, sprinting: bool) -> bool {
        let sprint = if sprinting { cfg.per_sprint_sec * dt } else { 0.0 };
        self.value = (self.value + cfg.per_game_hour * game_hours.max(0.0) + sprint).min(100.0);
        if self.value >= 100.0 {
            self.value = 0.0;
            self.pass_out_hours = Some(cfg.pass_out_hours);
            return true;
        }
        false
    }

    /// Adds the fatigue of one piece of work (a melee swing or a mine hit). Returns true when
    /// the player passes out on this add; the pass-out clears fatigue.
    pub fn add_work(&mut self, cfg: &FatigueConfig, amount: f32) -> bool {
        self.value = (self.value + amount.max(0.0)).min(100.0);
        if self.value >= 100.0 {
            self.value = 0.0;
            self.pass_out_hours = Some(cfg.pass_out_hours);
            return true;
        }
        false
    }

    /// Takes the game hours lost to a pass-out, if one happened.
    pub fn take_pass_out(&mut self) -> Option<f32> {
        self.pass_out_hours.take()
    }

    /// Stamina regen multiplier: 1.0 below `regen_from`, down to `regen_min_mul` at 100.
    pub fn regen_multiplier(&self, cfg: &FatigueConfig) -> f32 {
        if self.value <= cfg.regen_from {
            return 1.0;
        }
        let t = (self.value - cfg.regen_from) / (100.0 - cfg.regen_from).max(1.0);
        1.0 + (cfg.regen_min_mul - 1.0) * t.clamp(0.0, 1.0)
    }

    /// Screen-edge darkening 0..=1: starts at `screen_edge_from`, full at 100.
    pub fn edge_strength(&self, cfg: &FatigueConfig) -> f32 {
        if self.value <= cfg.screen_edge_from {
            return 0.0;
        }
        ((self.value - cfg.screen_edge_from) / (100.0 - cfg.screen_edge_from).max(1.0)).clamp(0.0, 1.0)
    }

    /// Sleep in a bed clears fatigue; on the ground half of it is left after resting.
    pub fn rest(&mut self, cfg: &FatigueConfig, in_bed: bool) {
        self.value = if in_bed { 0.0 } else { self.value * cfg.ground_rest_left };
    }

    /// Save value (`fatigue` key).
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::json!({ "value": self.value })
    }

    /// Restores the value; a missing or broken value starts at 0.
    pub fn from_save(&mut self, v: Option<&serde_json::Value>) {
        self.value = v
            .and_then(|v| v.get("value"))
            .and_then(|x| x.as_f64())
            .map_or(0.0, |x| (x as f32).clamp(0.0, 100.0));
    }
}
