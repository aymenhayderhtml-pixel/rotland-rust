//! Bunker lamps: every data lamp becomes a world-space spot light. `nearest` picks the ones in use
//! (the inside-world entry sets their cold white look and how many light moving things).

use engine::render::SpotLight;
use glam::Vec3;
use world::bunker::{BunkerConfig, BunkerSite};
use world::inside_world::InsideLampSettings;

/// One lamp in the world, and whether it blinks.
pub struct BunkerLamp {
    pub light: SpotLight,
    pub flicker: bool,
}

/// Every bunker lamp in world metres, in data order.
pub fn world_lamps(cfg: &BunkerConfig, site: &BunkerSite, settings: &InsideLampSettings) -> Vec<BunkerLamp> {
    cfg.lamps
        .iter()
        .map(|l| BunkerLamp {
            light: SpotLight {
                position: site.to_world(Vec3::from_array(l.at)),
                direction: Vec3::NEG_Y,
                range: settings.range_m,
                angle_deg: settings.angle_deg,
                color: Vec3::from_array(settings.rgb),
                energy: settings.energy,
            },
            flicker: l.flicker,
        })
        .collect()
}

/// The `count` lamps nearest to `at` (ties keep their order), nearest first, with flickering lamps
/// blinked off by time (the same lamp is on or off for every frame at that time).
pub fn nearest(lamps: &[BunkerLamp], at: Vec3, count: usize, time: f32) -> Vec<SpotLight> {
    let mut order: Vec<(f32, usize)> =
        lamps.iter().enumerate().map(|(i, l)| (l.light.position.distance_squared(at), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    order
        .into_iter()
        .take(count)
        .filter(|(_, i)| {
            let l = &lamps[*i];
            !l.flicker || (time * 9.0 + *i as f32 * 1.7).sin() > -0.4
        })
        .map(|(_, i)| lamps[i].light)
        .collect()
}
