//! Pure landmark placement: seeded draws and the accept closure supplied by the caller.
use glam::{Vec2, Vec3};

use super::config::LandmarkDef;
use crate::poi::PoiInstance;
use crate::random::DotnetRandom;

/// Seed for one landmark: the world seed mixed with the landmark id (FNV-1a).
pub fn landmark_seed(world_seed: i32, id: &str) -> i32 {
    let mut h: u32 = 0x811C_9DC5 ^ world_seed as u32;
    for b in id.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h as i32
}

/// A quarter-turn yaw (radians) from the seed.
pub fn landmark_yaw(seed: i32) -> f32 {
    let mut rng = DotnetRandom::new(seed ^ 0x5EED);
    rng.next(4) as f32 * std::f32::consts::FRAC_PI_2
}

/// First spot of `def.tries` seeded draws inside the square of `max_radius_m` around `origin`
/// that is at least `min_distance_from_spawn` away and passes `accept`.
pub fn find_spot(
    seed: i32,
    def: &LandmarkDef,
    origin: Vec2,
    accept: impl Fn(Vec2) -> bool,
) -> Option<Vec2> {
    let mut rng = DotnetRandom::new(seed);
    for _ in 0..def.tries {
        let fx = rng.next_double() as f32 * 2.0 - 1.0;
        let fz = rng.next_double() as f32 * 2.0 - 1.0;
        let p = origin + Vec2::new(fx, fz) * def.max_radius_m;
        if p.distance(origin) < def.building.min_distance_from_spawn {
            continue;
        }
        if accept(p) {
            return Some(p);
        }
    }
    None
}

/// One POI per landmark that finds a spot. `accept` returns the ground height for an allowed
/// spot, or None. The POI id is the building id, so each landmark exists once.
pub fn landmark_pois(
    world_seed: i32,
    defs: &[LandmarkDef],
    accept: impl Fn(&LandmarkDef, Vec2) -> Option<f32>,
) -> Vec<PoiInstance> {
    defs.iter()
        .filter_map(|def| {
            let seed = landmark_seed(world_seed, &def.building.id);
            let spot = find_spot(seed, def, Vec2::ZERO, |p| accept(def, p).is_some())?;
            let y = accept(def, spot)?;
            let id = def.building.id.clone();
            let poi = PoiInstance::new(id.clone(), id, Vec3::new(spot.x, y, spot.y), landmark_yaw(seed))
                .with_loot_table(def.building.loot_table.clone());
            Some(poi)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(tries: u32) -> LandmarkDef {
        let json = format!(
            r#"{{"id":"poi_test","lot":[10,10],"biome":{{"plains":1.0}},"chancePerChunk":0.0,
            "minFlatness":0.9,"minDistanceFromSpawn":100,"lootTable":"barn","zombies":[1,2],
            "maxReliefM":1.0,"maxRadiusM":500,"minTownM":50,"tries":{tries}}}"#
        );
        serde_json::from_str(&json).unwrap()
    }

    #[test]
    fn seed_depends_on_id_and_is_stable() {
        assert_eq!(landmark_seed(7, "poi_dam"), landmark_seed(7, "poi_dam"));
        assert_ne!(landmark_seed(7, "poi_dam"), landmark_seed(7, "poi_sawmill"));
        assert_ne!(landmark_seed(7, "poi_dam"), landmark_seed(8, "poi_dam"));
    }

    #[test]
    fn yaw_is_a_quarter_turn() {
        for s in 0..50 {
            let y = landmark_yaw(s);
            let turns = y / std::f32::consts::FRAC_PI_2;
            assert!((turns - turns.round()).abs() < 1e-5 && (0.0..4.0).contains(&turns.round()));
        }
    }

    #[test]
    fn spot_respects_radius_and_spawn_distance() {
        let d = def(400);
        let p = find_spot(42, &d, Vec2::ZERO, |_| true).unwrap();
        assert!(p.length() >= 100.0 && p.length() <= 500.0 * 2f32.sqrt());
        assert_eq!(find_spot(42, &d, Vec2::ZERO, |_| true), Some(p));
    }

    #[test]
    fn rejected_everywhere_gives_none() {
        assert!(find_spot(1, &def(50), Vec2::ZERO, |_| false).is_none());
    }

    #[test]
    fn landmark_is_placed_once_with_accepted_height() {
        let defs = vec![def(400)];
        let pois = landmark_pois(9, &defs, |_, p| (p.x > 0.0).then_some(12.5));
        assert_eq!(pois.len(), 1);
        assert_eq!(pois[0].id, "poi_test");
        assert_eq!(pois[0].position.y, 12.5);
        assert!(pois[0].position.x > 0.0);
        assert_eq!(pois[0].loot_table.as_deref(), Some("barn"));
    }

    #[test]
    fn no_accepted_spot_means_no_landmark() {
        assert!(landmark_pois(9, &[def(50)], |_, _| None).is_empty());
    }
}
