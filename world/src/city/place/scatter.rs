use glam::{IVec2, Vec2, Vec3};

use super::*;
use crate::city::config::District;
use crate::random::DotnetRandom;
use crate::scatter::ScatterPlacer;
use super::props::in_chunk;

/// Broken fences in Outskirts blocks.
pub(super) fn outskirts_fences(
    generator: &WorldGenerator,
    city: &CityLayout,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    for block in &city.blocks {
        if !block.present || block.district != District::Outskirts || block.coord != coord {
            continue;
        }
        // new: DECISIONS 2026-11-21
        let fence_seed = ScatterPlacer::stable_seed(generator.seed(), coord) ^ 20254;
        let mut rng = DotnetRandom::new(fence_seed);
        // data: city.json fenceBrokenPerBlock
        let count = rng.next(3);
        let b_min = Vec2::new(coord.x as f32 * BLOCK_SIZE, coord.y as f32 * BLOCK_SIZE);
        let b_max = b_min + Vec2::splat(BLOCK_SIZE);
        for _ in 0..count {
            let side = rng.next(4);
            // new: DECISIONS 2026-11-21
            let t = 14.0 + (rng.next_double() as f32) * 36.0;
            let (p, yaw) = match side {
                0 => (Vec2::new(b_min.x + t, b_min.y + SIDEWALK_WIDTH), 0.0),
                1 => (Vec2::new(b_min.x + t, b_max.y - SIDEWALK_WIDTH), std::f32::consts::PI),
                2 => (Vec2::new(b_min.x + SIDEWALK_WIDTH, b_min.y + t), std::f32::consts::FRAC_PI_2),
                _ => (Vec2::new(b_max.x - SIDEWALK_WIDTH, b_min.y + t), -std::f32::consts::FRAC_PI_2),
            };
            if in_chunk(p, coord) {
                let y = generator.height(p.x, p.y);
                candidates.push(PropInstance::new("fence_broken", Vec3::new(p.x, y, p.y), yaw, 1.0));
            }
        }
    }
}

/// Car wrecks along the road from camp to the city entry.
pub(super) fn road_wrecks(
    generator: &WorldGenerator,
    city: &CityLayout,
    coord: IVec2,
    candidates: &mut Vec<PropInstance>,
) {
    if city.road.len() >= 2 {
        let start = city.road[0];
        let end = city.road[1];
        let delta = end - start;
        let len = delta.length();
        if len > 0.0 {
            let dir = delta / len;
            let perp = Vec2::new(-dir.y, dir.x);
            let camp_clear = generator.config().clear_radius;
            let mut d = ROAD_WRECK_SPACING;
            let mut idx = 0;
            while d < len {
                let p_center = start + dir * d;
                let side = if idx % 2 == 0 { ROAD_WRECK_OFFSET } else { -ROAD_WRECK_OFFSET };
                let p = p_center + perp * side;
                if (p - start).length() > camp_clear && in_chunk(p, coord) {
                    // new: DECISIONS 2026-11-21
                    let wreck_seed = generator.seed() ^ (31754 + idx * 1013);
                    let mut r = DotnetRandom::new(wreck_seed);
                    let yaw = (r.next_double() * std::f64::consts::TAU) as f32;
                    let y = generator.height(p.x, p.y);
                    candidates.push(PropInstance::new("car_wreck", Vec3::new(p.x, y, p.y), yaw, 1.0));
                }
                d += ROAD_WRECK_SPACING;
                idx += 1;
            }
        }
    }
}

/// Keeps props at least MIN_PROP_DISTANCE apart, first come first served.
pub(super) fn dedupe(candidates: Vec<PropInstance>) -> Vec<PropInstance> {
    // Ensure no prop is within MIN_PROP_DISTANCE (3.0 m) of another
    let mut result: Vec<PropInstance> = Vec::with_capacity(candidates.len());
    for prop in candidates {
        let mut ok = true;
        for existing in &result {
            let dx = prop.position.x - existing.position.x;
            let dz = prop.position.z - existing.position.z;
            if dx * dx + dz * dz < MIN_PROP_DISTANCE * MIN_PROP_DISTANCE - 1e-4 {
                ok = false;
                break;
            }
        }
        if ok {
            result.push(prop);
        }
    }
    result
}
