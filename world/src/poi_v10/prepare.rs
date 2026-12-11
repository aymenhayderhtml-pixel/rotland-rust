//! Places the landmarks for a built world, using the real terrain, biomes and towns.
use glam::Vec2;

use super::cache::store;
use super::config::{LandmarkConfig, LandmarkDef};
use super::place::landmark_pois;
use crate::generator::WorldGenerator;
use crate::poi::PoiPlacer;

/// Call once after the generator is built. Stores this world's landmarks for the chunk placer.
pub fn prepare(generator: &WorldGenerator, config: &LandmarkConfig) {
    let pois = landmark_pois(generator.seed(), &config.landmarks, |def, p| ground_ok(generator, def, p));
    store(generator.seed(), pois);
}

/// Ground height at `p` when a landmark may stand there, else None.
fn ground_ok(generator: &WorldGenerator, def: &LandmarkDef, p: Vec2) -> Option<f32> {
    let b = &def.building;
    let (hw, hd) = (b.half_width(), b.half_depth());
    let mut lo = f32::MAX;
    let mut hi = f32::MIN;
    for (dx, dz) in [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd), (0.0, 0.0)] {
        let h = generator.height(p.x + dx, p.y + dz);
        lo = lo.min(h);
        hi = hi.max(h);
    }
    if hi - lo > def.max_relief_m {
        return None;
    }
    if PoiPlacer::biome_weight(b, generator.biome(p.x, p.y)) <= 0.0 {
        return None;
    }
    let near_town = generator
        .towns()
        .iter()
        .any(|t| t.center.distance(p) < t.radius + def.min_town_m);
    if near_town {
        return None;
    }
    Some(generator.height(p.x, p.y))
}
