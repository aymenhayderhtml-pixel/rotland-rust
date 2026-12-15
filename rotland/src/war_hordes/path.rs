//! Pure path, progress, fade, and column layout helpers for distant marching hordes.

use game::region::{RegionConfig, RegionState};
use glam::{Vec2, Vec3};

use super::config::WarHordesConfig;

/// Number of shared walk animation phase slots for far stand-ins.
pub const PHASE_BUCKETS: usize = 8; // new: DECISIONS 2026-12-15 (8 shared poses avoid sampling 120 rigs)

/// One `HordeMoved` event recorded on the day it started marching.
#[derive(Debug, Clone, PartialEq)]
pub struct HordeMarch {
    pub from: String,
    pub to: String,
    pub size: f32,
    pub start_day: i32,
}

/// Resolved world-space endpoints and count for one active marching column.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnSpec {
    pub from: Vec2,
    pub to: Vec2,
    pub progress: f32,
    pub count: usize,
    pub seed: u64,
}

/// One distant zombie stand-in to render with the far-LOD walker mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FarStandin {
    pub position: Vec3,
    pub yaw: f32,
    pub fade: f32,
    pub phase_slot: usize,
}

/// Continuous day timestamp (`0.0` at Day 1 00:00, `1.0` at Day 2 00:00).
pub fn day_progress(day: i32, hour: f32) -> f32 {
    (day.max(1) - 1) as f32 + hour.clamp(0.0, 24.0) / 24.0
}

/// Progress in `0.0..=1.0` for a march started at the start of `start_day`, or `None` once done.
pub fn march_progress(start_day: i32, now_day_f: f32, march_days: f32) -> Option<f32> {
    let start_f = (start_day.max(1) - 1) as f32;
    let dur = march_days.max(0.01);
    let p = (now_day_f - start_f) / dur;
    (0.0..=1.0).contains(&p).then_some(p)
}

/// Stand-in count for a horde strength, clamped to `[min_standins, max_standins]`.
pub fn standin_count(horde_size: f32, cfg: &WarHordesConfig) -> usize {
    let raw = (horde_size.max(0.0) * cfg.standins_per_horde).round() as usize;
    raw.clamp(cfg.min_standins.min(cfg.max_standins), cfg.max_standins)
}

/// Opacity factor by player distance: `0.0` at/inside `min_dist_m`, `1.0` beyond `fade_start_m`.
pub fn player_fade(dist_m: f32, min_dist_m: f32, fade_start_m: f32) -> f32 {
    if dist_m <= min_dist_m {
        return 0.0;
    }
    if fade_start_m <= min_dist_m || dist_m >= fade_start_m {
        return 1.0;
    }
    ((dist_m - min_dist_m) / (fade_start_m - min_dist_m)).clamp(0.0, 1.0)
}

/// Collects active `HordeMoved` columns plus ambient big-horde columns within `territory_range_m`.
pub fn collect_columns(
    marches: &[HordeMarch],
    region_cfg: &RegionConfig,
    state: &RegionState,
    now_day_f: f32,
    player_xz: Vec2,
    cfg: &WarHordesConfig,
) -> Vec<ColumnSpec> {
    let mut columns = Vec::new();
    let mut active_from: Vec<&str> = Vec::new();
    let max_col_dist = cfg.max_draw_dist_m + cfg.max_column_length_m;
    let max_col_dist_sq = max_col_dist * max_col_dist;

    for m in marches {
        if m.size < cfg.min_move_size {
            continue;
        }
        let Some(progress) = march_progress(m.start_day, now_day_f, cfg.march_days) else {
            continue;
        };
        let (Some(from_def), Some(to_def)) =
            (region_cfg.territory(&m.from), region_cfg.territory(&m.to))
        else {
            continue;
        };
        let from = Vec2::from(from_def.center);
        let to = Vec2::from(to_def.center);
        active_from.push(&m.from);
        if from.lerp(to, progress).distance_squared(player_xz) > max_col_dist_sq {
            continue;
        }
        columns.push(ColumnSpec {
            from,
            to,
            progress,
            count: standin_count(m.size, cfg),
            seed: hash_pair(&m.from, &m.to, m.start_day as u64),
        });
    }

    let territory_range_sq = cfg.territory_range_m * cfg.territory_range_m;
    let dur = cfg.march_days.max(0.01);
    for t in &state.territories {
        if t.horde < cfg.big_horde_min || active_from.iter().any(|id| *id == t.id) {
            continue;
        }
        let Some(from_def) = region_cfg.territory(&t.id) else {
            continue;
        };
        let from = Vec2::from(from_def.center);
        if from.distance_squared(player_xz) > territory_range_sq {
            continue;
        }
        let Some(to) = pick_march_target(region_cfg, state, &t.id, player_xz) else {
            continue;
        };
        let seed = hash_str(&t.id);
        let phase = u01(splitmix64(seed));
        let progress = ((now_day_f / dur) + phase).rem_euclid(1.0);
        if from.lerp(to, progress).distance_squared(player_xz) > max_col_dist_sq {
            continue;
        }
        columns.push(ColumnSpec {
            from,
            to,
            progress,
            count: standin_count(t.horde, cfg),
            seed,
        });
    }

    columns.sort_by(|a, b| {
        let da = a.from.lerp(a.to, a.progress).distance_squared(player_xz);
        let db = b.from.lerp(b.to, b.progress).distance_squared(player_xz);
        da.total_cmp(&db)
    });
    columns.truncate(cfg.max_columns);
    columns
}

