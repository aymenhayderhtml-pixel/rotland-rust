use game::building::*;
use glam::{IVec2, Vec2, Vec3};

pub(crate) fn test_ground_flat(_x: f32, _z: f32) -> f32 {
    0.0
}

pub(crate) fn test_unblocked(_min: Vec2, _max: Vec2) -> bool {
    false
}

#[test]
fn building_default_config_loads() {
    let cfg = BuildConfig::load_default().expect("failed to load data/build_parts.json");
    assert_eq!(cfg.grid_size, 2.0);
    assert_eq!(cfg.floor_height, 3.0);
    assert_eq!(cfg.max_floors, 2);
    assert!((cfg.max_slope - 0.8).abs() < 1e-4);
    assert!(!cfg.only_near_camp);
    assert!((cfg.camp_radius - 60.0).abs() < 1e-4);
    assert_eq!(cfg.camp_pos_vec2(), Vec2::ZERO);

    let expected_parts = [
        "floor",
        "wall",
        "wall_window",
        "wall_door",
        "half_wall",
        "roof",
        "stairs",
        "bed",
        "storage_box",
        "workbench",
        "light",
        "spikes",
        "barricade",
    ];

    for part_id in expected_parts {
        let def = cfg.get(part_id).unwrap_or_else(|| panic!("missing part {part_id}"));
        assert_eq!(def.id, part_id);
        assert!(!def.name.is_empty());
        assert!(def.hp > 0.0);
        assert!(def.height > 0.0);
        assert!(!def.footprint.is_empty());
    }

    assert_eq!(cfg.get("floor").unwrap().snap, SnapTarget::Cell);
    assert_eq!(cfg.get("wall").unwrap().snap, SnapTarget::Edge);
    assert!(cfg.get("floor").unwrap().is_floor);
    assert!(cfg.get("roof").unwrap().is_roof);
    assert!(cfg.get("wall_door").unwrap().is_door);
}

#[test]
fn building_placement_success_floor() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(0, 0),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );

    let placement = res.expect("floor should place on flat ground");
    assert_eq!(placement.part, "floor");
    assert_eq!(placement.cell, IVec2::new(0, 0));
    assert_eq!(placement.floor, 0);
    assert_eq!(placement.rot, 0);
    assert_eq!(placement.position, Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(placement.yaw, 0.0);
    assert_eq!(placement.world_transform(), (Vec3::new(0.0, 0.0, 0.0), 0.0));
    assert_eq!(placement.cost.get("wood"), Some(&4));
}

#[test]
fn building_placement_error_unknown_part() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    let res = BuildPlan::check(
        &state,
        &cfg,
        "non_existent_part",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::UnknownPart));
}

#[test]
fn building_placement_error_max_floors() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        2, // cfg.max_floors is 2 (floors 0 and 1 are valid)
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::MaxFloorsExceeded));
}

#[test]
fn building_placement_error_too_far_from_camp() {
    let mut cfg = BuildConfig::load_default().unwrap();
    cfg.only_near_camp = true;
    cfg.camp_radius = 60.0;
    cfg.camp_pos = [0.0, 0.0];
    let state = BaseState::default();

    // cell (10, 0) -> world position (20, 0) -> distance 20 <= 60 (valid)
    let ok = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(10, 0),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert!(ok.is_ok());

    // cell (35, 0) -> world position (70, 0) -> distance 70 > 60 (too far)
    let err = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(35, 0),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(err, Err(Invalid::TooFarFromCamp));
}

#[test]
fn building_placement_error_blocked() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    let blocked_fn = |_min: Vec2, _max: Vec2| true;
    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        blocked_fn,
    );
    assert_eq!(res, Err(Invalid::Blocked));
}

#[test]
fn building_placement_error_overlapping_cell() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(1, 1),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    state.place(p);

    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(1, 1),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::OverlappingPart));
}

#[test]
fn building_placement_error_overlapping_object() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p_floor = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    state.place(p_floor);

    let p_bench = BuildPlan::check(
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
    state.place(p_bench);

    // Trying to place another object (bed) in the same cell at floor 0 should fail
    let res = BuildPlan::check(
        &state,
        &cfg,
        "bed",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::OverlappingPart));
}

#[test]
fn building_placement_error_needs_floor_below_upper() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    // Trying to place a floor at level 1 with no floor at level 0
    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        1,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::NeedsFloorBelow));
}

#[test]
fn building_placement_error_needs_floor_below_roof() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    // Trying to place a roof on ground with no floor below it
    let res = BuildPlan::check(
        &state,
        &cfg,
        "roof",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::NeedsFloorBelow));

    // Also at floor 1 without floor below
    let res1 = BuildPlan::check(
        &state,
        &cfg,
        "roof",
        IVec2::ZERO,
        1,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(res1, Err(Invalid::NeedsFloorBelow));
}

#[test]
fn building_placement_error_slope_too_steep() {
    let cfg = BuildConfig::load_default().unwrap();
    let state = BaseState::default();

    // Ground with steep slope: height differences > max_slope (0.8)
    let steep_ground = |x: f32, _z: f32| x * 2.0;

    let res = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        0,
        0,
        steep_ground,
        test_unblocked,
    );
    assert_eq!(res, Err(Invalid::SlopeTooSteep));
}
