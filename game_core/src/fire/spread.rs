//! The spread rules of the fire model (R89): how wind, wetness and fuel change the chance that fire
//! jumps to a neighbour, a deterministic dice roll, and the hurt per second of flames.

use glam::Vec2;

use super::config::{FireConfig, FuelDef};

/// Scales the spread chance by the wind. `dir` is the unit step from a burning cell to its
/// neighbour (x, z); `wind` is the wind in m/s (x, z). Downwind is boosted, upwind slowed, and no
/// wind gives 1.0 in every direction.
pub fn wind_factor(cfg: &FireConfig, dir: Vec2, wind: Vec2) -> f32 {
    let speed = wind.length();
    if speed <= 0.0 || !speed.is_finite() {
        return 1.0;
    }
    let strength = (speed / cfg.wind_ref_mps).min(1.5);
    let cos = dir.normalize_or_zero().dot(wind / speed).clamp(-1.0, 1.0);
    let exponent = if cos >= 0.0 {
        cfg.wind_downwind_k * strength * cos
    } else {
        -cfg.wind_upwind_k * strength * -cos
    };
    exponent.exp()
}

/// Chance per second (before the time step) that burning cell `intensity` lights a neighbour
/// with fuel `def`, given the wind and the wetness (0..1). Zero when the fuel does not burn.
pub fn spread_rate(cfg: &FireConfig, def: &FuelDef, intensity: f32, dir: Vec2, wind: Vec2, wetness: f32) -> f32 {
    if !def.burnable {
        return 0.0;
    }
    let wet = wetness.clamp(0.0, 1.0);
    let dry = (1.0 - cfg.wet_slow * wet).max(0.0);
    cfg.spread_per_s * def.spread_mul * wind_factor(cfg, dir, wind) * dry * intensity.clamp(0.0, 1.0)
}

/// A deterministic value in 0..1 for one cell, one step and one seed. The same inputs always give
/// the same value, so the same seed gives the same fire.
pub fn roll(seed: u64, cell: (i32, i32), step: u64) -> f32 {
    let mut z = seed
        ^ (cell.0 as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (cell.1 as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ step.wrapping_mul(0x1656_67B1_9E37_79F9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Hurt per second from flames of `intensity` (0..1). `zombie` picks the zombie or the player rate.
pub fn damage_per_s(cfg: &FireConfig, intensity: f32, zombie: bool) -> f32 {
    let i = intensity.clamp(0.0, 1.0);
    if i < cfg.damage.min_intensity {
        return 0.0;
    }
    let base = if zombie { cfg.damage.zombie_per_s } else { cfg.damage.player_per_s };
    base * i
}