/// Expands one marching column into ground-snapped, distance-culled `FarStandin` instances.
pub fn layout_column(
    col: &ColumnSpec,
    player_xz: Vec2,
    cfg: &WarHordesConfig,
    terrain_height: &dyn Fn(f32, f32) -> f32,
    out: &mut Vec<FarStandin>,
) {
    let delta = col.to - col.from;
    let len_sq = delta.length_squared();
    if len_sq < 1.0 || col.count == 0 {
        return;
    }
    let dir = delta / len_sq.sqrt();
    let perp = Vec2::new(-dir.y, dir.x);
    // Godot yaw: forward = (-sin yaw, 0, -cos yaw).
    let base_yaw = (-dir.x).atan2(-dir.y);
    let centre = col.from.lerp(col.to, col.progress.clamp(0.0, 1.0));
    let step = if col.count > 1 {
        (cfg.max_column_length_m / (col.count - 1) as f32).min(cfg.column_spacing_m)
    } else {
        0.0
    };
    let total_len = step * col.count.saturating_sub(1) as f32;

    for i in 0..col.count {
        let h0 = splitmix64(col.seed ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let h1 = splitmix64(h0);
        let h2 = splitmix64(h1);
        let along = 0.5 * total_len - (i as f32) * step + (u01(h0) - 0.5) * step;
        let lat = (u01(h1) + u01(h2) - 1.0) * cfg.column_half_width_m;
        let xz = centre + dir * along + perp * lat;
        let dist = xz.distance(player_xz);
        if dist > cfg.max_draw_dist_m {
            continue;
        }
        let fade = player_fade(dist, cfg.min_player_dist_m, cfg.fade_start_dist_m);
        if fade <= 0.0 {
            continue;
        }
        let y = terrain_height(xz.x, xz.y);
        let yaw_jitter = (u01(splitmix64(h2)) - 0.5) * 0.36;
        let phase_slot = (h0 as usize) % PHASE_BUCKETS;
        out.push(FarStandin {
            position: Vec3::new(xz.x, y, xz.y),
            yaw: base_yaw + yaw_jitter,
            fade,
            phase_slot,
        });
    }
}

fn pick_march_target(
    cfg: &RegionConfig,
    state: &RegionState,
    from_id: &str,
    player_xz: Vec2,
) -> Option<Vec2> {
    let mut best: Option<(bool, f32, Vec2)> = None;
    for [a, b] in &cfg.neighbours {
        let cand_id = if a == from_id {
            b.as_str()
        } else if b == from_id {
            a.as_str()
        } else {
            continue;
        };
        let Some(cand_def) = cfg.territory(cand_id) else {
            continue;
        };
        let is_zombies = state.get(cand_id).is_some_and(|t| t.owner == "zombies");
        let center = Vec2::from(cand_def.center);
        let dist_sq = center.distance_squared(player_xz);
        let replace = match best {
            None => true,
            Some((best_z, best_d, _)) => (is_zombies, dist_sq) < (best_z, best_d),
        };
        if replace {
            best = Some((is_zombies, dist_sq, center));
        }
    }
    best.map(|(_, _, center)| center)
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn u01(h: u64) -> f32 {
    ((h >> 40) as f32) / ((1u64 << 24) as f32)
}

fn hash_str(s: &str) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for b in s.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01B3);
    }
    h
}

