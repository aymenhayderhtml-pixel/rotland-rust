//! Zombie hit shove (R85): a visual stagger built from a spring. It moves only the drawn body
//! (the hit box and damage never read it), is clamped to `hitShoveMaxM`, and settles.

use glam::Vec3;

use super::{Spring3, SpringConfig};

/// Speed (m/s) that a hit with `knock` (flat knockback) gives the shove spring.
/// Zero knock gives zero; a knock at or above `hitShoveKnockRefM` gives one full impulse.
pub fn shove_kick(cfg: &SpringConfig, knock: Vec3) -> Vec3 {
    let flat = Vec3::new(knock.x, 0.0, knock.z);
    let len = flat.length();
    if !len.is_finite() || len <= 0.0 || cfg.hit_shove_knock_ref_m <= 0.0 {
        return Vec3::ZERO;
    }
    let factor = (len / cfg.hit_shove_knock_ref_m).min(1.0);
    // Peak displacement of an under-damped spring is about v / omega, so v = peak * omega.
    flat / len * (factor * cfg.hit_shove_impulse_m * cfg.hit_shove_omega)
}

/// Steps one shove spring by `dt` and clamps its offset to `hitShoveMaxM`.
pub fn step_shove(s: &mut Spring3, dt: f32, cfg: &SpringConfig) {
    if s.pos == Vec3::ZERO && s.vel == Vec3::ZERO {
        return;
    }
    s.step(dt, cfg.hit_shove_omega, cfg.hit_shove_zeta);
    let len = s.pos.length();
    if len > cfg.hit_shove_max_m {
        s.pos *= cfg.hit_shove_max_m / len;
    }
    if !s.pos.is_finite() || !s.vel.is_finite() {
        *s = Spring3::default();
    }
}
