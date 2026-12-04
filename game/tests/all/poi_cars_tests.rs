//! R56-03: parked cars beside gas stations and houses (pure rules).

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use glam::{Vec2, Vec3};
use game::poi_cars::{
    candidate_parking_spots, car_footprint_corners, convex_overlap, drop_position, first_clear_spot,
    footprint_samples, lot_corners, parked_car_yaw, point_in_footprint, spot_is_clear, SpotSamples,
};
use game::{Cars, CarSpawnRules, VehicleConfigData};

const EPS: f32 = 1e-3;

fn clear() -> SpotSamples {
    SpotSamples {
        water_in_footprint: false,
        in_poi_lot: false,
        tree_in_footprint: false,
        ground_spread_m: 0.0,
    }
}

fn cfg_with_chance(chance: f32) -> VehicleConfigData {
    VehicleConfigData {
        spawn_chance: chance,
        spawn_buildings: vec!["gas_station".into(), "house_small".into()],
        ..VehicleConfigData::default()
    }
}

fn close(a: Vec2, b: Vec2) -> bool {
    (a - b).length() < EPS
}

#[test]
fn poi_cars_house_east_spot_is_gap_outside_wall() {
    // house_small lot 9 x 7, gap 3.5: east spot sits 4.5 + 3.5 = 8 m from centre.
    let spots = candidate_parking_spots(Vec2::ZERO, 0.0, 4.5, 3.5, 3.5);
    assert!(close(spots[0], Vec2::new(8.0, 0.0)), "east spot {:?}", spots[0]);
    assert!(close(spots[1], Vec2::new(-8.0, 0.0)), "west spot {:?}", spots[1]);
    assert!(close(spots[2], Vec2::new(0.0, 7.0)), "+z spot {:?}", spots[2]);
    assert!(close(spots[3], Vec2::new(0.0, -7.0)), "-z spot {:?}", spots[3]);
}

#[test]
fn poi_cars_half_turn_matches_existing_parking_formula() {
    let spots = candidate_parking_spots(Vec2::new(10.0, -4.0), FRAC_PI_2, 4.5, 3.5, 3.5);
    let old = CarSpawnRules::poi_parking_xz(Vec3::new(10.0, 0.0, -4.0), FRAC_PI_2, 4.5);
    assert!(close(spots[0], old), "new {:?} old {:?}", spots[0], old);
    // Turned a quarter: east points south (-z) from the centre.
    assert!(close(spots[0], Vec2::new(10.0, -12.0)), "east spot {:?}", spots[0]);
}

#[test]
fn poi_cars_wants_car_for_gas_station_and_house_at_full_chance() {
    let cfg = cfg_with_chance(1.0);
    for seed in 0..50 {
        assert!(CarSpawnRules::wants_car(seed, "poi_1", "gas_station", &cfg));
        assert!(CarSpawnRules::wants_car(seed, "poi_1", "house_small", &cfg));
    }
}

#[test]
fn poi_cars_no_car_for_building_not_listed() {
    let cfg = cfg_with_chance(1.0);
    assert!(!CarSpawnRules::wants_car(1, "poi_1", "shed", &cfg));
}

#[test]
fn poi_cars_no_car_when_roll_is_above_chance() {
    let mut cfg = cfg_with_chance(0.5);
    let seed = (0..1000)
        .find(|&s| game::spawn_rules::car_roll(s, "poi_x", game::spawn_rules::SPAWN_SALT) > 0.5)
        .expect("a high roll seed");
    assert!(!CarSpawnRules::wants_car(seed, "poi_x", "house_small", &cfg));
    cfg.spawn_chance = 1.0;
    assert!(CarSpawnRules::wants_car(seed, "poi_x", "house_small", &cfg));
}

