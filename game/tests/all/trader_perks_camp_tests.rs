//! trader perks camp tests.

use crate::camp_upgrades_tests_common::*;

#[test]
fn trader_perks_slots_grow_per_level_from_base() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();
    let expected = [12, 16, 20, 26, 34];
    for (lvl, want) in expected.iter().enumerate() {
        state.set_level(UpgradeLine::Traders, lvl as u8);
        assert_eq!(state.effects(&cfg).trader_slots, *want, "trader level {lvl}");
    }
}

#[test]
fn trader_perks_restock_multiplier_follows_stock_tier() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();
    for lvl in 0..=3 {
        state.set_level(UpgradeLine::Traders, lvl);
        assert_eq!(state.effects(&cfg).trader_restock_mult, 1.0, "level {lvl}");
    }
    state.set_level(UpgradeLine::Traders, 4);
    assert_eq!(state.effects(&cfg).trader_restock_mult, 2.0);
}

#[test]
fn trader_perks_doctor_and_mechanic_numbers_come_from_data() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();
    state.set_level(UpgradeLine::Traders, 1);
    assert!(!state.effects(&cfg).has_doctor);
    state.set_level(UpgradeLine::Traders, 2);
    let eff2 = state.effects(&cfg);
    assert!(eff2.has_doctor);
    assert!(!eff2.has_mechanic);
    state.set_level(UpgradeLine::Traders, 3);
    let eff3 = state.effects(&cfg);
    assert!(eff3.has_mechanic);
    assert_eq!(eff3.doctor_heal_cash, 30);
    assert_eq!(eff3.mechanic_repair_cash, 50);
    assert_eq!(eff3.mechanic_repair_amount, 300.0);
}

#[test]
fn trader_perks_old_json_without_new_keys_loads_defaults() {
    let path = paths::repo_path("data/camp_upgrades.json");
    let text = std::fs::read_to_string(&path).expect("read camp_upgrades.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("valid json");
    let obj = value.as_object_mut().expect("root object");
    for key in [
        "traderBaseSlots",
        "traderStockMultipliers",
        "doctorHealCash",
        "mechanicRepairCash",
        "mechanicRepairAmount",
    ] {
        obj.remove(key);
    }
    let cfg = CampUpgradesConfig::from_json(&value.to_string()).expect("old json still loads");
    assert_eq!(cfg.trader_base_slots, 12);
    assert_eq!(cfg.trader_stock_multipliers, vec![1.0, 2.0]);
    assert_eq!(cfg.doctor_heal_cash, 30);
    assert_eq!(cfg.mechanic_repair_cash, 50);
    assert_eq!(cfg.mechanic_repair_amount, 300.0);
    assert!(cfg.validate().is_ok());
}

#[test]
fn trader_perks_validate_rejects_bad_multipliers() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut too_few = cfg.clone();
    too_few.trader_stock_multipliers = vec![1.0];
    assert!(too_few.validate().is_err());
    let mut zero = cfg.clone();
    zero.trader_stock_multipliers = vec![1.0, 0.0];
    assert!(zero.validate().is_err());
}
