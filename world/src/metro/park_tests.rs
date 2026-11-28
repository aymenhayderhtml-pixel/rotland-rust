//! Unit tests for the wild park (R45-02): data checks, the park frame, chunk placement, the
//! scatter (streets, pond, determinism, tree count) and the loot table names.

use glam::Vec2;

use crate::metro::config::MetroConfig;
use crate::metro::damage::{damage_sites, default_damage};
use crate::metro::highway::{Highway, HighwayHeightField};
use crate::metro::jam::plan_jam;
use crate::metro::layout::{MetroLayout, Reserved};
use crate::metro::paint::MetroLook;
use crate::metro::park::{
    ParkLayout, default_park, park_contains, park_in_chunk, park_pond_world, park_site, park_world_to_local,
};
use crate::metro::park_scatter::park_scatter;
use crate::metro::park_strips::{Strip, inner_strips, park_strip_items};
use crate::metro::place::MetroSite;
use crate::metro::places::PlaceChunk;
use crate::metro::state::{MetroWorld, index_towers_by_block};
use crate::metro::towers::plan_towers;
use crate::scatter::PropInstance;

const CHUNK_M: f32 = 64.0; // data: metro.json blockSize
const GROUND_Y: f32 = 12.0; // new: DECISIONS 2026-11-28 (flat test ground)
const FAR_M: f32 = 300.0; // new: DECISIONS 2026-11-28 (a point this far off is outside the park)
const EPS: f32 = 0.01; // new: DECISIONS 2026-11-28 (float slack on world distances)

fn test_metro(yaw: f32) -> MetroWorld {
    let config = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).expect("metro.json");
    let look = MetroLook::load_from_file(paths::repo_path("data/metro.json")).expect("look");
    let site = MetroSite {
        key: config.key.clone(),
        name: config.name.clone(),
        center: Vec2::ZERO,
        yaw,
        ground_y: GROUND_Y,
        half_size: config.size_blocks as f32 * config.block_size * 0.5,
    };
    let layout = MetroLayout::generate(site, &config);
    let towers = plan_towers(&layout, &config);
    let entrance = layout.site.to_world(Vec2::new(0.0, layout.site.half_size));
    let out = (entrance - layout.site.center).normalize_or(Vec2::Y);
    let highway = Highway {
        from_town: "blackwater".into(),
        points: vec![entrance + out * 800.0, entrance],
        width: config.highway.highway_width,
    };
    let highway_field = HighwayHeightField::build(&highway, GROUND_Y, &|_, _| GROUND_Y, &config);
    let jam = plan_jam(&highway, &layout, &config);
    let towers_by_block = index_towers_by_block(&towers);
    let damage = damage_sites(&layout, &towers, default_damage());
    MetroWorld { config, layout, towers, highway, highway_field, jam, look, towers_by_block, damage, car_walls: Default::default(), wire_lines: Default::default() }
}

fn flat(_x: f32, _z: f32) -> f32 {
    GROUND_Y
}

/// Every chunk that could hold part of the park.
fn park_chunks(metro: &MetroWorld) -> Vec<(i32, i32)> {
    let site = park_site(&metro.layout).expect("the reserved park must exist");
    let r = site.half.length() + CHUNK_M;
    let (x0, x1) = (((site.centre.x - r) / CHUNK_M).floor() as i32, ((site.centre.x + r) / CHUNK_M).floor() as i32);
    let (z0, z1) = (((site.centre.y - r) / CHUNK_M).floor() as i32, ((site.centre.y + r) / CHUNK_M).floor() as i32);
    (x0..=x1).flat_map(|cx| (z0..=z1).map(move |cz| (cx, cz))).collect()
}

/// Every park placement, chunk by chunk, merged.
fn whole_park(metro: &MetroWorld) -> Vec<PlaceChunk> {
    park_chunks(metro).into_iter().map(|c| park_in_chunk(metro, c, &flat)).collect()
}

fn xz(p: &PropInstance) -> Vec2 {
    Vec2::new(p.position.x, p.position.z)
}

#[test]
fn default_park_loads_and_matches_the_reserved_rect() {
    let metro = test_metro(0.0);
    let site = park_site(&metro.layout).expect("park site");
    let data = default_park();
    assert_eq!(data.map_label, "Park");
    assert!((site.half.x - data.half_m).abs() < EPS);
    assert!((site.half.y - data.half_m).abs() < EPS);
}

#[test]
fn park_has_nine_reserved_blocks() {
    let metro = test_metro(0.0);
    let n = metro.layout.blocks.iter().filter(|b| b.reserved == Some(Reserved::Park)).count();
    assert_eq!(n, 9, "the park is a 3x3 area of reserved blocks");
}

