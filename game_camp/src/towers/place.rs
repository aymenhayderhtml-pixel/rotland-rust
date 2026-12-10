//! Seeded radio tower placement on hills (pure: only a height and a blocked test are needed).

use glam::Vec2;
use world::random::DotnetRandom;

use super::config::TowerConfigData;

/// One radio tower placed in the world (XZ metres).
#[derive(Clone, Debug, PartialEq)]
pub struct TowerSpot {
    /// Stable id (`tower_<index>`), used by the save.
    pub id: String,
    pub position: Vec2,
}

/// Places `count` towers on the highest hills within `searchRadiusM` of the origin, deterministic
/// from the seed. A grid point's score is its height minus the average height around it
/// (`hillProbeM`), so a hill beats a flat spot of the same height. Blocked points (water, buildings)
/// are skipped, and the towers keep `minSpacingM` apart (halved only when the area runs out).
pub fn place_towers(
    seed: i32,
    cfg: &TowerConfigData,
    height: impl Fn(f32, f32) -> f32,
    blocked: impl Fn(Vec2) -> bool,
) -> Vec<TowerSpot> {
    let mut rng = DotnetRandom::new(seed);
    let step = cfg.search_step_m.max(1.0);
    let radius = cfg.search_radius_m.max(step);
    let reach = (radius / step).ceil() as i32;
    let jitter = step * JITTER_FRACTION;
    let probe = cfg.hill_probe_m.max(1.0);
    let dirs = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];

    let mut candidates: Vec<(f32, Vec2)> = Vec::new();
    for gz in -reach..=reach {
        for gx in -reach..=reach {
            let base = Vec2::new(gx as f32 * step, gz as f32 * step);
            if base.length() > radius {
                continue;
            }
            let p = base
                + Vec2::new(
                    (rng.next_double() as f32 - 0.5) * 2.0 * jitter,
                    (rng.next_double() as f32 - 0.5) * 2.0 * jitter,
                );
            if p.length() > radius || blocked(p) {
                continue;
            }
            let around = dirs
                .iter()
                .map(|d| height(p.x + d.x * probe, p.y + d.y * probe))
                .sum::<f32>()
                / dirs.len() as f32;
            candidates.push((height(p.x, p.y) - around, p));
        }
    }
    // Highest hill first; equal scores keep the seeded grid order (a stable sort).
    candidates.sort_by(|a, b| b.0.total_cmp(&a.0));

    let mut spacing = cfg.min_spacing_m.max(0.0);
    let mut picked = pick(&candidates, cfg.count, spacing);
    while picked.len() < cfg.count as usize && spacing > 0.0 {
        spacing *= 0.5;
        picked = pick(&candidates, cfg.count, spacing);
    }
    picked
        .into_iter()
        .enumerate()
        .map(|(i, position)| TowerSpot {
            id: format!("tower_{i}"),
            position,
        })
        .collect()
}

/// How much of a grid step the seeded jitter moves a candidate.
// new: DECISIONS 2026-12-10 (tower jitter keeps the hills from lining up on the grid)
const JITTER_FRACTION: f32 = 0.35;

/// Greedily takes candidates in order, keeping `spacing` between the picked ones.
fn pick(candidates: &[(f32, Vec2)], count: u32, spacing: f32) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    for &(_, p) in candidates {
        if out.iter().any(|q| q.distance(p) < spacing) {
            continue;
        }
        out.push(p);
        if out.len() >= count as usize {
            break;
        }
    }
    out
}
