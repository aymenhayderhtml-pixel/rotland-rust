use std::f32::consts::TAU;

use glam::Vec2;
use paths::repo_path;
use world::lake::{Island, LakeZone};
use world::{Color, LakeConfig, LakeLayout, WorldGenerator};

const SEED: i32 = 42;

/// The real lake of the seed 42 world, with its island.
fn real_lake() -> LakeLayout {
    let wgen = WorldGenerator::from_data_dir(SEED, repo_path("data")).expect("world from data");
    wgen.lake().expect("lake present").clone()
}

fn island_of(lake: &LakeLayout) -> Island {
    lake.island.clone().expect("the lake has an island")
}

/// 16 unit directions around a point.
fn directions() -> Vec<Vec2> {
    (0..16)
        .map(|i| {
            let a = i as f32 * TAU / 16.0;
            Vec2::new(a.cos(), a.sin())
        })
        .collect()
}

fn assert_close(a: f32, b: f32, tol: f32, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: {a} vs {b} (tolerance {tol})");
}

fn assert_color_eq(a: Color, b: Color, what: &str) {
    assert_close(a.r, b.r, 1e-6, what);
    assert_close(a.g, b.g, 1e-6, what);
    assert_close(a.b, b.b, 1e-6, what);
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[test]
fn island_signs_land_and_water() {
    let lake = real_lake();
    let isl = island_of(&lake);

    assert!(lake.shore_distance(isl.centre) > 0.0, "island centre must be land");
    assert_eq!(lake.depth_at(isl.centre), 0.0);
    assert_eq!(lake.zone_at(isl.centre), LakeZone::Land);

    for dir in directions() {
        let inside = isl.point_out(dir, -10.0);
        assert!(lake.shore_distance(inside) > 0.0, "10 m inside must be land");
        assert_eq!(lake.depth_at(inside), 0.0, "10 m inside must have no depth");

        let outside = isl.point_out(dir, 10.0);
        assert!(lake.shore_distance(outside) < 0.0, "10 m outside must be water");
        assert!(lake.depth_at(outside) > 0.0, "10 m outside must be deep enough to swim");
    }
}

#[test]
fn island_height_is_continuous_and_flat_on_top() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let raw = lake.water_level - 6.0;

    let top = lake.ground_height(isl.centre, raw);
    assert_close(top, lake.water_level + isl.rise, 0.05, "flat top height");

    for dir in directions() {
        let mut prev = lake.ground_height(isl.centre, raw);
        for k in 1..=320 {
            let p = isl.centre + dir * (k as f32 * 0.25);
            let h = lake.ground_height(p, raw);
            assert!(
                (h - prev).abs() <= 0.2,
                "ground jumps by {} at {} m out (dir {dir})",
                (h - prev).abs(),
                k as f32 * 0.25
            );
            prev = h;
        }
    }
}

#[test]
fn island_ground_matches_generator() {
    let wgen = WorldGenerator::from_data_dir(SEED, repo_path("data")).expect("world from data");
    let lake = wgen.lake().expect("lake present").clone();
    let isl = island_of(&lake);

    let mut samples = vec![isl.centre];
    for dir in directions() {
        samples.push(isl.point_out(dir, -4.0)); // beach
        samples.push(isl.point_out(dir, 3.0)); // shelf
    }
    for p in samples {
        let (generated, _) = wgen.sample(p.x, p.y);
        let from_lake = lake.ground_height(p, generated);
        assert_close(generated, from_lake, 0.1, &format!("generator ground at {p}"));
    }
}

#[test]
fn island_shelf_is_shallow_near_the_waterline() {
    let lake = real_lake();
    let isl = island_of(&lake);

    let boats: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(repo_path("data/boats.json")).unwrap())
            .unwrap();
    let min_depth = boats["minWaterDepthM"].as_f64().expect("minWaterDepthM") as f32;

    for dir in directions() {
        let at_12 = lake.depth_at(isl.point_out(dir, 12.0));
        assert!(at_12 <= 1.5, "depth 12 m out is {at_12}, expected at most 1.5 m");

        let at_5 = lake.depth_at(isl.point_out(dir, 5.0));
        assert!(
            at_5 >= min_depth,
            "depth 5 m out is {at_5}, a boat needs at least {min_depth} m"
        );
    }
}

