use glam::Vec2;
use paths::repo_path;

use crate::lake::layout::{FishingSpotKind, LakeLayout};

use super::load_test_cfg;

#[test]
fn lake_ground_height_carving() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    let raw_h = 25.0;
    let layout = LakeLayout::generate(42, camp, Some(city), &cfg, |_| raw_h);

    let center_h = layout.ground_height(layout.center, raw_h);
    let expected_center_h = layout.water_level - cfg.max_depth;
    assert!(
        (center_h - expected_center_h).abs() < 1e-4,
        "Center ground height should be water_level - maxDepth ({expected_center_h}), got {center_h}"
    );

    let beach_spot = layout
        .fishing_spots
        .iter()
        .find(|s| s.kind == FishingSpotKind::Beach)
        .unwrap();
    let beach_h = layout.ground_height(beach_spot.position, raw_h);
    assert!(
        beach_h >= layout.water_level - 1e-4
            && beach_h <= layout.water_level + cfg.water_level_above_shore + 1e-4,
        "Beach height should be just above water: {beach_h} vs water_level {}",
        layout.water_level
    );

    let far_points = [
        camp,
        Vec2::new(5000.0, 5000.0),
        Vec2::new(-4000.0, 2000.0),
        layout.center + Vec2::new(2000.0, 0.0),
    ];
    for far in far_points {
        let h = layout.ground_height(far, raw_h);
        assert_eq!(
            h, raw_h,
            "Far point {far} must have unchanged ground height"
        );
    }
}

#[test]
fn lake_contains_region() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    let layout = LakeLayout::generate(42, camp, Some(city), &cfg, |_| 10.0);

    assert!(layout.contains_region(layout.center));
    for pt in &layout.shore {
        assert!(layout.contains_region(*pt));
    }
    for lot in &layout.village_lots {
        assert!(layout.contains_region(lot.center));
    }
    for dock in &layout.docks {
        assert!(layout.contains_region(dock.start));
        assert!(layout.contains_region(dock.end));
    }

    assert!(!layout.contains_region(camp));
    assert!(!layout.contains_region(Vec2::new(5000.0, 5000.0)));
}

#[test]
fn lake_attached_in_from_data_dir() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir)
        .expect("WorldGenerator::from_data_dir");
    assert!(wgen.lake().is_some());
    let lake = wgen.lake().unwrap();
    assert!(lake.water_level > 0.0);
    assert_eq!(lake.docks.len(), 3);
    assert_eq!(lake.village_lots.len(), 8);
}

#[test]
fn lake_far_from_city_and_camp() {
    let data_dir = repo_path("data");
    for seed in [1, 7, 42, 100, 999] {
        let wgen = crate::generator::WorldGenerator::from_data_dir(seed, &data_dir).unwrap();
        let lake = wgen.lake().expect("lake present");
        let camp = wgen.settlements()[0].center;
        let camp_p = Vec2::new(camp.x, camp.z);

        assert!(!lake.contains_region(camp_p));
        assert!(lake.center.distance(camp_p) > 1000.0);

        if let Some(city) = wgen.city() {
            let city_center = city.origin + Vec2::splat(city.size * 0.5);
            assert!(!lake.contains_region(city_center));
            assert!(!city.contains(lake.center));
            assert!(lake.center.distance(city_center) > 2000.0);

            // Bounding boxes do not overlap
            let (lake_min, lake_max) = lake.water_bounds();
            let city_half = city.size * 0.5;
            let city_min = city_center - Vec2::splat(city_half);
            let city_max = city_center + Vec2::splat(city_half);
            let x_overlap = lake_min.x <= city_max.x && lake_max.x >= city_min.x;
            let y_overlap = lake_min.y <= city_max.y && lake_max.y >= city_min.y;
            assert!(!(x_overlap && y_overlap), "lake bounding box overlaps city box");
        }
    }
}

#[test]
fn lake_ground_under_deep_water_is_below_water_level() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let lake = wgen.lake().expect("lake present");

    let (h_center, _) = wgen.sample(lake.center.x, lake.center.y);
    assert!(h_center < lake.water_level, "lake center height {h_center} should be below water level {}", lake.water_level);
    let depth = lake.water_level - h_center;
    assert!(depth >= lake.config.max_depth - 0.5, "deep water depth {depth} should be near max_depth {}", lake.config.max_depth);
}

