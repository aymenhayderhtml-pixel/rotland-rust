//! Deterministic wild horse herd placement in core plains.

use std::f32::consts::TAU;
use std::path::Path;

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::biome::BiomeId;
use crate::generator::WorldGenerator;
use crate::roads::RoadKind;
use crate::scatter::ScatterPlacer;
use crate::settlement::SettlementGround;

/// Placement tuning loaded from `data/horse_herds.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HerdPlaceConfig {
    pub cell_size_m: f32,
    pub spawn_chance: f32,
    pub herd_min: usize,
    pub herd_max: usize,
    pub core_margin_m: f32,
    pub sight_range_m: f32,
    pub road_pad_m: f32,
    pub member_min_dist_m: f32,
    pub member_max_dist_m: f32,
    pub max_slope_deg: f32,
    pub lake_shore_pad_m: f32,
    pub indoors_pad_m: f32,
    pub settlement_clear_pad_m: f32,
    pub trail_half_width_m: f32,
    pub highway_half_width_m: f32,
    pub city_road_half_width_m: f32,
    pub cell_edge_pad_m: f32,
    pub coat_count: u8,
}

impl Default for HerdPlaceConfig {
    fn default() -> Self {
        Self {
            // data: horse_herds.json cellSizeM
            cell_size_m: 260.0,
            // data: horse_herds.json spawnChance
            spawn_chance: 0.85,
            // data: horse_herds.json herdMin
            herd_min: 3,
            // data: horse_herds.json herdMax
            herd_max: 5,
            // data: horse_herds.json coreMarginM
            core_margin_m: 2400.0,
            // data: horse_herds.json sightRangeM
            sight_range_m: 110.0,
            // data: horse_herds.json roadPadM
            road_pad_m: 10.0,
            // data: horse_herds.json memberMinDistM
            member_min_dist_m: 3.0,
            // data: horse_herds.json memberMaxDistM
            member_max_dist_m: 6.0,
            // data: horse_herds.json maxSlopeDeg
            max_slope_deg: 25.0,
            // data: horse_herds.json lakeShorePadM
            lake_shore_pad_m: 2.0,
            // data: horse_herds.json indoorsPadM
            indoors_pad_m: 4.0,
            // data: horse_herds.json settlementClearPadM
            settlement_clear_pad_m: 15.0,
            // data: horse_herds.json trailHalfWidthM
            trail_half_width_m: 2.0,
            // data: horse_herds.json highwayHalfWidthM
            highway_half_width_m: 4.0,
            // data: horse_herds.json cityRoadHalfWidthM
            city_road_half_width_m: 4.0,
            // data: horse_herds.json cellEdgePadM
            cell_edge_pad_m: 12.0,
            // data: horse_herds.json coatCount
            coat_count: 4,
        }
    }
}

impl HerdPlaceConfig {
    /// Loads `data/horse_herds.json` via `paths::try_repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_herds.json")
            .map_err(|e| format!("data/horse_herds.json: {e}"))?;
        Self::load_from_file(path)
    }

    /// Loads herd placement config from an explicit file path.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let cfg: Self = serde_json::from_str(&json)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        if cfg.cell_size_m <= 0.0 || cfg.herd_min == 0 || cfg.herd_max < cfg.herd_min || cfg.coat_count == 0 {
            return Err("horse_herds.json has invalid values".to_string());
        }
        Ok(cfg)
    }
}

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

/// Deterministic fraction of straight `trip_len_m` core-plains trips passing within `cfg.sight_range_m` of a herd.
pub fn plains_trip_sight_rate(
    world: &WorldGenerator,
    trips: usize,
    trip_len_m: f32,
    cfg: &HerdPlaceConfig,
) -> f32 {
    if trips == 0 || trip_len_m <= 0.0 {
        return 0.0;
    }
    let herds = herd_spots_near(world, Vec2::ZERO, cfg.core_margin_m, cfg);
    let mut rng = mix_cell(world.seed() as u64, 0x706c_6169, 0x6e73_7472);
    let max_start_r = (cfg.core_margin_m - trip_len_m * 0.5).max(cfg.cell_size_m);
    // new: DECISIONS 2026-12-01 (21 evenly spaced points along a straight trip to verify >= 80% plains)
    const SAMPLES: usize = 21;
    // new: DECISIONS 2026-12-01 (at least 80% of trip samples must lie in Plains)
    const MIN_PLAINS_FRAC: f32 = 0.80;
    // new: DECISIONS 2026-12-01 (bounded attempts per requested trip)
    let max_attempts = trips.saturating_mul(60);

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

    if tested == 0 { 0.0 } else { hits as f32 / tested as f32 }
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

    let mut member_offsets = Vec::with_capacity(count);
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

fn point_seg_dist_sq(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq <= 1e-6 {
        return p.distance_squared(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance_squared(a + ab * t)
}

fn mix_cell(seed: u64, cx: i32, cz: i32) -> u64 {
    let mut h = seed ^ 0x517c_c1b7_2722_0a95;
    h = splitmix64(h ^ (cx as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    splitmix64(h ^ (cz as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); // new: DECISIONS 2026-12-01 (splitmix64)
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); // new: DECISIONS 2026-12-01 (splitmix64)
    x ^ (x >> 31) // new: DECISIONS 2026-12-01 (splitmix64)
}

fn next_u32(state: &mut u64) -> u32 {
    *state = splitmix64(*state);
    (*state >> 32) as u32 // new: DECISIONS 2026-12-01 (upper 32 bits)
}

fn rand_f32(state: &mut u64) -> f32 {
    // new: DECISIONS 2026-12-01 (24-bit mantissa uniform [0, 1))
    (next_u32(state) >> 8) as f32 / (1u32 << 24) as f32
}
