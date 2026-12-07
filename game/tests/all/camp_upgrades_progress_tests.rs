//! camp upgrades progress tests.

use crate::camp_upgrades_tests_common::*;

#[test]
fn camp_upgrades_cant_start_two_at_once() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    let cost: UpgradeCost = start(&mut state, &cfg, UpgradeLine::Walls);
    assert_eq!(cost.cash, 50);
    assert!(state.in_progress().is_some());

    let res = can_start(&state, &cfg, UpgradeLine::Guards, 500, |_id, _cnt| true);
    assert_eq!(res, Err(CantStart::Busy));
    let msg = format!("{}", CantStart::Busy);
    assert!(msg.contains("already in progress"));
}

#[test]
fn camp_upgrades_tick_finishes_after_build_hours() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    state.start(&cfg, UpgradeLine::Workshop);
    assert_eq!(state.workshop_level, 0);

    // Workshop level 1 requires 1.5 build hours
    let finished1 = state.tick(&cfg, 1.0);
    assert_eq!(finished1, None);
    assert_eq!(state.workshop_level, 0);

    let finished2 = state.tick(&cfg, 0.5);
    assert_eq!(finished2, Some((UpgradeLine::Workshop, 1)));
    assert_eq!(state.workshop_level, 1);
    assert!(state.in_progress.is_none());

    // Ticking when idle returns None
    assert_eq!(tick(&mut state, &cfg, 1.0), None);
}

#[test]
fn camp_upgrades_cancel_refunds_half() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    // Walls level 1 costs 50 cash and 20 wood
    let _ = start(&mut state, &cfg, UpgradeLine::Walls);
    let refund = cancel(&mut state, &cfg).expect("refund should be present");

    assert_eq!(refund.cash, 25);
    assert_eq!(refund.materials, vec![MaterialCost::new("wood", 10)]);
    assert!(state.in_progress.is_none());

    // Cancel again returns None
    assert_eq!(state.cancel(&cfg), None);
}

#[test]
fn camp_upgrades_save_round_trip() {
    let state = CampUpgradeState {
        walls_level: 2,
        guards_level: 1,
        workshop_level: 3,
        traders_level: 2,
        gunsmith_level: 2,
        in_progress: Some(UpgradeInProgress {
            line: UpgradeLine::Guards,
            target_level: 2,
            hours_left: 3.5,
        }),
        wall_hp: 1100.0,
    };

    let json = serde_json::to_string(&state).expect("serialize");
    let loaded: CampUpgradeState = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(state, loaded);
}
