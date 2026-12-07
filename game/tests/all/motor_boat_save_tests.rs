//! motor save tests.

use crate::motor_boat_tests_common::*;

#[test]
fn motor_save_round_trip_keeps_state() {
    let cfg = MotorConfig::default();
    let lake = test_lake();
    let state = MotorState {
        repaired: true,
        health: 42.0,
        fuel: 7.5,
        found: true,
    };
    let boat = boat_at(Vec2::new(10.0, -3.0), 0.5, 0.0);
    let value = to_json_with_motor(std::slice::from_ref(&boat), &state);
    assert_eq!(restore_motor(Some(&value)), Some(state.clone()));
    let back = restore(Some(&value), &lake, &cfg.hull);
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].id, MOTOR_BOAT_ID);
    assert_eq!(back[0].pos, boat.pos);
    assert_eq!(BoatKind::of(&back[0].id), BoatKind::Motor);
    assert_eq!(motor_from_record(&motor_record(&state, &boat)), state);
}

#[test]
fn motor_save_rowing_record_keeps_four_fields() {
    let rowing = Boat {
        id: "river".to_string(),
        pos: Vec2::new(1.0, 2.0),
        yaw: 0.25,
        speed: 0.0,
    };
    let value = to_json(std::slice::from_ref(&rowing));
    let record = &value["boats"][0];
    let keys: Vec<&str> = record.as_object().expect("object").keys().map(|k| k.as_str()).collect();
    assert_eq!(keys.len(), 4, "keys {keys:?}");
    assert_eq!(restore_motor(Some(&value)), None);
    assert_eq!(BoatKind::of("river"), BoatKind::Rowing);
}

#[test]
fn motor_save_old_rowing_record_loads_as_rowing() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [{"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0}]});
    assert_eq!(restore_motor(Some(&value)), None);
    let boats = restore(Some(&value), &lake, &cfg);
    assert_eq!(boats.len(), 1);
    assert_eq!(BoatKind::of(&boats[0].id), BoatKind::Rowing);
}

#[test]
fn motor_save_garbage_motor_values_keep_rowing_boats() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [
        {"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0},
        {"id": "motor", "x": 3.0, "z": 4.0, "yaw": 0.0,
         "repaired": "yes", "fuel": "lots", "health": [1], "found": 3}
    ]});
    let boats = restore(Some(&value), &lake, &cfg);
    assert_eq!(boats.len(), 2);
    assert_eq!(restore_motor(Some(&value)), Some(MotorState::wreck()));
}

#[test]
fn motor_save_no_motor_record_gives_no_motor_state() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [{"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0}]});
    assert!(restore_motor(Some(&value)).is_none());
    assert_eq!(restore(Some(&value), &lake, &cfg).len(), 1);
}
