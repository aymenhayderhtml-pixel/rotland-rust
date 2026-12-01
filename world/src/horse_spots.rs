//! Deterministic wild horse herd placement in core plains.

mod config;
mod trips;
mod util;

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

pub use config::HerdPlaceConfig;
pub use trips::{TripStats, plains_trip_sight_rate, plains_trip_stats};

use crate::biome::BiomeId;
use crate::generator::WorldGenerator;
use crate::roads::RoadKind;
use crate::scatter::ScatterPlacer;
use crate::settlement::SettlementGround;
use util::{mix_cell, next_u32, point_seg_dist_sq, rand_f32, splitmix64};

/// One deterministic wild horse herd spot: world center + per-member `(wild_uid, offset, coat_idx)`.
#[derive(Debug, Clone, PartialEq)]
pub struct HerdSpot {
    pub herd_uid: u64,
    pub center: Vec3,
    pub member_offsets: Vec<(u64, Vec3, u8)>,
}

/// Returns all valid wild horse herds whose centers lie within `radius_m` of `center_xz`.
pub fn herd_spots_near(
    world: &WorldGenerator,
    center_xz: Vec2,
    radius_m: f32,
    cfg: &HerdPlaceConfig,
) -> Vec<HerdSpot> {
    if cfg.cell_size_m <= 0.0 || radius_m < 0.0 {
        return Vec::new();
    }
    let min_x = (center_xz.x - radius_m).max(-cfg.core_margin_m);
    let max_x = (center_xz.x + radius_m).min(cfg.core_margin_m);
    let min_z = (center_xz.y - radius_m).max(-cfg.core_margin_m);
    let max_z = (center_xz.y + radius_m).min(cfg.core_margin_m);
    if min_x > max_x || min_z > max_z {
        return Vec::new();
    }

    let cx0 = (min_x / cfg.cell_size_m).floor() as i32;
    let cx1 = (max_x / cfg.cell_size_m).floor() as i32;
    let cz0 = (min_z / cfg.cell_size_m).floor() as i32;
    let cz1 = (max_z / cfg.cell_size_m).floor() as i32;
    let r2 = radius_m * radius_m;

    let mut spots = Vec::new();
    for cz in cz0..=cz1 {
        for cx in cx0..=cx1 {
            let Some(spot) = cell_herd_spot(world, cx, cz, cfg) else {
                continue;
            };
            let dx = spot.center.x - center_xz.x;
            let dz = spot.center.z - center_xz.y;
            if dx * dx + dz * dz <= r2 {
                spots.push(spot);
            }
        }
    }
    spots
}

fn cell_herd_spot(world: &WorldGenerator, cx: i32, cz: i32, cfg: &HerdPlaceConfig) -> Option<HerdSpot> {
    let mut rng = mix_cell(world.seed() as u64, cx, cz);
    let herd_uid = rng.max(1);
    if rand_f32(&mut rng) >= cfg.spawn_chance {
        return None;
    }

    // new: DECISIONS 2026-12-01 (cap edge pad to 40% of cell size)
    let pad = cfg.cell_edge_pad_m.min(cfg.cell_size_m * 0.4);
    let span = (cfg.cell_size_m - 2.0 * pad).max(1.0);
    let center_x = cx as f32 * cfg.cell_size_m + pad + rand_f32(&mut rng) * span;
    let center_z = cz as f32 * cfg.cell_size_m + pad + rand_f32(&mut rng) * span;
    if !is_valid_spot(world, center_x, center_z, cfg) {
        return None;
    }
    let center_y = world.height(center_x, center_z);
    let center = Vec3::new(center_x, center_y, center_z);

    let count_span = (cfg.herd_max - cfg.herd_min + 1) as u32;
    let count = cfg.herd_min + (next_u32(&mut rng) % count_span) as usize;
    let base_angle = rand_f32(&mut rng) * TAU;
    let outer_n = (count - 1).max(1);

    let mut member_offsets: Vec<(u64, Vec3, u8)> = Vec::with_capacity(count);
    for i in 0..count {
        let (dx, dz) = if i == 0 {
            (0.0, 0.0)
        } else {
            // new: DECISIONS 2026-12-01 (jitter angle up to +-0.3 rad around evenly spaced ring)
            let jitter = (rand_f32(&mut rng) - 0.5) * 0.6;
            let angle = base_angle + ((i - 1) as f32 / outer_n as f32) * TAU + jitter;
            let dist = cfg.member_min_dist_m
                + rand_f32(&mut rng) * (cfg.member_max_dist_m - cfg.member_min_dist_m);
            (angle.cos() * dist, angle.sin() * dist)
        };
        let mx = center_x + dx;
        let mz = center_z + dz;
        if i > 0 && !is_valid_spot(world, mx, mz, cfg) {
            return None;
        }
        // Spawn spacing: every pair of horses in a herd starts at least min_spacing_m apart.
        let min_sep_sq = cfg.min_spacing_m * cfg.min_spacing_m;
        if member_offsets.iter().any(|&(_, prev, _)| {
            let pdx = prev.x - dx;
            let pdz = prev.z - dz;
            pdx * pdx + pdz * pdz < min_sep_sq
        }) {
            return None;
        }
        let my = world.height(mx, mz);
        let coat = (next_u32(&mut rng) % cfg.coat_count as u32) as u8;
        let member_uid = splitmix64(herd_uid ^ ((i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15))).max(1);
        member_offsets.push((member_uid, Vec3::new(dx, my - center_y, dz), coat));
    }

    Some(HerdSpot { herd_uid, center, member_offsets })
}

fn is_valid_spot(world: &WorldGenerator, x: f32, z: f32, cfg: &HerdPlaceConfig) -> bool {
    let p = Vec2::new(x, z);
    if p.length() > cfg.core_margin_m || world.biome(x, z) != BiomeId::Plains {
        return false;
    }
    if world.lake().is_some_and(|l| l.shore_distance(p) <= cfg.lake_shore_pad_m) {
        return false;
    }
    if world.rivers().water_at(x, z).is_some() {
        return false;
    }
    if SettlementGround::in_clear_zone(world.settlements(), x, z, cfg.settlement_clear_pad_m, world.config().clear_radius) {
        return false;
    }
    if world.town_at(x, z).is_some() || world.metro_world().is_some_and(|m| m.layout.site.contains_square(p)) {
        return false;
    }
    if let Some(city) = world.city() {
        if city.contains(p) {
            return false;
        }
        let city_road_limit = cfg.road_pad_m + cfg.city_road_half_width_m;
        if city.road.windows(2).any(|w| point_seg_dist_sq(p, w[0], w[1]) <= city_road_limit * city_road_limit) {
            return false;
        }
    }
    if let Some((dist, kind)) = world.roads().distance_to_road(p) {
        let half_w = match kind {
            RoadKind::Trail => cfg.trail_half_width_m,
            RoadKind::Highway => cfg.highway_half_width_m,
        };
        if dist <= cfg.road_pad_m + half_w {
            return false;
        }
    }
    let min_normal_y = cfg.max_slope_deg.to_radians().cos();
    if ScatterPlacer::ground_normal(world, x, z).y < min_normal_y {
        return false;
    }
    let d = cfg.indoors_pad_m;
    let probes = [(x, z), (x + d, z), (x - d, z), (x, z + d), (x, z - d)];
    !probes.iter().any(|&(px, pz)| world.indoors(px, pz))
}
