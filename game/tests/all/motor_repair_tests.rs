//! motor repair tests.

use crate::motor_boat_tests_common::*;

#[test]
fn motor_repair_wreck_needs_all_start_items() {
    let cfg = MotorConfig::default();
    let mut state = MotorState::wreck();
    let need = repair_cost(&state, &cfg);
    assert_eq!(need.len(), cfg.repair_start.len());
    let none = |_: &str| 0;
    assert!(try_repair(&mut state, &none, &cfg).is_none());
    assert_eq!(state, MotorState::wreck());
    let missing_battery = |item: &str| if item == "battery" { 0 } else { 10 };
    assert!(try_repair(&mut state, &missing_battery, &cfg).is_none());
    assert_eq!(state, MotorState::wreck());
    let all = |_: &str| 10;
    let used = try_repair(&mut state, &all, &cfg).expect("repair");
    assert_eq!(used.len(), cfg.repair_start.len());
    assert!(state.repaired);
    assert_eq!(state.health, cfg.start_repair_health);
}

#[test]
fn motor_repair_item_adds_health_and_caps() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 30.0,
        fuel: 0.0,
        found: true,
    };
    let scrap_only = |item: &str| if item == "scrap_metal" { 1 } else { 0 };
    let used = try_repair(&mut state, &scrap_only, &cfg).expect("scrap");
    assert_eq!(used, vec![("scrap_metal".to_string(), 1)]);
    assert_eq!(state.health, 30.0 + 25.0);
    let parts_only = |item: &str| if item == "car_parts" { 1 } else { 0 };
    let used = try_repair(&mut state, &parts_only, &cfg).expect("parts");
    assert_eq!(used, vec![("car_parts".to_string(), 1)]);
    assert_eq!(state.health, cfg.max_health);
}

#[test]
fn motor_repair_scrap_is_used_before_car_parts() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 10.0,
        fuel: 0.0,
        found: true,
    };
    let both = |_: &str| 3;
    let used = try_repair(&mut state, &both, &cfg).expect("repair");
    assert_eq!(used, vec![("scrap_metal".to_string(), 1)]);
}

#[test]
fn motor_repair_full_health_uses_no_items() {
    let cfg = MotorConfig::default();
    let mut state = running();
    let all = |_: &str| 9;
    assert!(try_repair(&mut state, &all, &cfg).is_none());
    assert_eq!(state, running());
    assert!(repair_cost(&state, &cfg).is_empty());
}