#[test]
fn poi_cars_ensure_makes_one_record_per_poi() {
    let cfg = cfg_with_chance(1.0);
    let colours = cfg.colours.clone();
    let mut cars = Cars::new(cfg);
    let spot = Vec2::new(8.0, 0.0);
    assert!(cars.ensure_poi_car("poi_7", "house_small", spot, 3.0, 0.0, 42));
    assert!(!cars.ensure_poi_car("poi_7", "house_small", spot, 3.0, 0.0, 42));
    assert_eq!(cars.live_count(), 1);
    assert!(cars.has_record("car_poi_7"));
    let car = cars.get("car_poi_7").expect("live car");
    assert!(colours.contains(&car.colour), "colour {}", car.colour);
}

#[test]
fn poi_cars_existing_record_is_kept() {
    let cfg = cfg_with_chance(1.0);
    let mut cars = Cars::new(cfg.clone());
    cars.spawn_car("car_poi_9", "blue", Vec3::new(1.0, 2.0, 3.0), 0.5, 1.0, cfg.health);
    assert!(!cars.ensure_poi_car("poi_9", "gas_station", Vec2::new(40.0, 40.0), 0.0, 0.0, 42));
    let car = cars.get("car_poi_9").expect("kept car");
    assert_eq!(car.colour, "blue");
}

#[test]
fn poi_cars_colour_and_fuel_inside_data_range() {
    let cfg = cfg_with_chance(1.0);
    let tank = cfg.tank_litres;
    for seed in 0..50 {
        let id = "car_poi_r";
        let colour = CarSpawnRules::colour_for(seed, id, &cfg);
        assert!(cfg.colours.contains(&colour));
        let fuel = CarSpawnRules::fuel_for(seed, id, &cfg);
        assert!(fuel >= cfg.spawn_fuel_min_frac * tank - EPS, "fuel {fuel}");
        assert!(fuel <= cfg.spawn_fuel_max_frac * tank + EPS, "fuel {fuel}");
    }
}

#[test]
fn poi_cars_clear_spot_needs_every_check_to_pass() {
    assert!(spot_is_clear(&clear(), 0.6));
    let water = SpotSamples { water_in_footprint: true, ..clear() };
    let lot = SpotSamples { in_poi_lot: true, ..clear() };
    let tree = SpotSamples { tree_in_footprint: true, ..clear() };
    let slope = SpotSamples { ground_spread_m: 0.7, ..clear() };
    assert!(!spot_is_clear(&water, 0.6));
    assert!(!spot_is_clear(&lot, 0.6));
    assert!(!spot_is_clear(&tree, 0.6));
    assert!(!spot_is_clear(&slope, 0.6));
    let flat = SpotSamples { ground_spread_m: 0.6, ..clear() };
    assert!(spot_is_clear(&flat, 0.6), "spread equal to the max is clear");
}

