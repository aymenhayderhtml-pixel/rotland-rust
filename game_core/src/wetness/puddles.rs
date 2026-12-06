//! Puddles (R88): flat water in the low spots of the ground near the player. Pure: the ground height
//! is passed in as a function, so tests can use a simple bowl.

use world::weather::front::unit_hash;

use super::config::PuddleConfig;

/// One puddle on the ground (x, z in the world, radius in metres).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puddle {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
}

/// How far a puddle has filled, 0 (none) .. 1 (full size). It shrinks as the ground dries.
pub fn fill(wetness: f32, min_wetness: f32) -> f32 {
    if min_wetness >= 1.0 {
        return 0.0;
    }
    ((wetness - min_wetness) / (1.0 - min_wetness)).clamp(0.0, 1.0)
}

/// The puddles around `centre` (x, z) for this wetness, nearest first, at most `cfg.max`.
/// Same inputs give the same puddles. R88 fix: no low-spot test any more (flat camp ground had
/// none); the chance per cell grows with wetness, so puddles gather where the ground is wet.
pub fn puddle_spots(cfg: &PuddleConfig, centre: (f32, f32), wetness: f32, seed: i32) -> Vec<Puddle> {
    let fill = fill(wetness, cfg.min_wetness);
    if fill <= 0.0 || cfg.max == 0 || cfg.cell_m <= 0.0 {
        return Vec::new();
    }
    let reach = (cfg.range_m / cfg.cell_m).ceil() as i64;
    let cx = (centre.0 / cfg.cell_m).floor() as i64;
    let cz = (centre.1 / cfg.cell_m).floor() as i64;
    let mut out = Vec::new();
    for i in -reach..=reach {
        for j in -reach..=reach {
            let (ci, cj) = (cx + i, cz + j);
            let key = (ci as u64).wrapping_mul(73_856_093) ^ (cj as u64).wrapping_mul(19_349_663);
            let x = (ci as f32 + unit_hash(seed, key, 11)) * cfg.cell_m;
            let z = (cj as f32 + unit_hash(seed, key, 12)) * cfg.cell_m;
            let d = ((x - centre.0).powi(2) + (z - centre.1).powi(2)).sqrt();
            if d > cfg.range_m || unit_hash(seed, key, 13) >= cfg.chance_at_full * fill {
                continue;
            }
            let size = cfg.radius_min_m + (cfg.radius_max_m - cfg.radius_min_m) * unit_hash(seed, key, 14);
            out.push((d, Puddle { x, z, radius: size * fill.sqrt() }));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.truncate(cfg.max);
    out.into_iter().map(|(_, p)| p).collect()
}

