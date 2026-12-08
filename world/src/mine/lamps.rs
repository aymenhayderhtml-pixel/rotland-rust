//! Mine lamps (MINE-3, moved here in MINE-3B): along every tunnel at a fixed spacing, just under the
//! ceiling, and on a ring around each hall and cavern. Pure placement, in mine-local metres. The
//! numbers are the `lamps` block of data/mine.json (colour and range are used by the game and the bake).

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
    pub per_hall: usize,
    pub hall_frac: f32,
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

/// Mine-local lamp positions on a ring under each hall and cavern ceiling.
pub fn hall_lamps(cfg: &MineConfig) -> Vec<Vec3> {
    let l = &cfg.lamps;
    let mut out = Vec::new();
    for node in &cfg.nodes {
        if !matches!(node.kind, NodeKind::Hall | NodeKind::Cavern) {
            continue;
        }
        let c = Vec3::from_array(node.pos);
        let r = Vec3::from_array(node.size);
        for i in 0..l.per_hall {
            let angle = TAU * i as f32 / l.per_hall.max(1) as f32;
            let f = l.hall_frac;
            out.push(c + Vec3::new(angle.cos() * r.x * f, r.y * f, angle.sin() * r.z * f));
        }
    }
    out
}

/// Every lamp of the mine in mine-local metres, in a fixed order (tunnels, then halls).
pub fn local_lamps(cfg: &MineConfig) -> Vec<Vec3> {
    (0..cfg.tunnels.len()).flat_map(|t| tunnel_lamps(cfg, t)).chain(hall_lamps(cfg)).collect()
}