#[test]
fn from_json_rejects_an_entry_outside_the_park() {
    let json = r#"{
        "halfM": 96.0,
        "pond": { "x": 0.0, "z": 0.0, "radiusM": 5.0, "reedModel": "reeds", "reedCount": 4, "reedRingM": 6.0 },
        "clearRadiusM": 4.0, "pathSlabSpacingM": 1.4, "pathSlabModel": "park_path_slab",
        "pathCoverModel": "leaves_litter", "pathCoverShare": 0.5,
        "props": [ { "model": "bench_wood", "x": 200.0, "z": 0.0, "yaw": 0.0 } ]
    }"#;
    assert!(ParkLayout::from_json(json).is_err());
    assert!(ParkLayout::from_json(&json.replace("200.0", "10.0")).is_ok());
}

#[test]
fn park_contains_its_centre_and_not_a_far_point() {
    let metro = test_metro(0.3);
    let site = park_site(&metro.layout).expect("park site");
    assert!(park_contains(&site, site.centre));
    assert!(!park_contains(&site, site.centre + Vec2::new(FAR_M, 0.0)));
}

#[test]
fn props_and_crates_stay_inside_the_park_and_off_every_street() {
    let metro = test_metro(0.7);
    let site = park_site(&metro.layout).expect("park site");
    let strips = inner_strips(&metro, &site);
    // Only the inner street strips may hold a prop on a street surface (nature takes them back).
    let on_inner = |p: Vec2| strips.iter().any(|s| on_strip(s, park_world_to_local(&site, p)));
    for pc in whole_park(&metro) {
        for p in &pc.props {
            assert!(park_contains(&site, xz(p)), "prop {} outside the park", p.model);
            assert!(metro.layout.street_at(xz(p)).is_none() || on_inner(xz(p)), "prop {} on a street", p.model);
        }
        for c in &pc.crates {
            let p = Vec2::new(c.position.x, c.position.z);
            assert!(park_contains(&site, p), "crate outside the park");
            assert!(metro.layout.street_at(p).is_none() || on_inner(p), "crate on a street");
        }
    }
}

#[test]
fn scatter_is_deterministic() {
    let metro = test_metro(0.0);
    let site = park_site(&metro.layout).expect("park site");
    let a = park_scatter(&metro, &site, default_park());
    let b = park_scatter(&metro, &site, default_park());
    assert!(!a.is_empty());
    assert_eq!(a, b);
}

#[test]
fn tree_count_across_all_chunks_equals_the_data_count() {
    let metro = test_metro(0.0);
    let data = default_park();
    let total: usize = whole_park(&metro)
        .iter()
        .flat_map(|pc| pc.props.iter())
        .filter(|p| data.tree_models.contains(&p.model))
        .count();
    // The park's own trees plus the (half density) trees on the inner street strips.
    let site = park_site(&metro.layout).expect("park site");
    let strip_trees = park_strip_items(&metro, &site, data)
        .iter()
        .filter(|i| data.tree_models.contains(&i.model))
        .count();
    assert_eq!(total, data.tree_count + strip_trees);
}

#[test]
fn pond_reeds_form_a_ring_and_no_tree_stands_in_the_pond() {
    let metro = test_metro(0.4);
    let data = default_park();
    let pond = park_pond_world(&metro).expect("pond");
    let props: Vec<PropInstance> = whole_park(&metro).into_iter().flat_map(|pc| pc.props).collect();

    let reeds: Vec<&PropInstance> = props.iter().filter(|p| p.model == data.pond.reed_model).collect();
    assert_eq!(reeds.len(), data.pond.reed_count);
    for r in reeds {
        let d = (xz(r) - pond).length();
        assert!(d <= data.pond.reed_ring_m + EPS, "reed too far from the pond: {d}");
        assert!(d >= data.pond.radius_m - EPS, "reed inside the pond: {d}");
    }
    for p in props.iter().filter(|p| data.tree_models.contains(&p.model)) {
        assert!((xz(p) - pond).length() > data.pond.radius_m, "tree in the pond");
    }
}

#[test]
fn crates_use_the_park_loot_table_and_the_tables_exist() {
    let metro = test_metro(0.0);
    let crates: Vec<_> = whole_park(&metro).into_iter().flat_map(|pc| pc.crates).collect();
    assert_eq!(crates.len(), default_park().crates.len());
    for c in &crates {
        assert_eq!(c.table.as_deref(), Some("metro_park"));
    }
    let json: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(paths::repo_path("data/loot_tables.json")).expect("loot_tables.json"),
    )
    .expect("loot_tables.json must parse");
    for key in ["metro_park", "metro_stadium"] {
        let entries = json[key]["entries"].as_array().unwrap_or_else(|| panic!("{key} missing"));
        assert!(!entries.is_empty(), "{key} has no entries");
    }
}

/// Position of `p` along and across a straight strip (along in metres, across signed).
fn along_across(s: &Strip, p: Vec2) -> (f32, f32) {
    let dir = (s.b - s.a).normalize_or(Vec2::X);
    let d = p - s.a;
    (d.dot(dir), d.dot(Vec2::new(-dir.y, dir.x)))
}

