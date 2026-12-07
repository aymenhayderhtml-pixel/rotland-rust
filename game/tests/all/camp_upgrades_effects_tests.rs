//! camp upgrades effects tests.

use crate::camp_upgrades_tests_common::*;

#[test]
fn camp_upgrades_effects_grow_with_level() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    let eff0: CampEffects = cfg.effects(&state);
    assert_eq!(eff0.wall_hp_max, 0.0);
    assert_eq!(eff0.safe_zone_half_bonus, 0.0);
    assert_eq!(eff0.gate_count, 0);
    assert_eq!(eff0.guard_count, 2);
    assert_eq!(eff0.guard_damage, 60.0);
    assert_eq!(eff0.guard_range, 40.0);
    assert_eq!(eff0.guard_fire_interval, 1.2);
    assert_eq!(eff0.tower_count, 0);
    assert_eq!(eff0.recipe_tier, 0);
    assert_eq!(eff0.trader_slots_bonus, 0);
    assert!(!eff0.has_doctor);
    assert!(!eff0.has_mechanic);
    assert_eq!(eff0.trader_stock_tier, 0);
    assert_eq!(eff0.gunsmith_tier, 0);

    // Max all levels
    state.set_level(UpgradeLine::Walls, 3);
    state.set_level(UpgradeLine::Guards, 3);
    state.set_level(UpgradeLine::Workshop, 3);
    state.set_level(UpgradeLine::Traders, 4);
    state.set_level(UpgradeLine::Gunsmith, 3);

    let eff_max = state.effects(&cfg);
    assert_eq!(eff_max.wall_hp_max, 2500.0);
    assert_eq!(eff_max.safe_zone_half_bonus, 7.5);
    assert_eq!(eff_max.gate_count, 2);
    assert_eq!(eff_max.guard_count, 4);
    assert_eq!(eff_max.guard_damage, 100.0);
    assert_eq!(eff_max.guard_range, 75.0);
    assert_eq!(eff_max.guard_fire_interval, 0.8);
    assert_eq!(eff_max.tower_count, 2);
    assert_eq!(eff_max.recipe_tier, 3);
    assert_eq!(eff_max.trader_slots_bonus, 8);
    assert!(eff_max.has_doctor);
    assert!(eff_max.has_mechanic);
    assert_eq!(eff_max.trader_stock_tier, 1);
    assert_eq!(eff_max.gunsmith_tier, 3);

    // Verify CantStart::MaxLevel when at max level
    let err = can_start(&state, &cfg, UpgradeLine::Walls, 10000, |_id, _cnt| true);
    assert_eq!(err, Err(CantStart::MaxLevel));
    let msg = format!("{}", CantStart::MaxLevel);
    assert!(msg.contains("maximum"));
}

#[test]
fn camp_upgrades_wall_damage_repair_breached() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();

    // At level 0, walls_breached is false (no walls)
    assert!(!walls_breached(&state));
    assert!(!state.walls_breached());

    // Build level 1 walls (500 HP)
    start(&mut state, &cfg, UpgradeLine::Walls);
    tick(&mut state, &cfg, 2.0);
    assert_eq!(state.walls_level, 1);
    assert_eq!(state.wall_hp, 500.0);
    assert!(!walls_breached(&state));

    // Damage walls by 200
    damage_walls(&mut state, 200.0);
    assert_eq!(state.wall_hp, 300.0);
    assert!(!walls_breached(&state));

    // Damage remaining 300 -> breached!
    state.damage_walls(300.0);
    assert_eq!(state.wall_hp, 0.0);
    assert!(walls_breached(&state));

    // Repair with 4 wood (25 HP each = 100 HP)
    let restored = repair_walls(&mut state, &cfg, &[("wood", 4)]);
    assert_eq!(restored, 100.0);
    assert_eq!(state.wall_hp, 100.0);
    assert!(!walls_breached(&state));

    // Repair with 5 scrap (50 HP each = 250 HP)
    let restored2 = state.repair_walls(&cfg, &[("scrap_metal", 5)]);
    assert_eq!(restored2, 250.0);
    assert_eq!(state.wall_hp, 350.0);

    // Repair more than max HP -> clamps to max HP
    let restored3 = state.repair_walls(&cfg, &[("scrap_metal", 10)]);
    assert_eq!(restored3, 150.0); // only 150 missing (500 - 350)
    assert_eq!(state.wall_hp, 500.0);
}

#[test]
fn camp_upgrades_gunsmith_tiers_0_to_3() {
    let cfg = CampUpgradesConfig::load_default().expect("load config");
    let mut state = CampUpgradeState::default();
    assert_eq!(state.effects(&cfg).gunsmith_tier, 0);

    // Tier 0 -> 1
    let c1 = can_start(&state, &cfg, UpgradeLine::Gunsmith, 500, |_id, _cnt| true).expect("tier 1");
    assert_eq!(c1.cash, 100);
    start(&mut state, &cfg, UpgradeLine::Gunsmith);
    let done1 = tick(&mut state, &cfg, 2.0);
    assert_eq!(done1, Some((UpgradeLine::Gunsmith, 1)));
    assert_eq!(state.effects(&cfg).gunsmith_tier, 1);

    // Tier 2 requires workshop level 1
    let blocked = can_start(&state, &cfg, UpgradeLine::Gunsmith, 500, |_id, _cnt| true);
    assert_eq!(
        blocked,
        Err(CantStart::MissingRequirement {
            line: UpgradeLine::Workshop,
            required_level: 1,
        })
    );
    state.set_level(UpgradeLine::Workshop, 1);
    assert!(can_start(&state, &cfg, UpgradeLine::Gunsmith, 500, |_id, _cnt| true).is_ok());
    start(&mut state, &cfg, UpgradeLine::Gunsmith);
    tick(&mut state, &cfg, 4.0);
    assert_eq!(state.effects(&cfg).gunsmith_tier, 2);

    // Tier 3
    start(&mut state, &cfg, UpgradeLine::Gunsmith);
    tick(&mut state, &cfg, 6.0);
    assert_eq!(state.effects(&cfg).gunsmith_tier, 3);
    assert_eq!(
        can_start(&state, &cfg, UpgradeLine::Gunsmith, 1000, |_id, _cnt| true),
        Err(CantStart::MaxLevel)
    );
}
