//! camp upgrades config tests.

use crate::camp_upgrades_tests_common::*;

#[test]
fn camp_upgrades_config_loads_and_validates() {
    let cfg = CampUpgradesConfig::load_default().expect("failed to load data/camp_upgrades.json");
    assert!(cfg.validate().is_ok());

    assert_eq!(cfg.max_level(UpgradeLine::Walls), 3);
    assert_eq!(cfg.max_level(UpgradeLine::Guards), 3);
    assert_eq!(cfg.max_level(UpgradeLine::Workshop), 3);
    assert_eq!(cfg.max_level(UpgradeLine::Traders), 4);
    assert_eq!(cfg.max_level(UpgradeLine::Gunsmith), 3);

    let wall_def: &WallLevelDef = &cfg.walls[0];
    assert_eq!(wall_def.level, 0);

    let guard_def: &GuardLevelDef = &cfg.guards[0];
    assert_eq!(guard_def.level, 0);

    let ws_def: &WorkshopLevelDef = &cfg.workshop[0];
    assert_eq!(ws_def.level, 0);

    let tr_def: &TraderLevelDef = &cfg.traders[0];
    assert_eq!(tr_def.level, 0);

    assert_eq!(cfg.gunsmith.len(), 4);
    assert_eq!(cfg.gunsmith[0].level, 0);
    assert_eq!(cfg.gunsmith[0].gunsmith_tier, 0);
    assert_eq!(cfg.gunsmith[3].gunsmith_tier, 3);

    // Test load_from_file and from_json explicitly
    let path = paths::repo_path("data/camp_upgrades.json");
    let cfg2 = CampUpgradesConfig::load_from_file(&path).expect("load_from_file should succeed");
    assert_eq!(cfg.walls.len(), cfg2.walls.len());

    let json_text = std::fs::read_to_string(&path).expect("read camp_upgrades.json");
    let cfg3 = CampUpgradesConfig::from_json(&json_text).expect("from_json should succeed");
    assert_eq!(cfg.guards.len(), cfg3.guards.len());

    for line in UpgradeLine::ALL {
        assert!(!line.as_str().is_empty());
        let _ = format!("{line}");
    }
}

#[test]
fn camp_upgrades_requirements_chain() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    // Traders level 3 requires workshop level 1
    // First, level up traders to level 2
    state.set_level(UpgradeLine::Traders, 2);
    assert_eq!(state.level(UpgradeLine::Traders), 2);
    assert_eq!(state.level(UpgradeLine::Workshop), 0);

    // Try to start traders level 3 without workshop level 1
    let result = can_start(&state, &cfg, UpgradeLine::Traders, 1000, |_id, _cnt| true);
    match result {
        Err(CantStart::MissingRequirement { line, required_level }) => {
            assert_eq!(line, UpgradeLine::Workshop);
            assert_eq!(required_level, 1);
            let msg = format!("{}", CantStart::MissingRequirement { line, required_level });
            assert!(msg.contains("workshop"));
        }
        other => panic!("expected MissingRequirement, got {other:?}"),
    }

    // Fulfill workshop requirement
    state.set_level(UpgradeLine::Workshop, 1);
    let result2 = state.can_start(&cfg, UpgradeLine::Traders, 1000, |_id, _cnt| true);
    assert!(result2.is_ok());

    // Check level_requirement helper
    let req = cfg.level_requirement(UpgradeLine::Traders, 3);
    assert!(req.is_some());
    let req_val: &UpgradeRequirement = req.unwrap();
    assert_eq!(req_val.line, UpgradeLine::Workshop);
    assert_eq!(req_val.level, 1);
}

#[test]
fn camp_upgrades_costs_reported() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let state = CampUpgradeState::default();

    // Not enough cash
    let res_no_cash = can_start(&state, &cfg, UpgradeLine::Walls, 10, |_id, _cnt| true);
    match res_no_cash {
        Err(CantStart::NotEnoughCash { required, actual }) => {
            assert_eq!(required, 50);
            assert_eq!(actual, 10);
            let msg = format!("{}", CantStart::NotEnoughCash { required, actual });
            assert!(msg.contains("$50"));
        }
        other => panic!("expected NotEnoughCash, got {other:?}"),
    }

    // Missing item
    let res_no_item = can_start(&state, &cfg, UpgradeLine::Walls, 100, |id, _cnt| id != "wood");
    match res_no_item {
        Err(CantStart::MissingItem { item_id, required }) => {
            assert_eq!(item_id, "wood");
            assert_eq!(required, 20);
            let msg = format!("{}", CantStart::MissingItem { item_id, required });
            assert!(msg.contains("wood"));
        }
        other => panic!("expected MissingItem, got {other:?}"),
    }

    // Success reports cost
    let cost = can_start(&state, &cfg, UpgradeLine::Walls, 100, |_id, _cnt| true)
        .expect("should can_start");
    assert_eq!(cost.cash, 50);
    assert_eq!(cost.build_hours, 2.0);
    assert_eq!(cost.materials, vec![MaterialCost::new("wood", 20)]);

    // Check level_cost and level_info helper
    let c = cfg.level_cost(UpgradeLine::Walls, 1).expect("level 1 cost");
    assert_eq!(c.cash, 50);
    let info: CommonLevelDef<'_> = cfg.level_info(UpgradeLine::Walls, 1).expect("info");
    assert_eq!(info.cost.cash, 50);
}

#[test]
fn camp_upgrades_empty_json_loads_as_level_0() {
    let loaded: CampUpgradeState = serde_json::from_str("{}").expect("deserialize empty json");
    assert_eq!(loaded, CampUpgradeState::default());
    assert_eq!(loaded.walls_level, 0);
    assert_eq!(loaded.guards_level, 0);
    assert_eq!(loaded.workshop_level, 0);
    assert_eq!(loaded.traders_level, 0);
    assert_eq!(loaded.gunsmith_level, 0);
    assert!(loaded.in_progress.is_none());
    assert_eq!(loaded.wall_hp, 0.0);
    assert_eq!(loaded.wall_hp(), 0.0);
}
