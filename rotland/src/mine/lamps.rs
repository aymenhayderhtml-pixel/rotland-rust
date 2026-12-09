//! Mine lamps in the game (MINE-3): the placement lives in `world::mine` (MINE-3B); here each lamp
//! becomes a world-space spot light for the frame's dynamic lighting. `nearest` picks the ones in use.

use engine::render::SpotLight;
use glam::Vec3;
use world::inside_world::InsideLampSettings;
use world::mine::{local_lamps, MineConfig, MineSite};

/// Every lamp of the mine in world metres, in the layout's fixed order (tunnels, then halls).
/// The lamp look comes from the inside-world entry (V10 W3).
pub fn world_lamps(cfg: &MineConfig, site: &MineSite, settings: &InsideLampSettings) -> Vec<SpotLight> {
    local_lamps(cfg)
        .into_iter()
        .map(|p| SpotLight {
            position: site.to_world(p),
            direction: Vec3::NEG_Y,
            range: settings.range_m,
            angle_deg: settings.angle_deg,
            color: Vec3::from_array(settings.rgb),
            energy: settings.energy,
        })
        .collect()
}

/// The `count` lamps nearest to `at` (ties keep their order), nearest first.
pub fn nearest(lamps: &[SpotLight], at: Vec3, count: usize) -> Vec<SpotLight> {
    let mut order: Vec<(f32, usize)> = lamps.iter().enumerate().map(|(i, l)| (l.position.distance_squared(at), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order.into_iter().take(count).map(|(_, i)| lamps[i]).collect()
}
