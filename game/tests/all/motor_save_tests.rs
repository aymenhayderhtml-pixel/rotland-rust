//! Save shapes for the motor boat (R50-07): an old R49 save (rowing boats only) loads with no motor
//! state, and a repaired motor boat round-trips through the boats save value. Named `motor_save_*`.
//! The `BoatWorld` side (the wreck on the island beach) is tested in `rotland`.

use game::boats::{
    Boat, BoatConfig, BoatKind, MOTOR_BOAT_ID, MotorState, motor_record, restore, restore_motor,
    to_json_with_motor,
};
use glam::Vec2;
use serde_json::json;
use world::WorldGenerator;

fn seed_42() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("seed 42 world")
}

#[test]
fn motor_save_r49_shape_keeps_the_rowing_boats_and_has_no_motor_state() {
    let wgen = seed_42();
    let lake = wgen.lake().expect("seed 42 has a lake");
    // The R49 shape: only the three rowing boats, no `motor` record
    let old = json!({ "boats": [
        { "id": "dock_0", "x": 10.5, "z": -3.25, "yaw": 0.5 },
        { "id": "dock_1", "x": 20.0, "z": -4.0, "yaw": 1.0 },
        { "id": "dock_2", "x": 30.0, "z": -5.0, "yaw": 1.5 }
    ]});
    let boats = restore(Some(&old), lake, &BoatConfig::default());
    assert_eq!(boats.len(), 3, "the three saved rowing boats");
    assert_eq!(boats[0].pos, Vec2::new(10.5, -3.25), "dock 0 keeps its saved place");
    assert_eq!(boats[2].yaw, 1.5);
    assert!(boats.iter().all(|b| BoatKind::of(&b.id) == BoatKind::Rowing));
    assert!(boats.iter().all(|b| b.id != MOTOR_BOAT_ID), "no motor boat in an R49 save");
    assert_eq!(restore_motor(Some(&old)), None, "no motor record: the caller makes the wreck");
    assert!(MotorState::wreck().is_wrecked(), "the wreck is the state given to a missing record");
    assert!(lake.island.is_some(), "seed 42 has the island the wreck goes on");
}

#[test]
fn motor_save_missing_boats_value_gives_the_dock_spots_and_no_motor_state() {
    let wgen = seed_42();
    let lake = wgen.lake().expect("seed 42 has a lake");
    let boats = restore(None, lake, &BoatConfig::default());
    assert_eq!(boats.len(), lake.docks.len(), "one rowing boat per dock");
    assert!(boats.iter().all(|b| BoatKind::of(&b.id) == BoatKind::Rowing));
    assert_eq!(restore_motor(None), None);
}

#[test]
fn motor_save_repaired_motor_round_trips_fuel_health_found_and_position() {
    let wgen = seed_42();
    let lake = wgen.lake().expect("seed 42 has a lake");
    let cfg = BoatConfig::default();
    let rowing = Boat {
        id: "dock_0".to_string(),
        pos: Vec2::new(12.0, -7.5),
        yaw: 0.25,
        speed: 0.0,
    };
    let motor = Boat {
        id: MOTOR_BOAT_ID.to_string(),
        pos: Vec2::new(40.0, -1700.0),
        yaw: 0.75,
        speed: 0.0,
    };
    let state = MotorState {
        repaired: true,
        health: 60.0,
        fuel: 5.0,
        found: true,
    };
    let boats = vec![rowing.clone(), motor.clone()];
    let value = to_json_with_motor(&boats, &state);
    assert_eq!(
        serde_json::to_value(motor_record(&state, &motor)).unwrap()["fuel"],
        json!(5.0),
        "the motor record carries the fuel"
    );

    assert_eq!(restore_motor(Some(&value)), Some(state.clone()), "motor state comes back exactly");
    let back = restore(Some(&value), lake, &cfg);
    assert_eq!(back.len(), 2, "the rowing boat and the motor boat are both saved");
    assert_eq!(back[0].id, "dock_0");
    assert_eq!(back[0].pos, rowing.pos);
    assert!((back[0].yaw - rowing.yaw).abs() < 1e-6);
    assert_eq!(back[1].id, MOTOR_BOAT_ID);
    assert_eq!(back[1].pos, motor.pos, "the saved motor position comes back");
    assert!((back[1].yaw - motor.yaw).abs() < 1e-6);
    assert_eq!(back[1].speed, 0.0, "a saved boat is at rest");
}
