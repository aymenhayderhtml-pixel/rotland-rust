use std::f32::consts::TAU;

use glam::{IVec2, Vec2, Vec3};
use paths::repo_path;
use world::lake::island_content::{island_content, load_island_content, IslandContent};
use world::lake::island_loot::{island_cabin_loot, island_loot_in_chunk, island_wreck_loot};
use world::lake::island_place::{island_props, island_props_with};
use world::lake::island_spots::{cabin_placement, chunk_of, motor_spots, wreck_sites};
use world::lake::{Island, LakeZone};
use world::scatter::PropInstance;
use world::{LakeConfig, LakeLayout, LootSpot, PoiConfig, PoiGeometry, PoiInstance, WorldGenerator};

const SEED: i32 = 42;
/// Raw ground under the lake (only used outside the island and the lake bed).
fn raw_height(lake: &LakeLayout) -> f32 {
    lake.water_level - 6.0
}

fn real_world() -> WorldGenerator {
    WorldGenerator::from_data_dir(SEED, repo_path("data")).expect("world from data")
}

fn real_lake() -> LakeLayout {
    real_world().lake().expect("lake present").clone()
}

fn island_of(lake: &LakeLayout) -> Island {
    lake.island.clone().expect("the lake has an island")
}

/// Lake layouts with an island: the real seed-42 world and several other camps and seeds.
fn layouts() -> Vec<LakeLayout> {
    let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
    let mut out = Vec::new();
    let camp = Vec2::new(50.0, 100.0);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0;
        let city = camp + Vec2::new(a.cos(), a.sin()) * 1500.0;
        out.push(LakeLayout::generate(SEED + k, camp, Some(city), &cfg, |_| 10.0));
    }
    for seed in [1, 7, 1234, 9999] {
        out.push(LakeLayout::generate(seed, Vec2::ZERO, None, &cfg, |_| 10.0));
    }
    out
}

