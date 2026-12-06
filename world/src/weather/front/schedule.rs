//! Pure front schedule (R88): the front of any day comes from the world seed and the day number,
//! so the same seed always gives the same days. A front is a block of `period_days`: build-up,
//! peak, clearing. Nothing is stored; the schedule is recomputed from the day.

use std::f32::consts::TAU;

use super::config::{FrontConfig, FrontKind};
use crate::weather::WeatherKind;

/// What the schedule says for one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrontSample {
    /// The front this moment belongs to.
    pub front: FrontKind,
    /// Strength 0..1: envelope (build-up, peak, clearing) times the front's peak. 0 for calm.
    pub strength: f32,
    /// Wind direction of this front, in radians (XZ plane, like `WeatherState`).
    pub wind_angle: f32,
    /// Index of the front (0 is the first block of the world).
    pub index: u64,
}

/// Uniform value in `0..1` from `(seed, index, salt)` (splitmix64 finaliser; same input, same value).
pub fn unit_hash(seed: i32, index: u64, salt: u64) -> f32 {
    let mut z = (seed as u32 as u64) // new: DECISIONS 2026-12-06 (R88 splitmix64 seed mix)
        ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15) // new: DECISIONS 2026-12-06 (R88 splitmix64 constant)
        ^ salt.wrapping_mul(0xD1B5_4A32_D192_ED03); // new: DECISIONS 2026-12-06 (R88 splitmix64 constant)
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); // new: DECISIONS 2026-12-06 (R88 splitmix64 shift and constant)
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); // new: DECISIONS 2026-12-06 (R88 splitmix64 shift and constant)
    z ^= z >> 31; // new: DECISIONS 2026-12-06 (R88 splitmix64 shift)
    (z >> 40) as f32 / (1u64 << 24) as f32 // new: DECISIONS 2026-12-06 (R88 24-bit unit value)
}

/// Smooth 0..1 ramp (`x*x*(3-2x)`).
pub fn smooth01(t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Build-up, peak and clearing envelope for `phase` (0..1 through the front).
pub fn envelope(phase: f32, build_share: f32, clear_share: f32) -> f32 {
    let p = phase.clamp(0.0, 1.0);
    if p < build_share {
        smooth01(p / build_share)
    } else if p > 1.0 - clear_share {
        smooth01((1.0 - p) / clear_share)
    } else {
        1.0
    }
}

/// The front that `day_f` (days since the start of day 1, may be fractional) belongs to.
pub fn sample(cfg: &FrontConfig, seed: i32, day_f: f32) -> FrontSample {
    let day = if day_f.is_finite() { day_f.max(0.0) } else { 0.0 };
    let index = (day / cfg.period_days).floor() as u64;
    let phase = (day / cfg.period_days).fract();
    let wind_angle = unit_hash(seed, index, 3) * TAU;
    // Whole fronts that start inside the calm days are calm, so no front starts at its peak.
    if index as f32 * cfg.period_days < cfg.calm_first_days {
        return FrontSample { front: FrontKind::Calm, strength: 0.0, wind_angle, index };
    }
    let front = pick_front(cfg, seed, index);
    let strength = if front == FrontKind::Calm {
        0.0
    } else {
        let peak = cfg.peak_min + (1.0 - cfg.peak_min) * unit_hash(seed, index, 2);
        peak * envelope(phase, cfg.build_share, cfg.clear_share)
    };
    FrontSample { front, strength, wind_angle, index }
}

fn pick_front(cfg: &FrontConfig, seed: i32, index: u64) -> FrontKind {
    let total: f32 = cfg.table.iter().map(|w| w.weight).sum();
    let mut roll = unit_hash(seed, index, 1) * total;
    for entry in &cfg.table {
        roll -= entry.weight;
        if roll < 0.0 {
            return entry.front;
        }
    }
    cfg.table.last().map_or(FrontKind::Calm, |w| w.front)
}

/// The weather kind and intensity for a front in a biome (`biome_key`, e.g. `"snow"`).
/// Calm is clear sky at full intensity, as the weather state starts.
pub fn weather_for(cfg: &FrontConfig, sample: &FrontSample, biome_key: &str) -> (WeatherKind, f32) {
    let desert = cfg.desert_biomes.iter().any(|b| b == biome_key);
    let cold = cfg.cold_biomes.iter().any(|b| b == biome_key);
    let kind = match sample.front {
        FrontKind::Calm => return (WeatherKind::Clear, 1.0),
        FrontKind::Rain | FrontKind::Storm | FrontKind::Snow if desert => WeatherKind::Sandstorm,
        FrontKind::Rain => WeatherKind::Rain,
        FrontKind::Storm => WeatherKind::Storm,
        FrontKind::Snow if cold => WeatherKind::Snow,
        FrontKind::Snow => WeatherKind::Rain,
    };
    (kind, sample.strength)
}
