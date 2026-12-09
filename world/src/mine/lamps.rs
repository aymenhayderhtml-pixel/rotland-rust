//! Mine lamps (MINE-3, moved here in MINE-3B): along every tunnel at a fixed spacing, just under the
//! ceiling, and around each hall and cavern (a ring near the walls plus a row hung under the ceiling
//! over the main floor, MINE-8B). Pure placement, in mine-local metres. The numbers are the `lamps`
//! block of data/mine.json (colour and range are used by the game and the bake).

use glam::Vec3;
use serde::Deserialize;
use std::f32::consts::TAU;

use super::config::{MineConfig, NodeKind};
use super::layout::tunnel_ends;

/// The `lamps` block of data/mine.json: placement, colour and energy, and the baked cave light.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LampConfig {
    pub spacing_m: f32,
    pub ceiling_m: f32,
    /// Lamps on the wall ring of each hall and cavern.
    pub per_hall: usize,
    /// The wall ring sits at this fraction of the hall half-size (horizontal).
    pub hall_frac: f32,
    /// The wall ring sits at this fraction of the hall half-height.
    pub hall_ring_up_frac: f32,
    /// Spacing of the ceiling row over a hall's main floor.
    pub hall_spacing_m: f32,
    /// The ceiling row spans this fraction of the hall's long half-axis each way.
    pub hall_row_frac: f32,
    /// The ceiling row hangs this far under the ellipsoid ceiling.
    pub hall_drop_m: f32,
    /// Warm lamp colour, sRGB.
    pub rgb: [f32; 3],
    pub range_m: f32,
    pub energy: f32,
    pub angle_deg: f32,
    /// Baked intensity that maps to the top of the vertex alpha byte.
    pub baked_max: f32,
    pub shadow_steps: usize,
    pub soft_k: f32,
    pub bias_m: f32,
    pub step_min_m: f32,
    pub step_max_m: f32,
}

/// Mine-local lamp positions along one tunnel: the first lamp half a spacing in, then one every
/// `spacing_m` (so neighbours are exactly one spacing apart); a short tunnel gets its middle.
pub fn tunnel_lamps(cfg: &MineConfig, tunnel: usize) -> Vec<Vec3> {
    let l = &cfg.lamps;
    let (a, b) = tunnel_ends(cfg, tunnel);
    let len = a.distance(b);
    let spacing = l.spacing_m.max(0.1); // new: DECISIONS 2026-12-08 (mine) (guard: a spacing below 10 cm is a typo)
    let height = cfg.tunnels[tunnel].height;
    let mut along = Vec::new();
    let mut d = spacing * 0.5;
    while d < len {
        along.push(d);
        d += spacing;
    }
    if along.is_empty() {
        along.push(len * 0.5);
    }
    along
        .into_iter()
        .map(|d| {
            let p = a + (b - a) * (d / len.max(1e-3));
            Vec3::new(p.x, p.y + height * 0.5 - l.ceiling_m, p.z)
        })
        .collect()
}

/// Mine-local lamp positions of one hall or cavern (empty for the other node kinds): a ring near
/// the walls at mid height, then a row hung under the ceiling along the long axis over the floor.
pub fn hall_lamps_for(cfg: &MineConfig, node: usize) -> Vec<Vec3> {
    let l = &cfg.lamps;
    let Some(n) = cfg.nodes.get(node) else { return Vec::new() };
    if !matches!(n.kind, NodeKind::Hall | NodeKind::Cavern) {
        return Vec::new();
    }
    let c = Vec3::from_array(n.pos);
    let r = Vec3::from_array(n.size);
    let mut out = Vec::with_capacity(l.per_hall + 1);
    for i in 0..l.per_hall {
        let angle = TAU * i as f32 / l.per_hall.max(1) as f32;
        out.push(
            c + Vec3::new(
                angle.cos() * r.x * l.hall_frac,
                r.y * l.hall_ring_up_frac,
                angle.sin() * r.z * l.hall_frac,
            ),
        );
    }
    let along_x = r.x >= r.z;
    let half = if along_x { r.x } else { r.z } * l.hall_row_frac;
    let spacing = l.hall_spacing_m.max(0.1); // new: DECISIONS 2026-12-09 (mine detail) (guard)
    let count = ((2.0 * half) / spacing).floor() as usize + 1;
    for k in 0..count {
        let u = -half + k as f32 * spacing;
        let rel = if along_x { Vec3::new(u, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, u) };
        // Follow the ellipsoid ceiling: the horizontal fraction fixes the ceiling height.
        let h = (rel / r).length();
        let ceiling = r.y * (1.0 - h * h).max(0.0).sqrt();
        out.push(c + rel + Vec3::Y * (ceiling - l.hall_drop_m));
    }
    out
}

/// Mine-local lamp positions on the wall ring and the ceiling row of every hall and cavern.
pub fn hall_lamps(cfg: &MineConfig) -> Vec<Vec3> {
    (0..cfg.nodes.len()).flat_map(|i| hall_lamps_for(cfg, i)).collect()
}

/// Every lamp of the mine in mine-local metres, in a fixed order (tunnels, then halls).
pub fn local_lamps(cfg: &MineConfig) -> Vec<Vec3> {
    (0..cfg.tunnels.len()).flat_map(|t| tunnel_lamps(cfg, t)).chain(hall_lamps(cfg)).collect()
}