/// Chunks that cover the island and its shore, plus the chunks of every wreck and its crate
/// (props and crates are kept per chunk).
fn island_chunks(lake: &LakeLayout, island: &Island) -> Vec<IVec2> {
    let reach = island.ground_radius + 40.0;
    let lo = chunk_of(island.centre - Vec2::splat(reach));
    let hi = chunk_of(island.centre + Vec2::splat(reach));
    let mut out = Vec::new();
    for x in lo.x..=hi.x {
        for z in lo.y..=hi.y {
            out.push(IVec2::new(x, z));
        }
    }
    for site in wreck_sites(lake, island, island_content()) {
        for p in [site.position, site.crate_at] {
            let c = chunk_of(p);
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// Every island prop of a layout, over the chunks of the island and its wrecks.
fn all_props(lake: &LakeLayout, island: &Island, content: &IslandContent) -> Vec<PropInstance> {
    let raw = raw_height(lake);
    island_chunks(lake, island)
        .into_iter()
        .flat_map(|c| island_props_with(SEED, lake, island, content, |p| lake.ground_height(p, raw), c))
        .collect()
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[test]
fn island_content_file_matches_the_defaults() {
    let loaded = load_island_content().expect("data/island_content.json loads");
    assert_eq!(loaded, IslandContent::default(), "the file and the built-in defaults must agree");
    assert_eq!(island_content(), &loaded);
}

#[test]
fn island_content_cabin_poi_is_the_poi_cabin_with_two_zombies() {
    let content = load_island_content().expect("island content");
    assert_eq!(content.cabin_poi, "cabin");
    let poi = PoiConfig::load_from_file(repo_path("data/poi.json")).expect("poi.json");
    let def = poi.get(&content.cabin_poi).expect("poi.json has the cabin");
    assert_eq!(def.zombies, [1, 2], "the cabin's zombies come from poi.json");
    assert_eq!(def.loot_table, "cabin");
}

#[test]
fn island_content_cabin_is_at_the_centre_and_faces_dock_zero() {
    for lake in layouts() {
        let island = island_of(&lake);
        let (at, yaw) = cabin_placement(&lake, &island);
        assert!(at.distance(island.centre) < 1e-3, "cabin stands at the island centre");
        assert!(lake.shore_distance(at) > 0.0, "cabin is on land");
        let dock = lake.docks[0].end;
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let to_dock = (dock - at).normalize();
        assert!(forward.dot(to_dock) > 0.999, "the door (forward) faces dock 0");
    }
}

#[test]
fn island_content_cabin_spot_is_a_poi_in_its_chunk() {
    let wgen = real_world();
    let lake = wgen.lake().expect("lake").clone();
    let island = island_of(&lake);
    let (at, _) = cabin_placement(&lake, &island);
    let (pois, _) = wgen.chunk_contents(chunk_of(at));
    let cabin = pois.iter().find(|p| p.id == "island_cabin").expect("island cabin POI in its chunk");
    assert_eq!(cabin.building_id, "cabin");
    assert_eq!(cabin.loot_table.as_deref(), Some("cabin"));
    assert!(Vec2::new(cabin.position.x, cabin.position.z).distance(at) < 1e-3);
}

#[test]
fn island_content_placement_is_deterministic() {
    let wgen = real_world();
    let lake = wgen.lake().expect("lake").clone();
    let island = island_of(&lake);
    let content = island_content();
    for coord in island_chunks(&lake, &island) {
        let a = island_props(&wgen, &lake, &island, content, coord);
        let b = island_props(&wgen, &lake, &island, content, coord);
        assert_eq!(a.len(), b.len());
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.model, q.model);
            assert_eq!(p.position, q.position);
            assert_eq!(p.yaw, q.yaw);
        }
    }
}

#[test]
fn island_content_props_stay_on_the_island_land() {
    let content = island_content();
    for lake in layouts() {
        let island = island_of(&lake);
        let wrecks: Vec<Vec2> = wreck_sites(&lake, &island, content).iter().map(|w| w.position).collect();
        for prop in all_props(&lake, &island, content) {
            let p = Vec2::new(prop.position.x, prop.position.z);
            if wrecks.iter().any(|w| w.distance(p) < 1e-3) {
                continue; // wrecks sit on the beach or in the shallows, checked below
            }
            assert!(
                island.shore_distance(p) > 0.0,
                "{} at {p:?} is in the water (shore distance {})",
                prop.model,
                island.shore_distance(p)
            );
        }
    }
}

#[test]
fn island_content_motor_spots_and_the_path_stay_open() {
    let content = island_content();
    for lake in layouts() {
        let island = island_of(&lake);
        let (motor, float) = motor_spots(&lake, &island, content);
        let (cabin, _) = cabin_placement(&lake, &island);
        for prop in all_props(&lake, &island, content) {
            let p = Vec2::new(prop.position.x, prop.position.z);
            let name = &prop.model;
            assert!(p.distance(motor) >= content.clear_radius_m, "{name} is too close to the motor wreck spot");
            assert!(p.distance(float) >= content.clear_radius_m, "{name} is too close to the motor float spot");
            assert!(
                dist_to_segment(p, motor, float) >= content.clear_radius_m,
                "{name} is between the motor spots"
            );
            assert!(
                dist_to_segment(p, motor, cabin) >= content.path_half_width_m,
                "{name} blocks the path from the motor beach to the cabin"
            );
        }
    }
}

#[test]
fn island_content_wrecks_rest_at_the_right_depth() {
    let content = island_content();
    for lake in layouts() {
        let island = island_of(&lake);
        let sites = wreck_sites(&lake, &island, content);
        assert_eq!(sites.len(), content.wrecks.len(), "every wreck site is found");
        for site in &sites {
            let p = site.position;
            let depth = lake.depth_at(p);
            if site.model == "rowboat_flipped" {
                assert_eq!(depth, 0.0, "the beach rowboat is dry");
                assert!(lake.shore_distance(p) > 0.0 && lake.shore_distance(p) < lake.config.beach_width);
                assert!(lake.ground_height(p, raw_height(&lake)) > lake.water_level, "rowboat is above the water");
            } else {
                assert!(
                    (content.wreck_depth_m..content.wreck_depth_m + 0.05).contains(&depth),
                    "{} at {p:?} has depth {depth}, want about {}",
                    site.model,
                    content.wreck_depth_m
                );
                println!("island_content wreck {} at {p:?}: depth {depth:.3} m, zone {:?}", site.model, lake.zone_at(p));
            }
        }
    }
}

#[test]
fn island_content_island_wreck_is_shallow_and_not_deep() {
    let content = island_content();
    let lake = real_lake();
    let island = island_of(&lake);
    let sites = wreck_sites(&lake, &island, content);
    let island_wreck = sites.iter().find(|s| s.loot == "cabin" && s.model == "fishing_boat_wreck").expect("island wreck");
    let zone = lake.zone_at(island_wreck.position);
    assert_ne!(zone, LakeZone::Deep, "the island wreck is in shallow water, not the swim zone");
    assert_ne!(zone, LakeZone::Land);
}

#[test]
fn island_content_loot_crates_are_one_per_wreck_on_dry_ground() {
    let wgen = real_world();
    let lake = wgen.lake().expect("lake").clone();
    let island = island_of(&lake);
    let content = island_content();
    let wrecks = island_wreck_loot(&wgen, &lake, content);
    assert_eq!(wrecks.len(), content.wrecks.len(), "one crate per wreck");
    for (crate_spot, site) in wrecks.iter().zip(wreck_sites(&lake, &island, content)) {
        let p = Vec2::new(crate_spot.position.x, crate_spot.position.z);
        assert_eq!(p, site.crate_at);
        assert_eq!(lake.depth_at(p), 0.0, "the crate is not under water");
        assert!(lake.shore_distance(p) >= content.crate_land_margin_m - 1e-3, "the crate is on dry ground");
        assert_eq!(crate_spot.table.as_deref(), Some("cabin"));
        assert_eq!(crate_spot.model.as_deref(), Some("crate_loot"));
    }
}

#[test]
fn island_content_cabin_has_its_containers_inside_the_walls() {
    let wgen = real_world();
    let lake = wgen.lake().expect("lake").clone();
    let island = island_of(&lake);
    let content = island_content();
    let (at, yaw) = cabin_placement(&lake, &island);
    let cabin = PoiInstance::new("island_cabin", "cabin", Vec3::new(at.x, 0.0, at.y), yaw);
    let def = PoiConfig::load_from_file(repo_path("data/poi.json")).expect("poi.json");
    let def = def.get("cabin").expect("cabin def");
    let spots: Vec<LootSpot> = island_cabin_loot(&wgen, &lake, content);
    assert!((2..=4).contains(&spots.len()), "2-4 containers at the cabin, got {}", spots.len());
    assert_eq!(spots.len(), content.cabin_crates.len());
    for spot in &spots {
        assert!(
            PoiGeometry::contains(&cabin, def, spot.position.x, spot.position.z, 0.0),
            "container {} is inside the cabin",
            spot.crate_id
        );
        assert_eq!(spot.table.as_deref(), Some("cabin"));
    }
}

#[test]
fn island_content_loot_chunks_cover_every_crate_once() {
    let wgen = real_world();
    let lake = wgen.lake().expect("lake").clone();
    let island = island_of(&lake);
    let total = island_cabin_loot(&wgen, &lake, island_content()).len()
        + island_wreck_loot(&wgen, &lake, island_content()).len();
    let mut seen: Vec<String> = Vec::new();
    for coord in island_chunks(&lake, &island) {
        for spot in island_loot_in_chunk(&wgen, &lake, coord) {
            assert_eq!(chunk_of(Vec2::new(spot.position.x, spot.position.z)), coord, "crate is in its chunk");
            seen.push(spot.crate_id);
        }
    }
    assert_eq!(seen.len(), total, "every island crate is in exactly one chunk");
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), total, "crate ids are unique");
}

