use std::f32::consts::{FRAC_PI_2, PI};

use game::building::*;
use game::dir::yaw_forward;
use glam::{IVec2, Vec3};

use crate::building_tests::{test_ground_flat, test_unblocked};

#[test]
fn building_save_round_trip() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p1 = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(0, 0),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    state.place(p1);

    let p2 = BuildPlan::check(
        &state,
        &cfg,
        "wall_door",
        IVec2::new(0, 0),
        0,
        1,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let door_id = state.place(p2);
    state.toggle_door(door_id);

    let p3 = BuildPlan::check(
        &state,
        &cfg,
        "bed",
        IVec2::new(0, 0),
        0,
        2,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    state.place(p3);

    // Save round-trip
    let json = serde_json::to_string_pretty(&state).expect("serialize BaseState");
    let loaded: BaseState = serde_json::from_str(&json).expect("deserialize BaseState");
    assert_eq!(state, loaded);

    // Test that empty JSON `{}` deserializes to default BaseState
    let empty_loaded: BaseState = serde_json::from_str("{}").expect("empty json deserialize");
    assert_eq!(empty_loaded, BaseState::default());
}

#[test]
fn building_transforms_for_each_rotation() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    // Test rot_to_yaw and Godot rule 7 parity
    assert_eq!(rot_to_yaw(0), 0.0);
    assert!((rot_to_yaw(1) - (-FRAC_PI_2)).abs() < 1e-6);
    assert!((rot_to_yaw(2) - PI).abs() < 1e-6);
    assert!((rot_to_yaw(3) - FRAC_PI_2).abs() < 1e-6);

    // Check forward unit vectors for each rotation
    let f0 = yaw_forward(rot_to_yaw(0));
    assert!((f0 - Vec3::new(0.0, 0.0, -1.0)).length() < 1e-5); // -Z (North)

    let f1 = yaw_forward(rot_to_yaw(1));
    assert!((f1 - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-5); // +X (East, -PI/2)

    let f2 = yaw_forward(rot_to_yaw(2));
    assert!((f2 - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-5); // +Z (South, PI)

    let f3 = yaw_forward(rot_to_yaw(3));
    assert!((f3 - Vec3::new(-1.0, 0.0, 0.0)).length() < 1e-5); // -X (West, PI/2)

    // Check wall transforms for cell (0, 0)
    for rot in 0..4 {
        let p = BuildPlan::check(
            &state,
            &cfg,
            "wall",
            IVec2::ZERO,
            0,
            rot,
            test_ground_flat,
            test_unblocked,
        )
        .unwrap();

        let expected_yaw = rot_to_yaw(rot);
        assert!((p.yaw - expected_yaw).abs() < 1e-6);

        let half = cfg.grid_size * 0.5;
        let expected_pos = Vec3::new(
            -expected_yaw.sin() * half,
            0.0,
            -expected_yaw.cos() * half,
        );
        assert!((p.position - expected_pos).length() < 1e-5);
    }
}

#[test]
fn building_damage_and_destroy() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p = BuildPlan::check(
        &state,
        &cfg,
        "wall",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id = state.place(p);

    // Initial HP is 150
    assert_eq!(state.get(id).unwrap().hp, 150.0);

    // Damage by 50 -> not destroyed
    let destroyed = state.damage(id, 50.0);
    assert!(!destroyed);
    assert_eq!(state.get(id).unwrap().hp, 100.0);

    // Damage by 100 -> destroyed
    let destroyed = state.damage(id, 100.0);
    assert!(destroyed);
    assert!(state.get(id).is_none());
}

#[test]
fn building_repair() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p = BuildPlan::check(
        &state,
        &cfg,
        "workbench",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id = state.place(p);

    state.damage(id, 50.0);
    assert_eq!(state.get(id).unwrap().hp, 70.0);

    // Repair by amount
    state.repair_amount(&cfg, id, 20.0);
    assert_eq!(state.get(id).unwrap().hp, 90.0);

    // Repair to full
    state.repair(&cfg, id);
    assert_eq!(state.get(id).unwrap().hp, 120.0);
}

#[test]
fn building_parts_in_radius() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p1 = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(0, 0),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id1 = state.place(p1);

    let p2 = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(2, 0), // pos = (4.0, 0.0, 0.0)
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id2 = state.place(p2);

    let p3 = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(10, 0), // pos = (20.0, 0.0, 0.0)
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id3 = state.place(p3);

    let found = state.parts_in_radius(Vec3::ZERO, 5.0);
    assert_eq!(found.len(), 2);
    let ids = state.parts_in_radius_ids(Vec3::ZERO, 5.0);
    assert_eq!(ids, vec![id1, id2]);
    assert!(!ids.contains(&id3));
}

#[test]
fn building_place_part_direct_and_helpers() {
    let mut state = BaseState::default();
    let part = PlacedPart {
        boards: 0,
        tier: "scrap_wood".to_string(),
        id: 0,
        part: "wall".to_string(),
        cell: IVec2::new(1, 2),
        floor: 0,
        rot: 1,
        hp: 150.0,
        door_open: false,
        position: Vec3::ZERO,
        yaw: 0.0,
    };
    let id = state.place_part(part);
    assert_eq!(id, 1);
    assert!(is_edge_part("wall"));
    assert!(is_edge_part("wall_door"));
    assert!(!is_edge_part("floor"));

    let transform = state.world_transform_id(id).unwrap();
    assert!((transform.1 - (-FRAC_PI_2)).abs() < 1e-6);

    let part_mut = state.get_mut(id).unwrap();
    part_mut.hp = 120.0;
    assert_eq!(state.get(id).unwrap().hp, 120.0);

    let removed = state.remove_simple(id);
    assert!(removed);
    assert!(state.is_empty());
}

#[test]
fn building_from_json_and_error_display() {
    let json = r#"{
        "gridSize": 2.0,
        "floorHeight": 3.0,
        "maxFloors": 2,
        "maxSlope": 0.8,
        "onlyNearCamp": false,
        "campRadius": 60.0,
        "campPos": [0.0, 0.0],
        "refundShare": 0.5,
        "parts": {}
    }"#;
    let cfg = BuildConfig::from_json(json).unwrap();
    assert_eq!(cfg.grid_size, 2.0);

    // Display implementation checks for Invalid
    let err = Invalid::NeedsFloorBelow;
    let err_str = format!("{err}");
    assert_eq!(err_str, "Needs a floor below");

}