#[test]
fn lake_beach_paint_is_sand_colored() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let lake = wgen.lake().expect("lake present");

    let shore_pt = lake.shore[0];
    let u = (shore_pt - lake.center).normalize();
    let beach_pt = shore_pt + u * (lake.config.beach_width * 0.5);

    let painted = lake.paint(crate::generator::WorldGenerator::PLAINS_GRASS, beach_pt.x, beach_pt.y);
    let expected_sand = lake.sand_color();
    assert!((painted.r - expected_sand.r).abs() < 1e-3);
    assert!((painted.g - expected_sand.g).abs() < 1e-3);
    assert!((painted.b - expected_sand.b).abs() < 1e-3);

    // Warm beige: red channel > green channel > blue channel
    assert!(painted.r > painted.g);
    assert!(painted.g > painted.b);
}

#[test]
fn lake_chunk_in_water_has_no_trees() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let lake = wgen.lake().expect("lake present");

    let cx = (lake.center.x / crate::generator::WorldGenerator::CHUNK_SIZE).floor() as i32;
    let cy = (lake.center.y / crate::generator::WorldGenerator::CHUNK_SIZE).floor() as i32;
    let coord = glam::IVec2::new(cx, cy);

    let (_, props) = wgen.chunk_contents(coord);
    let tree_count = props.iter().filter(|p| p.is_tree() || p.model.starts_with("tree")).count();
    assert_eq!(tree_count, 0, "chunk in deep water should have 0 trees");
    assert!(props.is_empty(), "chunk in deep water should have no props");
}

#[test]
fn lake_dock_props_line_up_with_docks() {
    let data_dir = repo_path("data");
    let wgen = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let lake = wgen.lake().expect("lake present");

    for (dock_idx, dock) in lake.docks.iter().enumerate() {
        let dir = dock.forward();
        let chunk_size = crate::generator::WorldGenerator::CHUNK_SIZE;
        let c_start = glam::IVec2::new((dock.start.x / chunk_size).floor() as i32, (dock.start.y / chunk_size).floor() as i32);
        let c_end = glam::IVec2::new((dock.end.x / chunk_size).floor() as i32, (dock.end.y / chunk_size).floor() as i32);

        let mut dock_props = Vec::new();
        for cx in c_start.x.min(c_end.x)..=c_start.x.max(c_end.x) {
            for cy in c_start.y.min(c_end.y)..=c_start.y.max(c_end.y) {
                let (_, props) = wgen.chunk_contents(glam::IVec2::new(cx, cy));
                for p in props {
                    if p.model == "dock_section" || p.model == "dock_end" {
                        let to_p = Vec2::new(p.position.x, p.position.z) - dock.start;
                        let along = to_p.dot(dir);
                        let perp_dist = (to_p - dir * along).length();
                        if along >= -1.0 && along <= dock.length() + 1.0 && perp_dist < 0.1 {
                            dock_props.push(p);
                        }
                    }
                }
            }
        }

        assert!(!dock_props.is_empty(), "dock {dock_idx} should have placed props");
        for dp in &dock_props {
            assert!((dp.yaw - dock.yaw).abs() < 1e-4, "dock prop yaw must match dock yaw");
            assert!(dp.position.y > lake.water_level, "dock prop deck y must be above water level");
            assert!((dp.position.y - dock.deck_y).abs() < 1e-4, "dock prop height must match dock deck_y");
        }
    }
}

#[test]
fn lake_same_seed_same_lake() {
    let data_dir = repo_path("data");
    let wgen1 = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let wgen2 = crate::generator::WorldGenerator::from_data_dir(42, &data_dir).unwrap();
    let wgen3 = crate::generator::WorldGenerator::from_data_dir(43, &data_dir).unwrap();

    let lake1 = wgen1.lake().unwrap();
    let lake2 = wgen2.lake().unwrap();
    let lake3 = wgen3.lake().unwrap();

    assert_eq!(lake1, lake2);
    assert_ne!(lake1, lake3);
}

#[test]
fn lake_docks_deck_y_above_water_level() {
    let cfg = load_test_cfg();
    let camp = Vec2::ZERO;
    let city = Vec2::new(1500.0, 0.0);
    for seed in [1, 7, 42, 100, 999] {
        let layout = LakeLayout::generate(seed, camp, Some(city), &cfg, |_| 10.0);
        assert!(!layout.docks.is_empty());
        for (i, dock) in layout.docks.iter().enumerate() {
            assert!(
                dock.deck_y > layout.water_level,
                "seed {seed} dock {i} deck y {} must be above water level {}",
                dock.deck_y,
                layout.water_level
            );
            assert!(
                (dock.deck_y - (layout.water_level + cfg.docks.deck_height)).abs() < 1e-4,
                "dock {i} deck y should be water_level + deck_height"
            );
        }
    }
}
