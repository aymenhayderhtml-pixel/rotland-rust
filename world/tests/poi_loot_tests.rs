//! R54-03: about half of the normal POI cabins hold the island cabin's three crates, on the floor,
//! inside the walls, with the door corridor free. Ids never reuse a random crate id.

use glam::{IVec2, Vec3};
use paths::repo_path;
use world::lake::island_content::island_content;
use world::lake::island_loot::island_cabin_loot;
use world::poi::{PoiGeometry, PoiInstance, PoiPlacer};
use world::poi_loot::{cabin_crates, cabin_has_crates, poi_loot_config};
use world::{LootSpot, WorldGenerator};

const SEEDS: [i32; 4] = [42, 7, 11, 99];
/// Chunks checked in each direction around the spawn camp (64 m chunks).
const RANGE: i32 = 20;
/// Cabin floor top above the cabin's position.y (island_content.json cabinFloorM).
const CABIN_FLOOR_M: f32 = 0.1; // data: island_content.json cabinFloorM
/// Keeps every crate centre this far inside the lot walls.
const WALL_MARGIN: f32 = 0.3;
/// Cabin frame door corridor: x within +-0.6 and z from -2.35 to -0.9 must stay free.
const DOOR_HALF_X: f32 = 0.6;
const DOOR_Z: (f32, f32) = (-2.35, -0.9);

fn world(seed: i32) -> WorldGenerator {
    WorldGenerator::from_data_dir(seed, repo_path("data")).expect("world from data")
}

/// Every normal cabin (PoiPlacer output) in the range, for one seed.
fn cabins(wgen: &WorldGenerator) -> Vec<PoiInstance> {
    let mut out = Vec::new();
    for x in -RANGE..=RANGE {
        for z in -RANGE..=RANGE {
            out.extend(
                PoiPlacer::place(wgen, wgen.poi_config(), IVec2::new(x, z))
                    .into_iter()
                    .filter(|p| p.building_id == "cabin"),
            );
        }
    }
    out
}

/// Every normal cabin in the range for all test seeds, with its world.
fn cabin_set() -> Vec<(WorldGenerator, Vec<PoiInstance>)> {
    SEEDS
        .iter()
        .map(|&seed| {
            let wgen = world(seed);
            let found = cabins(&wgen);
            (wgen, found)
        })
        .collect()
}

/// A random crate id has the form `{x}_{z}_{n}` (see world/src/loot.rs).
fn is_random_crate_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('_').collect();
    parts.len() == 3 && parts.iter().all(|p| p.parse::<i64>().is_ok())
}

#[test]
fn r54_03_about_half_of_the_normal_cabins_get_crates() {
    let mut total = 0;
    let mut with_crates = 0;
    for (wgen, found) in cabin_set() {
        let share = poi_loot_config().cabin_crate_share;
        for cabin in &found {
            total += 1;
            if cabin_has_crates(wgen.seed(), &cabin.id, share) {
                with_crates += 1;
            }
        }
    }
    assert!(total >= 200, "only {total} normal cabins found, need at least 200");
    let fraction = with_crates as f32 / total as f32;
    assert!(
        (0.4..=0.6).contains(&fraction),
        "{with_crates} of {total} cabins ({fraction:.3}) get crates, expected 40-60%"
    );
}

#[test]
fn r54_03_the_share_decides_every_cabin() {
    for seed in SEEDS {
        for i in 0..200 {
            let id = format!("poi_{i}_{seed}");
            assert!(!cabin_has_crates(seed, &id, 0.0), "share 0 must give no crates ({id})");
            assert!(cabin_has_crates(seed, &id, 1.0), "share 1 must give crates ({id})");
        }
    }
}

#[test]
fn r54_03_the_same_seed_gives_the_same_crates_twice() {
    for seed in [42, 7] {
        let wgen = world(seed);
        let found = cabins(&wgen);
        let first = cabin_crates(&wgen, &found);
        let again = cabin_crates(&world(seed), &found);
        assert!(!first.is_empty(), "seed {seed} gives no cabin crates at all");
        assert_eq!(first, again, "seed {seed} changed between two runs");
    }
}

#[test]
fn r54_03_each_cabin_gets_three_crates_or_none() {
    for (wgen, found) in cabin_set() {
        for cabin in &found {
            let spots = cabin_crates(&wgen, std::slice::from_ref(cabin));
            assert!(spots.is_empty() || spots.len() == 3, "{} got {} crates", cabin.id, spots.len());
        }
    }
}

