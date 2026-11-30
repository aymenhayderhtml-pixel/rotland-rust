//! Motor boat damage: zombies that reach the boat, and hard bumps into a dock or the shore.

use super::motor_config::MotorConfig;
use super::motor_state::MotorState;

/// Damage from zombies that reach the boat during `dt` seconds.
pub fn zombie_damage(dt: f32, cfg: &MotorConfig) -> f32 {
    cfg.zombie_damage_per_sec * dt.max(0.0)
}

/// Damage from one bump at `bump_speed` (0 when it was not hard enough).
pub fn bump_damage(bump_speed: f32, cfg: &MotorConfig) -> f32 {
    if bump_speed >= cfg.bump_speed_mps {
        cfg.bump_damage
    } else {
        0.0
    }
}

/// Takes `amount` off the health. Health never goes below 0 and the boat stays repaired.
pub fn apply_damage(state: &mut MotorState, amount: f32) {
    state.health = (state.health - amount.max(0.0)).max(0.0);
}