#[test]
fn island_deep_water_exists_all_around() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let mut no_island = lake.clone();
    no_island.island = None;

    for dir in directions() {
        let p = isl.point_out(dir, 60.0);
        let depth = lake.depth_at(p);
        let old = no_island.depth_at(p);
        assert!(
            depth >= old.min(4.0) - 1e-5,
            "depth 60 m out is {depth}, expected at least min(4, old lake depth {old})"
        );
    }
}

#[test]
fn island_paint_middle_is_grass() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let grass = WorldGenerator::PLAINS_GRASS;

    let painted = lake.paint(grass, isl.centre.x, isl.centre.y);
    assert_color_eq(painted, grass, "island middle keeps the grass palette");
    assert!(painted.g > painted.r && painted.g > painted.b, "island middle must be green");
}

#[test]
fn island_paint_waterline_is_sand() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let grass = WorldGenerator::PLAINS_GRASS;

    for dir in directions() {
        let p = isl.point_out(dir, -1.0);
        let painted = lake.paint(grass, p.x, p.y);
        assert!(
            painted.r > painted.g && painted.g > painted.b,
            "waterline colour must be warm sand, got {painted:?}"
        );
    }
}

#[test]
fn island_landing_spot_is_on_the_waterline() {
    let lake = real_lake();
    let isl = island_of(&lake);

    for dir in directions() {
        let landing = isl.landing_spot(isl.centre + dir);
        assert!(
            isl.shore_distance(landing).abs() < 0.1,
            "landing spot is {} m off the waterline",
            isl.shore_distance(landing)
        );
        assert!(isl.shore_distance(isl.point_out(dir, 10.0)) < 0.0);
        assert!(isl.shore_distance(isl.point_out(dir, -5.0)) > 0.0);
    }
}

#[test]
fn island_water_sheet_stays_out_of_the_island() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let mesh = lake.build_water_mesh();
    let list = mesh.to_triangle_list();
    assert!(!list.is_empty());

    for tri in list.chunks(3) {
        let c3 = (tri[0] + tri[1] + tri[2]) / 3.0;
        let centroid = Vec2::new(c3.x, c3.z);
        assert!(
            isl.shore_distance(centroid) <= 3.0,
            "water triangle centroid {centroid} is {} m inside the island",
            isl.shore_distance(centroid)
        );
    }
}

#[test]
fn island_absent_when_config_has_no_block() {
    let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
    let mut no_block = cfg.clone();
    no_block.island = None;
    let camp = Vec2::new(100.0, -50.0);
    let city = Vec2::new(1600.0, -50.0);

    let with = LakeLayout::generate(SEED, camp, Some(city), &cfg, |_| 15.0);
    let without = LakeLayout::generate(SEED, camp, Some(city), &no_block, |_| 15.0);
    assert!(without.island.is_none());
    assert!(with.island.is_some());

    let mut checked = 0;
    for dir in directions() {
        for r in [0.0_f32, 40.0, 80.0, 150.0, 220.0, 290.0] {
            let p = without.center + dir * r;
            assert_eq!(without.shore_distance(p), without.outer_shore_distance(p));
            if with.island.as_ref().unwrap().shore_distance(p) < -50.0 {
                checked += 1;
                assert_eq!(with.depth_at(p), without.depth_at(p), "depth at {p}");
                assert_eq!(with.zone_at(p), without.zone_at(p), "zone at {p}");
            }
        }
    }
    assert!(checked >= 20, "only {checked} points were far from the island");
}

#[test]
fn island_is_clear_of_docks_and_the_trip_route() {
    let lake = real_lake();
    let isl = island_of(&lake);

    for dock in &lake.docks {
        for end in [dock.start, dock.end] {
            assert!(
                isl.centre.distance(end) >= 80.0,
                "island is {} m from a dock end",
                isl.centre.distance(end)
            );
        }
    }

    let dock = &lake.docks[0];
    let route_end = lake.center * 2.0 - dock.end;
    let gap = dist_to_segment(isl.centre, dock.end, route_end);
    let clearance = gap - isl.ground_radius;
    assert!(clearance >= 25.0, "trip route passes {clearance} m from the island waterline");
}

