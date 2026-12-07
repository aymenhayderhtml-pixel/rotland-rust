//! motor paddle tests.

use crate::motor_boat_tests_common::*;

#[test]
fn motor_paddle_with_broken_engine_is_slow_and_uses_no_fuel() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 0.0,
        fuel: 5.0,
        found: true,
    };
    let mut engine_seen = false;
    for _ in 0..100 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        engine_seen |= s.engine_on;
    }
    assert!(!engine_seen);
    assert!((boat.speed - cfg.paddle_speed_mps).abs() < 1e-2, "speed {}", boat.speed);
    assert_eq!(state.fuel, 5.0);
}

#[test]
fn motor_paddle_with_no_fuel_goes_back_off_a_shore() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    // Start in deep water: the paddle drives in until the shallows stop it.
    let start = shore + inward * 25.0;
    let mut boat = boat_at(start, yaw_facing(-inward), 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.0,
        found: true,
    };
    let stuck = run(&mut boat, &mut state, throttle(1.0), 60.0, &lake, &cfg);
    assert_eq!(stuck, Some(StepEvent::BlockedShore));
    let before = (boat.pos - shore).dot(inward);
    run(&mut boat, &mut state, throttle(-1.0), 5.0, &lake, &cfg);
    let after = (boat.pos - shore).dot(inward);
    assert!(after > before + 1.0, "backing off failed: {before} -> {after}");
}

#[test]
fn motor_wreck_never_moves_and_uses_no_fuel() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: false,
        health: 0.0,
        fuel: 5.0,
        found: false,
    };
    let s = motor_step(&mut boat, &mut state, throttle(1.0), 1.0, &lake, &cfg);
    assert_eq!(s.moved_m, 0.0);
    assert_eq!(boat.pos, lake.center);
    assert_eq!(state.fuel, 5.0);
    assert!(state.is_wrecked());
}

#[test]
fn motor_shore_stops_the_boat_with_a_bump() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    let mut boat = boat_at(shore + inward * 60.0, yaw_facing(-inward), 0.0);
    let mut state = running();
    let mut first_bump = None;
    let mut blocked_seen = false;
    for _ in 0..600 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        assert!(boat.pos.is_finite() && boat.speed.is_finite());
        if s.blocked == Some(StepEvent::BlockedShore) {
            blocked_seen = true;
            if first_bump.is_none() {
                first_bump = Some(s.bump_speed);
            }
        }
        assert!(lake.depth_at(boat.pos) >= cfg.hull.min_water_depth_m - 1e-3);
    }
    assert!(blocked_seen);
    assert!(first_bump.unwrap_or(0.0) >= cfg.bump_speed_mps);
}
