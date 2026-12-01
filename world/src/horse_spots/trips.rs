//! Deterministic straight-trip sight counts: how often a plains trip passes a herd.

use std::f32::consts::TAU;

use glam::Vec2;

use super::HerdPlaceConfig;
use super::herd_spots_near;
use super::util::{mix_cell, point_seg_dist_sq, rand_f32};
use crate::biome::BiomeId;
use crate::generator::WorldGenerator;

/// Counts from `plains_trip_stats`: valid trips tested, trips seeing a herd, and total core herds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TripStats {
    pub tested: usize,
    pub hits: usize,
    pub herds: usize,
}

/// Deterministic fraction of straight `trip_len_m` core-plains trips passing within `cfg.sight_range_m` of a herd.
pub fn plains_trip_sight_rate(
    world: &WorldGenerator,
    trips: usize,
    trip_len_m: f32,
    cfg: &HerdPlaceConfig,
) -> f32 {
    let stats = plains_trip_stats(world, trips, trip_len_m, cfg);
    if stats.tested == 0 { 0.0 } else { stats.hits as f32 / stats.tested as f32 }
}

/// Deterministic straight-trip sight counts across core plains (`tested`, `hits`, `herds`).
pub fn plains_trip_stats(
    world: &WorldGenerator,
    trips: usize,
    trip_len_m: f32,
    cfg: &HerdPlaceConfig,
) -> TripStats {
    let herds = herd_spots_near(world, Vec2::ZERO, cfg.core_margin_m, cfg);
    if trips == 0 || trip_len_m <= 0.0 {
        return TripStats { tested: 0, hits: 0, herds: herds.len() };
    }
    let mut rng = mix_cell(world.seed() as u64, 0x706c_6169, 0x6e73_7472);
    let max_start_r = (cfg.core_margin_m - trip_len_m * 0.5).max(cfg.cell_size_m);
    // new: DECISIONS 2026-12-01 (21 evenly spaced points along a straight trip to verify >= 80% plains)
    const SAMPLES: usize = 21;
    // new: DECISIONS 2026-12-01 (at least 80% of trip samples must lie in Plains)
    const MIN_PLAINS_FRAC: f32 = 0.80;
    // new: DECISIONS 2026-12-01 (bounded attempts per requested trip)
    let max_attempts = trips.saturating_mul(200);

    let mut tested = 0usize;
    let mut hits = 0usize;
    let mut attempts = 0usize;
    let sight_sq = cfg.sight_range_m * cfg.sight_range_m;

    while tested < trips && attempts < max_attempts {
        attempts += 1;
        let r = rand_f32(&mut rng).sqrt() * max_start_r;
        let theta = rand_f32(&mut rng) * TAU;
        let start = Vec2::new(r * theta.cos(), r * theta.sin());
        let dir_angle = rand_f32(&mut rng) * TAU;
        let end = start + Vec2::new(dir_angle.cos(), dir_angle.sin()) * trip_len_m;
        if end.length() > cfg.core_margin_m || world.biome(start.x, start.y) != BiomeId::Plains {
            continue;
        }
        let mut plains_count = 0usize;
        for s in 0..SAMPLES {
            let t = s as f32 / (SAMPLES - 1) as f32;
            let p = start.lerp(end, t);
            if world.biome(p.x, p.y) == BiomeId::Plains {
                plains_count += 1;
            }
        }
        if (plains_count as f32 / SAMPLES as f32) < MIN_PLAINS_FRAC {
            continue;
        }

        tested += 1;
        let saw_herd = herds.iter().any(|h| {
            let hc = Vec2::new(h.center.x, h.center.z);
            if point_seg_dist_sq(hc, start, end) <= sight_sq {
                return true;
            }
            h.member_offsets.iter().any(|&(_, off, _)| {
                point_seg_dist_sq(Vec2::new(h.center.x + off.x, h.center.z + off.z), start, end) <= sight_sq
            })
        });
        if saw_herd {
            hits += 1;
        }
    }

    TripStats { tested, hits, herds: herds.len() }
}
