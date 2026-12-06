//! What burns in the world (R89): roads and towns do not, the biome decides the rest.

use game::fire::FuelKind;
use glam::Vec2;
use world::WorldGenerator;

/// The camp centre (the first settlement), where the ground is kept clear of fire.
pub fn camp_xz(wg: &WorldGenerator) -> Option<Vec2> {
    wg.settlements().first().map(|s| Vec2::new(s.center.x, s.center.z))
}

/// The fuel under a world point (x, z): road (within `road_half_m` of a road), town (bare),
/// otherwise by biome: forest undergrowth, grass on plains, snow, water in swamps, stone, bare sand.
pub fn fuel_at(wg: &WorldGenerator, road_half_m: f32, p: Vec2) -> FuelKind {
    if wg.roads().distance_to_road(p).is_some_and(|(d, _)| d <= road_half_m) {
        return FuelKind::Road;
    }
    if wg.town_at(p.x, p.y).is_some() {
        return FuelKind::Bare;
    }
    match wg.biome(p.x, p.y).key() {
        "forest" => FuelKind::Bush,
        "snow" => FuelKind::Snow,
        "swamp" => FuelKind::Water,
        "mountains" => FuelKind::Stone,
        "desert" => FuelKind::Bare,
        _ => FuelKind::Grass,
    }
}