#[test]
fn building_raycast_part_finds_aimed_part() {
    let mut state = BaseState::default();
    let part1 = PlacedPart {
        boards: 0,
        tier: "scrap_wood".to_string(),
        id: 1,
        part: "wall".into(),
        cell: IVec2::new(0, 0),
        floor: 0,
        rot: 0,
        hp: 100.0,
        door_open: false,
        position: Vec3::new(0.0, 1.0, 5.0),
        yaw: 0.0,
    };
    let part2 = PlacedPart {
        boards: 0,
        tier: "scrap_wood".to_string(),
        id: 2,
        part: "floor".into(),
        cell: IVec2::new(0, 5),
        floor: 0,
        rot: 0,
        hp: 100.0,
        door_open: false,
        position: Vec3::new(0.0, 0.0, 10.0),
        yaw: 0.0,
    };
    state.place_part(part1);
    state.place_part(part2);

    // Ray looking directly at part 1
    let hit = state.raycast_part(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 20.0);
    assert_eq!(hit, Some(1));

    // Ray looking in opposite direction
    let hit_none = state.raycast_part(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.0), 20.0);
    assert_eq!(hit_none, None);

    // Ray looking too far away
    let hit_far = state.raycast_part(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 2.0);
    assert_eq!(hit_far, None);
}
