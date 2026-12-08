//! Mine lamps (MINE-3): along every tunnel at a fixed spacing, just under the ceiling, and on a ring
//! around each hall and cavern. Pure placement; the colour and range come from data/mine.json.

use engine::render::SpotLight;
use glam::Vec3;
use std::f32::consts::TAU;
use world::mine::{tunnel_ends, MineConfig, MineSite, NodeKind};

use super::MineGame;

/// Mine-local lamp positions along one tunnel: the first lamp half a spacing in, then one every
/// `lampSpacingM` (so neighbours are exactly one spacing apart); a short tunnel gets its middle.
pub fn tunnel_lamps(cfg: &MineConfig, game: &MineGame, tunnel: usize) -> Vec<Vec3> {
    let (a, b) = tunnel_ends(cfg, tunnel);
    let len = a.distance(b);
    let spacing = game.lamp_spacing_m.max(0.1);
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
            Vec3::new(p.x, p.y + height * 0.5 - game.lamp_ceiling_m, p.z)
        })
        .collect()
}

/// Mine-local lamp positions on a ring under each hall and cavern ceiling.
pub fn hall_lamps(cfg: &MineConfig, game: &MineGame) -> Vec<Vec3> {
    let mut out = Vec::new();
    for node in &cfg.nodes {
        if !matches!(node.kind, NodeKind::Hall | NodeKind::Cavern) {
            continue;
        }
        let c = Vec3::from_array(node.pos);
        let r = Vec3::from_array(node.size);
        for i in 0..game.lamps_per_hall {
            let angle = TAU * i as f32 / game.lamps_per_hall.max(1) as f32;
            let f = game.hall_lamp_frac;
            out.push(c + Vec3::new(angle.cos() * r.x * f, r.y * f, angle.sin() * r.z * f));
        }
    }
    out
}

/// Every lamp of the mine in world metres, in a fixed order (tunnels, then halls).
pub fn world_lamps(cfg: &MineConfig, game: &MineGame, site: &MineSite) -> Vec<SpotLight> {
    let local = (0..cfg.tunnels.len())
        .flat_map(|t| tunnel_lamps(cfg, game, t))
        .chain(hall_lamps(cfg, game));
    let [r, g, b] = game.lamp_rgb;
    local
        .map(|p| SpotLight {
            position: site.to_world(p),
            direction: Vec3::NEG_Y,
            range: game.lamp_range_m,
            angle_deg: game.lamp_angle_deg,
            color: Vec3::new(r, g, b),
            energy: game.lamp_energy,
        })
        .collect()
}

/// The `count` lamps nearest to `at` (ties keep their order), nearest first.
pub fn nearest(lamps: &[SpotLight], at: Vec3, count: usize) -> Vec<SpotLight> {
    let mut order: Vec<(f32, usize)> = lamps.iter().enumerate().map(|(i, l)| (l.position.distance_squared(at), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order.into_iter().take(count).map(|(_, i)| lamps[i]).collect()
}