fn on_strip(s: &Strip, p: Vec2) -> bool {
    let (along, across) = along_across(s, p);
    (0.0..=(s.b - s.a).length()).contains(&along) && across.abs() <= s.width * 0.5
}

#[test]
fn inner_strips_get_scatter_and_outer_boundary_streets_get_none() {
    let metro = test_metro(0.5);
    let site = park_site(&metro.layout).expect("park site");
    let strips = inner_strips(&metro, &site);
    assert!(!strips.is_empty(), "the park has inner street strips");
    for s in &strips {
        let coord = if (s.a.x - s.b.x).abs() < 1e-3 { s.a.x } else { s.a.y };
        assert!(coord.abs() < site.half.x - 1.0, "inner strip on the park edge");
    }
    let items = park_strip_items(&metro, &site, default_park());
    for s in &strips {
        assert!(items.iter().any(|i| on_strip(s, i.local)), "an inner strip has no scatter");
    }
    for i in &items {
        assert!(strips.iter().any(|s| on_strip(s, i.local)), "strip item off the inner strips");
    }
    let cars = items.iter().filter(|i| default_park().inner_street_car_models.contains(&i.model)).count();
    assert!((1..=8).contains(&cars), "wrecks per strip are 1 to 2, got {cars}");
}

#[test]
fn inner_strip_walking_lane_stays_clear() {
    let metro = test_metro(0.0);
    let site = park_site(&metro.layout).expect("park site");
    let lane_half = default_park().inner_street_lane_m * 0.5;
    let strips = inner_strips(&metro, &site);
    for i in &park_strip_items(&metro, &site, default_park()) {
        for s in &strips {
            let (along, across) = along_across(s, i.local);
            let in_run = (0.0..=(s.b - s.a).length()).contains(&along);
            assert!(!(in_run && across.abs() < lane_half), "scatter {} in the walking lane", i.model);
        }
    }
}

/// Distance from `p` to the segment `a`..`b` (test helper).
fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (a + ab * t - p).length()
}

#[test]
fn walkways_start_at_the_park_edge_and_reach_the_features() {
    let layout = default_park();
    // Entrances sit within 4 m of the park edge (the boundary street). // new: DECISIONS 2026-11-28
    let edge_m = 4.0;
    let entrances = layout
        .paths
        .iter()
        .filter(|p| {
            let from = Vec2::from(p.from);
            (from.x.abs() - layout.half_m).abs() < edge_m || (from.y.abs() - layout.half_m).abs() < edge_m
        })
        .count();
    assert!(entrances >= 4, "walkways from the four park entrances ({entrances} found)");
    let to_fountain = layout.paths.iter().any(|p| Vec2::from(p.to) == Vec2::new(-14.0, -6.0));
    let to_cafe = layout.paths.iter().any(|p| Vec2::from(p.to) == Vec2::new(66.0, 6.0));
    assert!(to_fountain && to_cafe);
}

#[test]
fn path_slabs_run_along_their_walkway_not_across_it() {
    let metro = test_metro(0.0);
    let site = park_site(&metro.layout).expect("park site");
    let layout = default_park();
    let items = park_scatter(&metro, &site, layout);
    let slabs: Vec<_> = items.iter().filter(|i| i.model == layout.path_slab_model).collect();
    assert!(!slabs.is_empty());
    let cos_turn = (layout.path_yaw_jitter_rad + EPS).cos();
    for it in &slabs {
        // The slab's long side (local X) as a direction in park-local metres.
        let axis = Vec2::new(it.yaw.cos(), -it.yaw.sin());
        let aligned = layout.paths.iter().any(|p| {
            let (a, b) = (Vec2::from(p.from), Vec2::from(p.to));
            let dir = (b - a).normalize();
            seg_dist(it.local, a, b) < 0.6 && axis.dot(dir).abs() >= cos_turn - EPS
        });
        assert!(aligned, "slab at {:?} (yaw {}) does not run along a walkway", it.local, it.yaw);
    }
}

#[test]
fn some_path_slabs_are_missing_and_most_are_laid() {
    let metro = test_metro(0.0);
    let site = park_site(&metro.layout).expect("park site");
    let layout = default_park();
    let slabs = park_scatter(&metro, &site, layout)
        .iter()
        .filter(|i| i.model == layout.path_slab_model)
        .count();
    let possible: usize = layout
        .paths
        .iter()
        .map(|p| {
            let len = (Vec2::from(p.to) - Vec2::from(p.from)).length();
            (len / layout.path_slab_spacing_m).floor() as usize + 1
        })
        .sum();
    assert!(slabs < possible, "a few slabs are left out ({slabs} of {possible})");
    assert!(slabs * 10 >= possible * 6, "most slabs are laid ({slabs} of {possible})");
}