#[test]
fn poi_cars_first_clear_spot_skips_blocked_ones_in_order() {
    let spots = [Vec2::new(1.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(3.0, 0.0), Vec2::new(4.0, 0.0)];
    let check = |s: Vec2| {
        if s.x == 1.0 {
            SpotSamples { water_in_footprint: true, ..clear() }
        } else if s.x == 2.0 {
            SpotSamples { ground_spread_m: 9.0, ..clear() }
        } else {
            clear()
        }
    };
    assert_eq!(first_clear_spot(&spots, 0.6, check), Some(Vec2::new(3.0, 0.0)));
    let all_blocked = |_: Vec2| SpotSamples { tree_in_footprint: true, ..clear() };
    assert_eq!(first_clear_spot(&spots, 0.6, all_blocked), None);
}

#[test]
fn poi_cars_footprint_samples_are_padded_corners_mids_and_centre() {
    let pts = footprint_samples(Vec2::ZERO, 0.0, 0.8, 1.9);
    // padded: half width 1.3, half length 2.4
    assert!(close(pts[0], Vec2::new(-1.3, -2.4)));
    assert!(close(pts[2], Vec2::new(1.3, 2.4)));
    assert!(close(pts[4], Vec2::new(0.0, -2.4)));
    assert!(close(pts[5], Vec2::new(1.3, 0.0)));
    assert!(close(pts[8], Vec2::ZERO));
}

#[test]
fn poi_cars_point_in_footprint_follows_car_yaw() {
    assert!(point_in_footprint(Vec2::new(1.2, 2.3), Vec2::ZERO, 0.0, 0.8, 1.9));
    assert!(!point_in_footprint(Vec2::new(1.4, 0.0), Vec2::ZERO, 0.0, 0.8, 1.9));
    // Turned a quarter: the long side now runs along world x.
    assert!(point_in_footprint(Vec2::new(2.3, 0.0), Vec2::ZERO, FRAC_PI_2, 0.8, 1.9));
    assert!(!point_in_footprint(Vec2::new(0.0, 2.3), Vec2::ZERO, FRAC_PI_2, 0.8, 1.9));
}

#[test]
fn poi_cars_drop_height_and_yaw() {
    let at = drop_position(Vec2::new(1.0, 2.0), 5.0);
    assert!((at - Vec3::new(1.0, 6.0, 2.0)).length() < EPS, "{at:?}");
    assert!((parked_car_yaw(0.0) - FRAC_PI_2).abs() < EPS);
    assert!((parked_car_yaw(PI) - (PI + FRAC_PI_2)).abs() < EPS);
}

#[test]
fn poi_cars_old_save_without_poi_cars_still_loads() {
    let mut cars = Cars::new(cfg_with_chance(1.0));
    cars.from_save(&serde_json::json!({}));
    assert_eq!(cars.live_count(), 0);
    assert!(!cars.has_record("car_poi_1"));
}

#[test]
fn poi_cars_lone_house_on_flat_ground_gets_its_car_on_the_east_spot() {
    // Godot rule: east side first. The car is turned by its own yaw and checked against the
    // exact lot (no margin), so its own building does not block the east spot.
    for poi_yaw in [0.0_f32, 1.1, -2.0] {
        let poi = Vec2::new(100.0, -50.0);
        let (hw, hd) = (4.5, 3.5);
        let spots = candidate_parking_spots(poi, poi_yaw, hw, hd, 3.5);
        let lot = lot_corners(poi, poi_yaw, hw, hd);
        let car_yaw = parked_car_yaw(poi_yaw);
        let spot = first_clear_spot(&spots, 0.6, |s| SpotSamples {
            in_poi_lot: convex_overlap(&car_footprint_corners(s, car_yaw, 0.8, 1.9), &lot),
            ..clear()
        });
        assert!(close(spot.expect("a spot"), spots[0]), "yaw {poi_yaw}: {spot:?}");
    }
}

#[test]
fn poi_cars_car_footprint_runs_along_its_forward_axis() {
    // Car yaw PI/2: forward is world -x (car_solid: forward = rot * -Z), so length runs along x.
    let corners = car_footprint_corners(Vec2::ZERO, FRAC_PI_2, 0.8, 1.9);
    let max_x = corners.iter().map(|p| p.x).fold(f32::MIN, f32::max);
    let max_z = corners.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    assert!((max_x - 2.4).abs() < EPS, "max x {max_x}");
    assert!((max_z - 1.3).abs() < EPS, "max z {max_z}");
}

#[test]
fn poi_cars_convex_overlap_separates_and_overlaps() {
    let unit = lot_corners(Vec2::ZERO, 0.0, 1.0, 1.0);
    let inside = lot_corners(Vec2::new(0.5, 0.0), 0.0, 1.0, 1.0);
    let apart = lot_corners(Vec2::new(2.5, 0.0), 0.0, 1.0, 1.0);
    assert!(convex_overlap(&unit, &inside));
    assert!(!convex_overlap(&unit, &apart));
    // A square turned 45 degrees reaches about 1.41 from its centre along the axes.
    let diamond_near = lot_corners(Vec2::new(2.3, 0.0), FRAC_PI_4, 1.0, 1.0);
    let diamond_far = lot_corners(Vec2::new(2.5, 0.0), FRAC_PI_4, 1.0, 1.0);
    assert!(convex_overlap(&unit, &diamond_near));
    assert!(!convex_overlap(&unit, &diamond_far));
}
