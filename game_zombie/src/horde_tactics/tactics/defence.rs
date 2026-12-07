//! Sector defence scoring and crawler far-shot evasion.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use super::super::config::{CrawlerTacticsConfig, DefenceWeightsConfig};
use super::camp_side::{to_camp_world, CampSide};
use crate::influence::CampSectors;

/// Guard defence input for [`compute_sector_defences`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenceGuard {
    pub position: Vec3,
    pub is_tower: bool,
}

/// Snapshot of camp defences used to populate `CampSectors` and choose the weakest wall.
#[derive(Clone, Debug, Default)]
pub struct DefenceInputs<'a> {
    pub camp_center: Vec3,
    pub camp_yaw: f32,
    pub wall_radius: f32,
    pub walls_level: u8,
    pub wall_hp_frac: f32,
    pub guards: &'a [DefenceGuard],
    pub base_part_positions: &'a [Vec3],
}

/// Maps sector index `0..count` of `CampSectors` to its camp-local direction `(cos, sin)`.
pub fn sector_local_dir(sector: usize, count: usize) -> Vec2 {
    let n = count.max(1) as f32;
    let angle = ((sector as f32 + 0.5) / n) * TAU - PI;
    Vec2::new(angle.cos(), angle.sin())
}

/// Maps a sector index `0..count` to the nearest `CampSide`.
pub fn sector_to_side(sector: usize, count: usize) -> CampSide {
    CampSide::from_local(sector_local_dir(sector, count))
}

/// Computes defence score for each sector in `sectors` from wall HP, guards/towers, and base parts.
pub fn compute_sector_defences(
    sectors: &mut CampSectors,
    input: &DefenceInputs<'_>,
    cfg: &DefenceWeightsConfig,
) {
    let count = sectors.count();
    let wall_base = if input.walls_level > 0 {
        cfg.wall_health_weight * input.wall_hp_frac.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let cover_range = cfg.guard_cover_range_m.max(1.0);
    let part_range = cfg.base_part_range_m.max(1.0);

    for s in 0..count {
        let dir = sector_local_dir(s, count);
        let wall_pt = to_camp_world(
            input.camp_center,
            input.camp_yaw,
            dir.x * input.wall_radius,
            dir.y * input.wall_radius,
        );
        let wall_xz = Vec2::new(wall_pt.x, wall_pt.z);
        let mut def = wall_base;

        for g in input.guards {
            let d = Vec2::new(g.position.x, g.position.z).distance(wall_xz);
            if d <= cover_range {
                let falloff = 1.0 - (d / cover_range) * 0.5;
                let w = if g.is_tower {
                    cfg.tower_guard_weight
                } else {
                    cfg.guard_weight
                };
                def += w * falloff;
            }
        }
        for &p in input.base_part_positions {
            let d = Vec2::new(p.x, p.z).distance(wall_xz);
            if d <= part_range {
                def += cfg.base_part_weight;
            }
        }
        sectors.set_defence(s, def);
    }
}

/// Returns `[North, East, South, West]` aggregated defence scores from `CampSectors`.
pub fn side_defences_from_sectors(sectors: &CampSectors) -> [f32; 4] {
    let (_, defs) = sectors.sector_scores();
    let count = sectors.count();
    let mut totals = [0.0_f32; 4];
    let mut counts = [0usize; 4];
    for (i, &d) in defs.iter().enumerate() {
        let s = sector_to_side(i, count).index();
        totals[s] += d;
        counts[s] += 1;
    }
    for i in 0..4 {
        if counts[i] > 0 {
            totals[i] /= counts[i] as f32;
        }
    }
    totals
}

/// Deterministic check for whether a crawler's low profile causes a distant guard shot to miss.
pub fn crawler_evades_far_shot(
    dist_m: f32,
    roll_0_to_1: f32,
    cfg: &CrawlerTacticsConfig,
) -> bool {
    // new: DECISIONS 2026-12-06 (crawlers gain low-profile evasion past 8 m)
    if dist_m <= 8.0 {
        return false;
    }
    roll_0_to_1 < cfg.guard_miss_bonus.clamp(0.0, 0.9)
}