/// Twelve layouts with different camp and city directions and seeds.
fn many_layouts() -> Vec<LakeLayout> {
    let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
    let mut out = Vec::new();
    let camp = Vec2::new(50.0, 100.0);
    for k in 0..8 {
        let a = k as f32 * TAU / 8.0;
        let city = camp + Vec2::new(a.cos(), a.sin()) * 1500.0;
        out.push(LakeLayout::generate(SEED + k, camp, Some(city), &cfg, |_| 10.0));
    }
    for seed in [1, 7, 1234, 9999] {
        out.push(LakeLayout::generate(seed, Vec2::ZERO, None, &cfg, |_| 10.0));
    }
    out
}

#[test]
fn island_seed_42_spot_is_near_the_old_offset() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let old = lake.center + Vec2::new(90.0, -40.0);
    let gap = isl.centre.distance(old);
    println!("island centre {:?}, old fixed spot {:?}, difference {gap:.3} m", isl.centre, old);
    assert!(gap <= 3.0, "island centre is {gap} m from the old spot");
}

#[test]
fn island_clearances_hold_in_many_layouts() {
    let (mut min_route, mut min_dock, mut min_shore) = (f32::MAX, f32::MAX, f32::MAX);
    let layouts = many_layouts();
    assert!(layouts.len() >= 8);
    for lake in &layouts {
        let isl = island_of(lake);
        assert!(!lake.docks.is_empty(), "every layout has docks");
        let dock0 = &lake.docks[0];
        let route_end = lake.center * 2.0 - dock0.end;
        for dir in directions() {
            let wl = isl.landing_spot(isl.centre + dir);

            let route = dist_to_segment(wl, dock0.end, route_end);
            min_route = min_route.min(route);
            assert!(route >= 25.0, "waterline {route} m from the trip route, layout {}", lake.center);

            for dock in &lake.docks {
                let d = dist_to_segment(wl, dock.start, dock.end);
                min_dock = min_dock.min(d);
                assert!(d >= 80.0, "waterline {d} m from a dock, layout {}", lake.center);
            }

            let shore = -lake.outer_shore_distance(wl);
            min_shore = min_shore.min(shore);
            assert!(shore >= 30.0, "waterline only {shore} m inside the outer shore");
        }
    }
    println!(
        "layouts {}: smallest clearances: trip route {min_route:.2} m, dock {min_dock:.2} m, outer shore {min_shore:.2} m",
        layouts.len()
    );
}

#[test]
fn island_zones_go_land_beach_shallow_deep_out_from_the_island() {
    let lake = real_lake();
    let isl = island_of(&lake);
    let mut no_island = lake.clone();
    no_island.island = None;
    for dir in directions() {
        let mut zones = Vec::new();
        let mut prev_shelf = 0.0_f32;
        let mut r = 0.0_f32;
        while r <= 60.0 {
            let p = isl.centre + dir * r;
            let zone = lake.zone_at(p);
            if zones.last() != Some(&zone) {
                zones.push(zone);
            }
            // Across the shelf the island's own depth only increases, and the depth is the
            // smaller of that and the lake's own basin depth (the basin can shallow out
            // toward its far shore, which is not an island effect).
            let shelf = isl.shelf_depth(p, lake.config.max_depth);
            if r > isl.ground_radius {
                assert!(shelf >= prev_shelf - 1e-4, "shelf fell at {r} m out: {shelf} < {prev_shelf}");
            }
            prev_shelf = shelf;
            let basin = no_island.depth_at(p);
            assert_eq!(lake.depth_at(p), basin.min(shelf), "depth at {r} m out");
            r += 0.5;
        }
        assert_eq!(
            zones,
            vec![LakeZone::Land, LakeZone::Beach, LakeZone::Shallow, LakeZone::Deep],
            "zones walking out from the island centre"
        );
    }
}