#[test]
fn r54_03_each_crate_stands_on_the_floor_top() {
    let mut checked = 0;
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        for cabin in &found {
            let spots = cabin_crates(&wgen, std::slice::from_ref(cabin));
            for spot in &spots {
                checked += 1;
                let floor_y = cabin.position.y + CABIN_FLOOR_M;
                assert!((spot.position.y - floor_y).abs() < 1e-5, "{} at y {} != floor {floor_y}", spot.crate_id, spot.position.y);
            }
            if spots.is_empty() {
                continue;
            }
            let p = PoiGeometry::footprint(cabin.position.x, cabin.position.z, cabin.yaw, def.half_width(), def.half_depth());
            for corner in &p[..4] {
                let excess = wgen.height(corner.x, corner.y) - (cabin.position.y + CABIN_FLOOR_M);
                assert!(excess <= 1e-3, "{} lot corner is {excess:.3} m above its crate floor", cabin.id);
            }
        }
    }
    assert!(checked >= 3, "no cabin crates to check");
}

#[test]
fn r54_03_crates_stand_inside_the_lot_walls() {
    let mut checked = 0;
    for (wgen, found) in cabin_set() {
        let def = wgen.poi_config().get("cabin").expect("cabin def");
        for cabin in &found {
            for spot in cabin_crates(&wgen, std::slice::from_ref(cabin)) {
                checked += 1;
                let (lx, lz) = PoiGeometry::to_local(cabin, spot.position.x, spot.position.z);
                assert!(lx.abs() <= def.half_width() - WALL_MARGIN, "{} x {lx} is outside the walls", spot.crate_id);
                assert!(lz.abs() <= def.half_depth() - WALL_MARGIN, "{} z {lz} is outside the walls", spot.crate_id);
            }
        }
    }
    assert!(checked >= 3, "no cabin crates to check");
}

#[test]
fn r54_03_the_door_corridor_stays_free() {
    let mut checked = 0;
    for (wgen, found) in cabin_set() {
        for cabin in &found {
            for spot in cabin_crates(&wgen, std::slice::from_ref(cabin)) {
                checked += 1;
                let (lx, lz) = PoiGeometry::to_local(cabin, spot.position.x, spot.position.z);
                let in_door = lx.abs() <= DOOR_HALF_X && lz >= DOOR_Z.0 && lz <= DOOR_Z.1;
                assert!(!in_door, "{} stands in the door corridor at ({lx}, {lz})", spot.crate_id);
            }
        }
    }
    assert!(checked >= 3, "no cabin crates to check");
}

#[test]
fn r54_03_ids_are_unique_and_never_random_or_island_ids() {
    // Ids only need to be unique inside one world (one seed), like every other crate id.
    for seed in SEEDS {
        let wgen = world(seed);
        let mut ids: Vec<String> = Vec::new();
        for spot in cabin_crates(&wgen, &cabins(&wgen)) {
            assert!(!is_random_crate_id(&spot.crate_id), "{} looks like a random crate id", spot.crate_id);
            assert!(!spot.crate_id.starts_with("island_"), "{} reuses an island id", spot.crate_id);
            ids.push(spot.crate_id);
        }
        let before = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), before, "seed {seed}: some cabin crate ids repeat");
    }
}

#[test]
fn r54_03_island_cabin_output_is_unchanged() {
    let wgen = world(42);
    let lake = wgen.lake().expect("lake").clone();
    let spots: Vec<LootSpot> = island_cabin_loot(&wgen, &lake, island_content());
    let ids: Vec<&str> = spots.iter().map(|s| s.crate_id.as_str()).collect();
    assert_eq!(ids, ["island_cabin_0", "island_cabin_1", "island_cabin_2"]);
    for spot in &spots {
        assert_eq!(spot.table.as_deref(), Some("cabin"));
        assert_eq!(spot.model.as_deref(), Some("crate_loot"));
    }
}

#[test]
fn r54_03_other_pois_get_no_crates() {
    let wgen = world(42);
    let at = Vec3::new(10.0, 3.0, 10.0);
    let not_cabins = vec![
        PoiInstance::new("poi_1_1", "house", at, 0.0),
        PoiInstance::new("island_cabin", "cabin", at, 0.0),
        PoiInstance::new("city_3", "cabin", at, 0.0),
        PoiInstance::new("lake_village_2", "cabin", at, 0.0),
    ];
    assert!(cabin_crates(&wgen, &not_cabins).is_empty());
}

#[test]
fn r54_03_chunk_crates_include_normal_cabin_crates() {
    let wgen = world(42);
    let mut found = 0;
    for x in -8..=8 {
        for z in -8..=8 {
            found += wgen.chunk_crates(IVec2::new(x, z)).iter().filter(|s| s.crate_id.starts_with("poi_")).count();
        }
    }
    assert!(found >= 3, "no normal cabin crates reach the chunk crate list (found {found})");
}
