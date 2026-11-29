//! Rowing boat rules: config, motion, shore and dock stops, get in/out, dock spots, saves.

use std::f32::consts::FRAC_PI_2;

use game_player::boats::{
    Boat, BoatConfig, BoatControls, GetOutSpot, StepEvent, can_get_in, dock_spot_side_m,
    dock_spots, float_y, get_out_spot, hull_hits_dock, restore, step, to_json,
};
use game_player::swimming::is_on_dock;
use glam::Vec2;
use paths::repo_path;
use world::{Dock, LakeConfig, LakeLayout, LakeZone};

fn test_lake() -> LakeLayout {
    let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
    LakeLayout::generate(
        12345,
        Vec2::new(100.0, -50.0),
        Some(Vec2::new(1600.0, -50.0)),
        &cfg,
        |_| 15.0,
    )
}

/// Shore point on the ray from the lake centre along +X, and the inward direction (toward centre).
fn shore_and_inward(lake: &LakeLayout) -> (Vec2, Vec2) {
    shore_and_inward_dir(lake, Vec2::X)
}

fn shore_and_inward_dir(lake: &LakeLayout, u: Vec2) -> (Vec2, Vec2) {
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    while lake.shore_distance(lake.center + u * hi) < 0.0 {
        hi *= 2.0;
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if lake.shore_distance(lake.center + u * mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lake.center + u * hi, -u)
}

/// A shore point whose approach path is far from every dock (the boat
/// must meet the shallows, not a dock).
fn shore_away_from_docks(lake: &LakeLayout) -> (Vec2, Vec2) {
    let min_gap = 30.0; // test-only clearance from any dock segment
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        let (shore, inward) = shore_and_inward_dir(lake, Vec2::new(a.cos(), a.sin()));
        let clear = lake.docks.iter().all(|d| {
            (0..=10).all(|k| {
                let q = d.start + (d.end - d.start) * (k as f32 / 10.0);
                (0..=80).all(|m| (shore + inward * m as f32).distance(q) > min_gap)
            })
        });
        if clear {
            return (shore, inward);
        }
    }
    panic!("no dock-free shore direction");
}

/// Distance from the shore (along inward) where depth first reaches `threshold`.
fn offshore_where_depth(lake: &LakeLayout, shore: Vec2, inward: Vec2, threshold: f32) -> f32 {
    let mut d = 0.0_f32;
    while d < 150.0 {
        if lake.depth_at(shore + inward * d) >= threshold {
            return d;
        }
        d += 0.05;
    }
    150.0
}

/// Yaw that makes the boat's forward point along `dir`.
fn yaw_facing(dir: Vec2) -> f32 {
    dir.x.atan2(dir.y)
}

fn boat_at(pos: Vec2, yaw: f32) -> Boat {
    Boat {
        id: "test".to_string(),
        pos,
        yaw,
        speed: 0.0,
    }
}

#[test]
fn boats_config_default_matches_file() {
    let file = BoatConfig::from_repo().expect("data/boats.json must parse");
    assert_eq!(file, BoatConfig::default());
    assert_eq!(file.zombie_wade.max_depth_m, 0.5);
    assert_eq!(file.cruise_speed_mps, 2.5);
    assert_eq!(file.noise_radius_m, 0.0);
}

#[test]
fn boats_motion_cruise_reaches_speed() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let mut boat = boat_at(lake.center, 0.0);
    let controls = BoatControls { row: 1.0, turn: 0.0 };
    for _ in 0..200 {
        step(&mut boat, controls, 0.1, &lake, &cfg);
    }
    assert!((boat.speed - cfg.cruise_speed_mps).abs() < 1e-3, "speed {}", boat.speed);
}

#[test]
fn boats_motion_row_back_is_slower() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let mut boat = boat_at(lake.center, 0.0);
    let controls = BoatControls { row: -1.0, turn: 0.0 };
    for _ in 0..200 {
        step(&mut boat, controls, 0.1, &lake, &cfg);
    }
    assert!((boat.speed + cfg.reverse_speed_mps).abs() < 1e-3, "speed {}", boat.speed);
    assert!(boat.speed >= -cfg.reverse_speed_mps - 1e-3);
}

#[test]
fn boats_motion_turn_and_forward_axis() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let east = boat_at(lake.center, -FRAC_PI_2);
    let fwd = east.forward();
    assert!((fwd.x - 1.0).abs() < 1e-5 && fwd.y.abs() < 1e-5, "forward {fwd:?}");

    let mut boat = boat_at(lake.center, 0.0);
    step(&mut boat, BoatControls { row: 0.0, turn: 1.0 }, 1.0, &lake, &cfg);
    let expected = cfg.turn_rate_deg_per_sec.to_radians();
    assert!((boat.yaw - expected).abs() < 1e-5, "yaw {}", boat.yaw);
}