fn hash_pair(a: &str, b: &str, day: u64) -> u64 {
    splitmix64(hash_str(a) ^ hash_str(b).rotate_left(17) ^ day)
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use super::*;

    fn test_region_cfg() -> RegionConfig {
        let json = r#"{
            "territories": [
                {"id": "camp", "name": "Camp", "center": [0, 0], "radius": 200, "kind": "camp", "startOwner": "player", "population": 6},
                {"id": "ashford", "name": "Ashford", "center": [1500, 0], "radius": 400, "kind": "city", "startOwner": "zombies", "population": 0},
                {"id": "far", "name": "Far", "center": [3500, 0], "radius": 200, "kind": "town", "startOwner": "zombies", "population": 0}
            ],
            "neighbours": [
                ["camp", "ashford"],
                ["ashford", "far"]
            ]
        }"#;
        RegionConfig::from_json(json).expect("valid test region json")
    }

    #[test]
    fn march_progress_spans_one_day() {
        let start = march_progress(2, day_progress(2, 0.0), 1.0).unwrap();
        assert!(start.abs() < 1e-5);
        let noon = march_progress(2, day_progress(2, 12.0), 1.0).unwrap();
        assert!((noon - 0.5).abs() < 1e-5);
        let end = march_progress(2, day_progress(3, 0.0), 1.0).unwrap();
        assert!((end - 1.0).abs() < 1e-5);
        assert_eq!(march_progress(2, day_progress(3, 0.1), 1.0), None);
        assert_eq!(march_progress(3, day_progress(2, 12.0), 1.0), None);
    }

    #[test]
    fn standin_count_scales_and_caps() {
        let cfg = WarHordesConfig::default();
        assert_eq!(standin_count(1.0, &cfg), cfg.min_standins);
        assert_eq!(standin_count(10.0, &cfg), 40);
        assert_eq!(standin_count(500.0, &cfg), cfg.max_standins);
    }

    #[test]
    fn player_fade_hides_under_min_and_fades_smoothly() {
        assert!(player_fade(100.0, 150.0, 210.0).abs() < 1e-5);
        assert!(player_fade(150.0, 150.0, 210.0).abs() < 1e-5);
        assert!((player_fade(180.0, 150.0, 210.0) - 0.5).abs() < 1e-5);
        assert!((player_fade(210.0, 150.0, 210.0) - 1.0).abs() < 1e-5);
        assert!((player_fade(500.0, 150.0, 210.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn layout_snaps_ground_faces_target_and_skips_close_standins() {
        let cfg = WarHordesConfig::default();
        let col = ColumnSpec {
            from: Vec2::new(0.0, 0.0),
            to: Vec2::new(1000.0, 0.0),
            progress: 0.5,
            count: 40,
            seed: 42,
        };
        let mut out = Vec::new();
        // Player at x=500 is right inside the column midpoint -> stand-ins within 150 m are dropped.
        layout_column(&col, Vec2::new(500.0, 0.0), &cfg, &|x, _| x * 0.01, &mut out);
        assert!(out.is_empty(), "all stand-ins within 150 m must be culled");

        // Player far behind at x=0 -> column at x=500 is visible and snaps to terrain_height.
        layout_column(&col, Vec2::ZERO, &cfg, &|x, z| x * 0.02 + z * 0.01, &mut out);
        assert_eq!(out.len(), 40);
        for s in &out {
            assert!(s.position.x > 300.0);
            assert!((s.position.y - (s.position.x * 0.02 + s.position.z * 0.01)).abs() < 1e-4);
            // Facing +X in Godot yaw is -PI/2 (+-0.18 rad jitter).
            assert!((s.yaw + FRAC_PI_2).abs() < 0.25);
            assert!((s.fade - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn collect_columns_includes_horde_moved_and_nearby_big_horde() {
        let rcfg = test_region_cfg();
        let mut state = RegionState::new(&rcfg, 1);
        state.territories[1].horde = 12.0; // ashford at (1500, 0)
        state.territories[2].horde = 20.0; // far at (3500, 0), > 1.6 km away

        let cfg = WarHordesConfig::default();
        let cols = collect_columns(&[], &rcfg, &state, day_progress(2, 6.0), Vec2::ZERO, &cfg);
        assert_eq!(cols.len(), 1);
        assert_eq!(cols[0].from, Vec2::new(1500.0, 0.0));
        assert_eq!(cols[0].to, Vec2::ZERO);
        assert_eq!(cols[0].count, 48);

        // An active HordeMoved from ashford replaces the ambient duplicate.
        let marches = vec![HordeMarch {
            from: "ashford".into(),
            to: "camp".into(),
            size: 10.0,
            start_day: 2,
        }];
        let cols2 = collect_columns(&marches, &rcfg, &state, day_progress(2, 6.0), Vec2::ZERO, &cfg);
        assert_eq!(cols2.len(), 1);
        assert_eq!(cols2[0].count, 40);
        assert!((cols2[0].progress - 0.25).abs() < 1e-5);
    }

    #[test]
    fn war_view_json_parses_hordes_and_ignores_extra_keys() {
        let sample = r#"{"smoke": {"tall": 120}, "hordes": {"maxStandins": 96, "bigHordeMin": 10.0}}"#;
        let cfg = WarHordesConfig::from_json(sample).expect("parse war_view");
        assert_eq!(cfg.max_standins, 96);
        assert!((cfg.big_horde_min - 10.0).abs() < 1e-5);
        assert!((cfg.min_player_dist_m - 150.0).abs() < 1e-5);
    }
}
