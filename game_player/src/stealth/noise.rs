//! Footstep noise radius in metres: what a zombie can hear.

use super::config::StealthConfig;

/// Noise radius from the player's speed. Still feet make no noise; walking is quiet;
/// sprinting is loud. Crouching muffles it.
pub fn noise_radius(cfg: &StealthConfig, speed_mps: f32, crouching: bool) -> f32 {
    let base = if speed_mps <= cfg.still_speed_mps {
        0.0
    } else if speed_mps >= cfg.sprint_speed_mps {
        cfg.sprint_noise_radius_m
    } else {
        cfg.walk_noise_radius_m
    };
    if crouching { base * cfg.crouch_noise_mult } else { base }
}
