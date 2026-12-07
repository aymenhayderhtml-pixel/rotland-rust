use game::building::*;
use glam::IVec2;

use crate::building_tests::{test_ground_flat, test_unblocked};

#[test]
fn building_wall_on_edge_between_two_cells() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    // Helper checks
    assert_eq!(neighbor_cell(IVec2::new(5, 5), 0), IVec2::new(5, 4));
    assert_eq!(neighbor_cell(IVec2::new(5, 5), 1), IVec2::new(6, 5));
    assert_eq!(neighbor_cell(IVec2::new(5, 5), 2), IVec2::new(5, 6));
    assert_eq!(neighbor_cell(IVec2::new(5, 5), 3), IVec2::new(4, 5));

    let edge_a = canonical_edge(0, IVec2::new(5, 5), 0); // North edge
    let edge_b = canonical_edge(0, IVec2::new(5, 4), 2); // South edge from neighbor
    assert_eq!(edge_a, edge_b);

    // Place a wall on cell (5, 5) with rot 0 (North edge)
    let p1 = BuildPlan::check(
        &state,
        &cfg,
        "wall",
        IVec2::new(5, 5),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    state.place(p1);

    // Attempt to place a wall on the exact same edge from the adjacent cell (5, 4) with rot 2 (South edge)
    let p2 = BuildPlan::check(
        &state,
        &cfg,
        "wall",
        IVec2::new(5, 4),
        0,
        2,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(p2, Err(Invalid::OverlappingPart));

    // Also attempt to place another wall on (5, 5) with rot 0
    let p3 = BuildPlan::check(
        &state,
        &cfg,
        "wall_window",
        IVec2::new(5, 5),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    );
    assert_eq!(p3, Err(Invalid::OverlappingPart));

    // But placing on East edge (rot 1) of (5, 5) should succeed
    let p4 = BuildPlan::check(
        &state,
        &cfg,
        "wall",
        IVec2::new(5, 5),
        0,
        1,
        test_ground_flat,
        test_unblocked,
    );
    assert!(p4.is_ok());
}

#[test]
fn building_door_toggles() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    let p = BuildPlan::check(
        &state,
        &cfg,
        "wall_door",
        IVec2::ZERO,
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id = state.place(p);

    assert!(!state.is_door_open(id));
    assert!(state.blocks_zombies(&cfg, id));

    // Toggle open
    let now_open = state.toggle_door(id);
    assert!(now_open);
    assert!(state.is_door_open(id));
    assert!(!state.blocks_zombies(&cfg, id));

    // Toggle closed
    let now_open_again = state.toggle_door(id);
    assert!(!now_open_again);
    assert!(!state.is_door_open(id));
    assert!(state.blocks_zombies(&cfg, id));
}

#[test]
fn building_support_collapse() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    // 1. Place floor at (0, 0), floor 0
    let p0 = BuildPlan::check(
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
    let id_f0 = state.place(p0);

    // 2. Place floor at (0, 0), floor 1
    let p1 = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::ZERO,
        1,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id_f1 = state.place(p1);

    // 3. Place bed at (0, 0), floor 1
    let p_bed = BuildPlan::check(
        &state,
        &cfg,
        "bed",
        IVec2::ZERO,
        1,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id_bed = state.place(p_bed);

    // 4. Place roof at (0, 0), floor 1
    let p_roof = BuildPlan::check(
        &state,
        &cfg,
        "roof",
        IVec2::ZERO,
        1,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let id_roof = state.place(p_roof);

    assert_eq!(state.len(), 4);
    assert!(state.is_supported(state.get(id_f0).unwrap()));
    assert!(state.is_supported(state.get(id_f1).unwrap()));
    assert!(state.is_supported(state.get(id_bed).unwrap()));
    assert!(state.is_supported(state.get(id_roof).unwrap()));

    // Now remove floor 0. All upper floor structures must collapse!
    let refund = state.remove(&cfg, id_f0).expect("floor 0 should be removed");
    assert!(refund.contains_key("wood"));

    assert_eq!(state.len(), 0);
    assert!(state.is_empty());
}

#[test]
fn building_support_collapse_furniture_ground() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    // Place floor at (2, 2)
    let p_floor = BuildPlan::check(
        &state,
        &cfg,
        "floor",
        IVec2::new(2, 2),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let floor_id = state.place(p_floor);

    // Place workbench on floor at (2, 2)
    let p_bench = BuildPlan::check(
        &state,
        &cfg,
        "workbench",
        IVec2::new(2, 2),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let bench_id = state.place(p_bench);

    // Place spikes on ground at (4, 4) (no floor)
    let p_spikes = BuildPlan::check(
        &state,
        &cfg,
        "spikes",
        IVec2::new(4, 4),
        0,
        0,
        test_ground_flat,
        test_unblocked,
    )
    .unwrap();
    let spikes_id = state.place(p_spikes);

    assert_eq!(state.len(), 3);

    // Removing the floor at (2, 2) destroys the workbench that stood on it
    state.remove(&cfg, floor_id);

    assert!(state.get(floor_id).is_none());
    assert!(state.get(bench_id).is_none());
    // Spikes on ground remain intact!
    assert!(state.get(spikes_id).is_some());
    assert_eq!(state.len(), 1);
}

#[test]
fn building_refund() {
    let cfg = BuildConfig::load_default().unwrap();
    let mut state = BaseState::default();

    // floor costs {"wood": 4}, refund_share = 0.5
    let p = BuildPlan::check(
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
    let id = state.place(p);

    let refund = state.remove(&cfg, id).unwrap();
    assert_eq!(refund.get("wood"), Some(&2)); // 4 * 0.5 = 2
}