#[test]
fn island_content_props_sit_on_the_island_ground() {
    let lake = real_lake();
    let island = island_of(&lake);
    let content = island_content();
    let raw = raw_height(&lake);
    for prop in all_props(&lake, &island, content) {
        let p = Vec2::new(prop.position.x, prop.position.z);
        let ground = lake.ground_height(p, raw);
        assert!(
            (prop.position.y - ground).abs() < 0.05,
            "{} at {p:?} is at {} but the ground is {ground}",
            prop.model,
            prop.position.y
        );
    }
}

#[test]
fn island_content_solid_props_have_colliders_in_their_scripts() {
    // Props with a collider in their Blender script (`add_collider`). Trees get a trunk collider
    // from the tree system; bushes, reeds and cattails are not solid.
    const SOLID: [&str; 9] = [
        "fishing_boat_wreck",
        "rowboat_flipped",
        "rock_01",
        "rock_02",
        "boulder_big",
        "barrel_rusty",
        "stump",
        "log_fallen",
        "fishing_rack",
    ];
    const NOT_SOLID: [&str; 7] =
        ["tree_pine_01", "tree_pine_02", "tree_broadleaf_01", "tree_birch", "bush_01", "reeds", "cattails"];
    let lake = real_lake();
    let island = island_of(&lake);
    let content = island_content();
    let mut placed: Vec<String> = all_props(&lake, &island, content).into_iter().map(|p| p.model).collect();
    placed.sort();
    placed.dedup();
    for model in &placed {
        let solid = SOLID.contains(&model.as_str());
        assert!(
            solid || NOT_SOLID.contains(&model.as_str()),
            "{model} is not classified as solid or not solid"
        );
        if solid {
            let script = ["props", "boats"]
                .iter()
                .map(|d| repo_path(&format!("tools/blender/{d}/{model}.py")))
                .find(|p| p.exists())
                .unwrap_or_else(|| panic!("no Blender script for {model}"));
            let text = std::fs::read_to_string(&script).expect("script text");
            assert!(text.contains("add_collider"), "{model} has no collider in {}", script.display());
        }
    }
}

#[test]
fn island_content_cabin_yard_props_are_placed() {
    let lake = real_lake();
    let island = island_of(&lake);
    let content = island_content();
    let models: Vec<String> = all_props(&lake, &island, content).into_iter().map(|p| p.model).collect();
    for yard in &content.cabin_yard {
        assert!(models.contains(&yard.model), "yard prop {} is placed", yard.model);
    }
}