#[test]
fn boats_shore_stop_never_enters_shallows() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let (shore, inward) = shore_away_from_docks(&lake);
    let start = shore + inward * 60.0;
    assert!(lake.depth_at(start) >= cfg.min_water_depth_m, "start must be open water");
    // Face toward the shore (forward = -inward).
    let mut boat = boat_at(start, yaw_facing(inward));
    let controls = BoatControls { row: 1.0, turn: 0.0 };
    let mut saw_shore_block = false;
    for _ in 0..3600 {
        let ev = step(&mut boat, controls, 1.0 / 60.0, &lake, &cfg);
        assert!(boat.pos.x.is_finite() && boat.pos.y.is_finite() && boat.speed.is_finite());
        assert!(
            lake.depth_at(boat.pos) >= cfg.min_water_depth_m - 1e-3,
            "boat entered water of depth {}",
            lake.depth_at(boat.pos)
        );
        if ev == StepEvent::BlockedShore {
            saw_shore_block = true;
            assert_eq!(boat.speed, 0.0);
        }
    }
    assert!(
        saw_shore_block,
        "rowing into the shore must hit the shore stop (end {:?}, offshore {}, depth {})",
        boat.pos,
        (boat.pos - shore).dot(inward),
        lake.depth_at(boat.pos)
    );
}

#[test]
fn boats_dock_stop_outside_footprint() {
    let mut lake = test_lake();
    let cfg = BoatConfig::default();
    // Synthetic dock along +X through the lake centre, deep water so only the dock matters.
    let c = lake.center;
    lake.docks = vec![Dock {
        start: c + Vec2::new(-60.0, 0.0),
        end: c + Vec2::new(-20.0, 0.0),
        yaw: -FRAC_PI_2,
        deck_y: lake.water_level + 0.4,
    }];
    let mut boat = boat_at(c + Vec2::new(-40.0, 8.0), 0.0);
    // Forward (0, -1): rows toward the dock centre line.
    assert!((boat.forward().y + 1.0).abs() < 1e-5);
    let controls = BoatControls { row: 1.0, turn: 0.0 };
    let mut saw_dock = false;
    for _ in 0..600 {
        let ev = step(&mut boat, controls, 1.0 / 60.0, &lake, &cfg);
        if ev == StepEvent::BlockedDock {
            saw_dock = true;
        }
    }
    assert!(saw_dock, "rowing into the dock must hit the dock stop");
    let across = (boat.pos.y - c.y).abs();
    let limit = lake.config.docks.width * 0.5 + 0.5 + cfg.hull_half_width_m;
    assert!(across >= limit - 0.05, "stopped inside the footprint at {across}");
    assert!(across <= limit + 0.3, "stopped too far out at {across}");
    assert!(!hull_hits_dock(&lake, boat.pos, &cfg));
    assert_eq!(boat.speed, 0.0);
}

#[test]
fn boats_float_height_is_water_level() {
    // The model origin is the waterline (R49-03), so the origin sits on the surface.
    let lake = test_lake();
    assert!((float_y(&lake) - lake.water_level).abs() < 1e-6);
}

#[test]
fn boats_get_in_range_and_water_rule() {
    let cfg = BoatConfig::default();
    // Boat facing forward (0,-1); hull extends 2 m along Z and 0.7 m along X.
    let boat = boat_at(Vec2::ZERO, 0.0);
    let just_in = Vec2::new(0.0, cfg.hull_half_length_m + cfg.get_in_range_m - 0.01);
    let just_out = Vec2::new(0.0, cfg.hull_half_length_m + cfg.get_in_range_m + 0.05);
    assert!(can_get_in(&boat, just_in, LakeZone::Shallow, false, &cfg));
    assert!(can_get_in(&boat, just_in, LakeZone::Beach, false, &cfg));
    assert!(can_get_in(&boat, just_in, LakeZone::Land, false, &cfg));
    assert!(!can_get_in(&boat, just_out, LakeZone::Land, false, &cfg));
    assert!(!can_get_in(&boat, just_in, LakeZone::Deep, false, &cfg));
    assert!(can_get_in(&boat, just_in, LakeZone::Deep, true, &cfg));
}

#[test]
fn boats_get_out_dock_beside_dock() {
    let mut lake = test_lake();
    let cfg = BoatConfig::default();
    let c = lake.center;
    lake.docks = vec![Dock {
        start: c + Vec2::new(-60.0, 0.0),
        end: c + Vec2::new(-20.0, 0.0),
        yaw: -FRAC_PI_2,
        deck_y: lake.water_level + 0.4,
    }];
    // Boat beside the dock, 4.5 m off its centre line, facing the dock.
    let boat = boat_at(c + Vec2::new(-40.0, 4.5), 0.0);
    match get_out_spot(&boat, &lake, &cfg) {
        GetOutSpot::Dock(p) => assert!(is_on_dock(&lake, p)),
        other => panic!("expected Dock, got {other:?}"),
    }
}

