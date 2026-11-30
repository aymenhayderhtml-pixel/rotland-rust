//! River boat rules (R50-08): the rowing motion on a river stretch, the bank and end stops, the hull
//! fit, and the config. A synthetic water strip stands in for the river here; the real river is
//! tested in `rotland` (`boat_river_tests.rs`).

use game_player::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, RIVER_BOAT_ID, RiverBoatConfig, StepEvent,
    is_river, river_hull_fits, river_step,
};
use glam::Vec2;

/// Water on the strip |x| <= 5, any y in [-100, 100]: a 10 m wide river, 200 m long.
fn strip_water(p: Vec2) -> Option<f32> {
    (p.x.abs() <= 5.0).then_some(0.0)
}

fn strip_stretch(p: Vec2) -> bool {
    p.y.abs() <= 100.0
}

fn boat_at(x: f32, y: f32, yaw: f32) -> Boat {
    Boat { id: RIVER_BOAT_ID.into(), pos: Vec2::new(x, y), yaw, speed: 0.0 }
}

const DT: f32 = 1.0 / 30.0;

#[test]
fn river_boat_config_loads_from_repo_with_a_long_stretch() {
    let cfg = RiverBoatConfig::from_repo().expect("data/river_boat.json");
    assert_eq!(cfg.river_name, "mire_creek");
    assert!(cfg.length_m >= 150.0, "a river boat needs a stretch of at least 150 m");
    assert!(cfg.start_m >= 0.0);
    assert!(cfg.min_depth_m > 0.0);
    assert!(cfg.min_width_m >= 4.0);
    assert!(cfg.exit_dry_within_m <= 3.0 + 1e-4, "getting out lands within 3 m");
    assert_eq!(cfg.end_m(), cfg.start_m + cfg.length_m);
}

#[test]
fn river_boat_kind_is_rowing_and_only_the_river_id_is_the_river_boat() {
    assert_eq!(BoatKind::of(RIVER_BOAT_ID), BoatKind::Rowing);
    assert!(is_river(RIVER_BOAT_ID));
    assert!(!is_river("dock_0"));
    assert!(!is_river("motor"));
    assert_eq!(BoatKind::of("motor"), BoatKind::Motor);
}

#[test]
fn river_boat_rows_down_the_strip_and_stops_at_the_stretch_end() {
    let cfg = BoatConfig::default();
    // yaw PI faces +Y (forward = (-sin yaw, -cos yaw))
    let mut boat = boat_at(0.0, 0.0, std::f32::consts::PI);
    let controls = BoatControls { row: 1.0, turn: 0.0 };
    let mut last = StepEvent::Moved;
    for _ in 0..(30 * 60) {
        last = river_step(&mut boat, controls, DT, &strip_water, &strip_stretch, &cfg);
        assert!(boat.pos.y.is_finite());
        assert!(strip_stretch(boat.pos), "the boat left the stretch at {:?}", boat.pos);
        assert!(river_hull_fits(boat.pos, boat.yaw, &strip_water, &strip_stretch, &cfg));
        if last != StepEvent::Moved {
            break;
        }
    }
    assert_eq!(last, StepEvent::BlockedShore, "the stretch end stops the boat");
    assert_eq!(boat.speed, 0.0);
    assert!(boat.pos.y > 90.0, "it rowed up to the end, stopped at {}", boat.pos.y);
}

#[test]
fn river_boat_bank_stops_the_hull_and_rowing_back_moves_it_away() {
    let cfg = BoatConfig::default();
    // Facing +X (yaw -PI/2), from the middle of the strip: the bank at x = 5 stops the hull.
    let mut boat = boat_at(0.0, 0.0, -std::f32::consts::FRAC_PI_2);
    let mut stopped = false;
    for _ in 0..(30 * 10) {
        let ev = river_step(&mut boat, BoatControls { row: 1.0, turn: 0.0 }, DT, &strip_water, &strip_stretch, &cfg);
        if ev == StepEvent::BlockedShore {
            stopped = true;
            break;
        }
    }
    assert!(stopped, "the bank never stopped the boat");
    assert!(boat.pos.x <= 3.0 + 0.05 && boat.pos.x > 2.8, "hull stops against the bank at x {}", boat.pos.x);
    assert_eq!(boat.speed, 0.0);
    let x_stop = boat.pos.x;
    for _ in 0..(30 * 2) {
        river_step(&mut boat, BoatControls { row: -1.0, turn: 0.0 }, DT, &strip_water, &strip_stretch, &cfg);
    }
    assert!(boat.pos.x < x_stop - 1.0, "rowing back did not move the boat away from the bank");
}

#[test]
fn river_boat_turning_never_puts_the_hull_on_the_bank() {
    let cfg = BoatConfig::default();
    // Near the bank, turning round and round: every frame the whole hull still fits the water.
    let mut boat = boat_at(3.0, 0.0, std::f32::consts::PI);
    for _ in 0..(30 * 30) {
        river_step(&mut boat, BoatControls { row: 0.0, turn: 1.0 }, DT, &strip_water, &strip_stretch, &cfg);
        assert!(
            river_hull_fits(boat.pos, boat.yaw, &strip_water, &strip_stretch, &cfg),
            "turn put the hull on the bank at yaw {}",
            boat.yaw
        );
    }
}

#[test]
fn river_boat_reverse_speed_is_the_rowing_reverse_speed() {
    let cfg = BoatConfig::default();
    let mut boat = boat_at(0.0, 0.0, std::f32::consts::PI);
    for _ in 0..(30 * 10) {
        river_step(&mut boat, BoatControls { row: -1.0, turn: 0.0 }, DT, &strip_water, &strip_stretch, &cfg);
    }
    assert!((boat.speed + cfg.reverse_speed_mps).abs() < 1e-3, "speed {}", boat.speed);
    assert!(boat.pos.y < -5.0, "backing up moves the boat toward -Y");
}
