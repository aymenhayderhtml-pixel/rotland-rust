//! Motor boat engine noise: a running engine is heard by zombies, paddling is silent.

use glam::Vec3;

use super::motor_config::MotorConfig;
use super::motor_state::MotorState;

/// The noise the engine makes now, as `(position, radius)` like a car's noise. `None` when the
/// engine is off (wreck, no fuel, broken, or paddling). `throttle` is 0..1.
pub fn motor_noise(
    state: &MotorState,
    throttle: f32,
    pos: Vec3,
    cfg: &MotorConfig,
) -> Option<(Vec3, f32)> {
    if !state.engine_running() {
        return None;
    }
    let t = throttle.abs().min(1.0);
    let radius = cfg.noise_radius_idle_m + (cfg.noise_radius_full_m - cfg.noise_radius_idle_m) * t;
    Some((pos, radius))
}