#[test]
fn boats_get_out_dry_on_land() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    let boat = boat_at(shore - inward * 20.0, 0.0);
    match get_out_spot(&boat, &lake, &cfg) {
        GetOutSpot::Dry(p) => assert!(matches!(lake.zone_at(p), LakeZone::Land | LakeZone::Beach)),
        other => panic!("expected Dry, got {other:?}"),
    }
}

#[test]
fn boats_get_out_water_in_open_lake() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    let boat = boat_at(shore + inward * 40.0, 0.0);
    match get_out_spot(&boat, &lake, &cfg) {
        GetOutSpot::Water(p) => assert!(lake.depth_at(p) > 0.0),
        other => panic!("expected Water, got {other:?}"),
    }
}

#[test]
fn boats_dock_spots_on_water_off_docks() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let spots = dock_spots(&lake, &cfg);
    assert_eq!(spots.len(), lake.docks.len());
    for (spot, dock) in spots.iter().zip(&lake.docks) {
        // Measured: dock ends sit in about 0.1 m of water, below minWaterDepthM.
        assert!(
            lake.depth_at(spot.pos) > 0.0,
            "dock spot {} is not on water, depth {}",
            spot.id,
            lake.depth_at(spot.pos)
        );
        assert!(!is_on_dock(&lake, spot.pos), "dock spot {} on a dock", spot.id);
        // Bow points back toward land: forward = -dock direction.
        let fwd = spot.forward();
        let dir = dock.forward();
        assert!(fwd.dot(dir) < -0.999, "bow not toward land: {fwd:?} vs {dir:?}");
        assert_eq!(spot.speed, 0.0);
    }
}

#[test]
fn boats_dock_spot_outside_block_zone_and_in_get_in_reach() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let spots = dock_spots(&lake, &cfg);
    // Side = dock half width + edge pad + hull half width + clearance (R49-10).
    let side = dock_spot_side_m(&lake, &cfg);
    assert!((side - (2.0 + 0.5 + cfg.hull_half_width_m + cfg.dock_spot_clearance_m)).abs() < 1e-5);
    for (spot, dock) in spots.iter().zip(&lake.docks) {
        assert!(!hull_hits_dock(&lake, spot.pos, &cfg), "dock spot {} inside the block zone", spot.id);
        // The player stands on the dock edge beside the boat's end: the boat is in get-in reach.
        let dir = dock.forward();
        let perp = Vec2::new(-dir.y, dir.x);
        let side_of = if (spot.pos - dock.end).dot(perp) > 0.0 { 1.0 } else { -1.0 };
        let edge_pt = dock.end - dir * 1.0 + perp * side_of * (lake.config.docks.width * 0.5);
        assert!(is_on_dock(&lake, edge_pt));
        assert!(
            can_get_in(spot, edge_pt, LakeZone::Deep, true, &cfg),
            "dock spot {} out of reach from the dock edge",
            spot.id
        );
    }
}

#[test]
fn boats_save_round_trip_keeps_xz_and_yaw() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let mut boats = dock_spots(&lake, &cfg);
    boats[0].pos += Vec2::new(1.5, -2.0);
    boats[0].yaw = 0.7;
    let value = to_json(&boats);
    let back = restore(Some(&value), &lake, &cfg);
    assert_eq!(back.len(), boats.len());
    for (a, b) in boats.iter().zip(&back) {
        assert_eq!(a.id, b.id);
        assert!(a.pos.distance(b.pos) < 1e-4);
        assert!((a.yaw - b.yaw).abs() < 1e-5);
        assert_eq!(b.speed, 0.0);
    }
}

#[test]
fn boats_save_missing_or_garbage_gives_dock_spots() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let expected = dock_spots(&lake, &cfg);
    assert_eq!(restore(None, &lake, &cfg), expected);
    let garbage = serde_json::json!("garbage");
    assert_eq!(restore(Some(&garbage), &lake, &cfg), expected);
    let wrong = serde_json::json!({ "boats": 5 });
    assert_eq!(restore(Some(&wrong), &lake, &cfg), expected);
}

#[test]
fn boats_depth_distances_are_measured() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    let d12 = lake.depth_at(shore + inward * 12.0);
    let d40 = lake.depth_at(shore + inward * 40.0);
    let d70 = lake.depth_at(shore + inward * 70.0);
    assert!(d12 < 0.15, "depth at 12 m offshore {d12}");
    assert!((0.3..=0.8).contains(&d40), "depth at 40 m offshore {d40}");
    assert!(d70 > 1.0, "depth at 70 m offshore {d70}");
    let stop = offshore_where_depth(&lake, shore, inward, cfg.min_water_depth_m);
    let wade = offshore_where_depth(&lake, shore, inward, cfg.zombie_wade.max_depth_m);
    // The boat beaches in shallower water than zombies wade, so near the
    // shore zombies can reach a boat (owner choice 2026-11-29).
    assert!(stop < wade, "boat stop {stop} must be nearer shore than wade edge {wade}");
}
