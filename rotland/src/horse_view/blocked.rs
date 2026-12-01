//! Where a wild horse must not step: lake and river water, buildings, towns, the city, camp walls
//! and the metro site. Cheap checks only (called several times per horse per frame).

use glam::Vec2;
use world::{SettlementGround, WorldGenerator};

/// True where a horse can't stand. Does NOT cover trees, rocks, fences, cars, props or player walls.
pub fn blocked_at(wgen: &WorldGenerator, x: f32, z: f32) -> bool {
    let p = Vec2::new(x, z);
    wgen.lake().is_some_and(|l| l.shore_distance(p) < 0.0)
        || wgen.rivers().water_at(x, z).is_some()
        || wgen.indoors(x, z)
        || wgen.town_at(x, z).is_some()
        || wgen.city().is_some_and(|c| c.contains(p))
        || SettlementGround::in_clear_zone(wgen.settlements(), x, z, 0.0, wgen.config().clear_radius)
        || wgen.metro_world().is_some_and(|m| m.layout.near(p))
}
