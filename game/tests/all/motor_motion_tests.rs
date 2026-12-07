//! motor motion tests.

use crate::motor_boat_tests_common::*;

#[test]
fn motor_config_matches_file_and_is_fast() {
    let cfg = MotorConfig::from_repo().expect("motor_boat.json");
    assert_eq!(cfg, MotorConfig::default());
    let rowing = BoatConfig::from_repo().expect("boats.json");
    assert!(cfg.top_speed_mps >= 2.5 * rowing.cruise_speed_mps);
    assert_eq!(cfg.hull, rowing);
}

#[test]
fn motor_full_throttle_reaches_top_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = running();
    run(&mut boat, &mut state, throttle(1.0), 5.0, &lake, &cfg);
    assert!((boat.speed - cfg.top_speed_mps).abs() < 1e-2, "speed {}", boat.speed);
}

#[test]
fn motor_reverse_caps_at_reverse_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = running();
    run(&mut boat, &mut state, throttle(-1.0), 5.0, &lake, &cfg);
    assert!((boat.speed + cfg.reverse_speed_mps).abs() < 1e-3, "speed {}", boat.speed);
}

#[test]
fn motor_coast_with_no_fuel_stops_and_never_goes_negative() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, cfg.top_speed_mps);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.0,
        found: true,
    };
    for _ in 0..600 {
        motor_step(&mut boat, &mut state, throttle(0.0), 0.1, &lake, &cfg);
        assert!(boat.speed >= 0.0, "speed went negative: {}", boat.speed);
        assert!(boat.pos.is_finite());
    }
    assert_eq!(boat.speed, 0.0);
}

#[test]
fn motor_turn_is_slower_at_top_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let turn = BoatControls { row: 0.0, turn: 1.0 };
    let mut still = boat_at(lake.center, 0.0, 0.0);
    let mut fast = boat_at(lake.center, 0.0, cfg.top_speed_mps);
    let mut s1 = running();
    let mut s2 = running();
    motor_step(&mut still, &mut s1, turn, 0.1, &lake, &cfg);
    motor_step(&mut fast, &mut s2, BoatControls { row: 1.0, turn: 1.0 }, 0.1, &lake, &cfg);
    let still_turn = still.yaw.to_degrees();
    let fast_turn = fast.yaw.to_degrees();
    assert!((still_turn - cfg.turn_rate_slow_deg_per_sec * 0.1).abs() < 1e-3);
    assert!(fast_turn.abs() < still_turn.abs());
    assert!((fast_turn - cfg.turn_rate_fast_deg_per_sec * 0.1).abs() < 1e-2);
}

#[test]
fn motor_fuel_add_clamps_at_tank_size() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 15.0,
        found: true,
    };
    let added = state.add_fuel(10.0, &cfg);
    assert!((added - 5.0).abs() < 1e-6);
    assert!((state.fuel - cfg.tank_litres).abs() < 1e-6);
    assert_eq!(state.add_fuel(3.0, &cfg), 0.0);
}

#[test]
fn motor_full_throttle_burns_fuel_and_engine_stops_at_zero() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.5,
        found: true,
    };
    let mut out_count = 0;
    let mut engine_stopped = false;
    for _ in 0..300 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        if s.out_of_fuel {
            out_count += 1;
        }
        if !s.engine_on {
            engine_stopped = true;
        }
    }
    assert!(engine_stopped, "engine should stop with no fuel");
    assert_eq!(out_count, 1, "out_of_fuel is reported once");
    assert_eq!(state.fuel, 0.0);
    assert!(!state.engine_running());
}
