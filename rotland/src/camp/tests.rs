use super::*;

fn flat(spot: Vec3) -> Option<(Vec3, Vec3)> {
    Some((Vec3::new(spot.x, 0.0, spot.z), Vec3::Y))
}

#[test]
fn hoe_tills_then_e_plants_waters_and_spacing_holds() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items.clone()).unwrap();
    let mut bag = Inventory::with_registry(items);
    let me = Vec3::ZERO;
    let ahead = Vec3::NEG_Z;
    // No hoe: farming offers nothing on bare ground
    assert!(camp.farm_interact(me, ahead, &mut bag, true, flat).is_none());
    bag.add("hoe", 1);
    let (prompt, toast) = camp.farm_interact(me, ahead, &mut bag, false, flat).unwrap();
    assert_eq!(prompt, "[E] Till soil");
    assert!(toast.is_none());
    let (_, toast) = camp.farm_interact(me, ahead, &mut bag, true, flat).unwrap();
    assert_eq!(toast.as_deref(), Some("Soil tilled"));
    assert_eq!(camp.farm.plots().len(), 1);
    // The new bed is now in front: with seeds, E plants
    bag.add("seeds_wheat", 2);
    let (prompt, toast) = camp.farm_interact(me, ahead, &mut bag, true, flat).unwrap();
    assert_eq!(prompt, "[E] Plant Wheat seeds");
    assert_eq!(toast.as_deref(), Some("Planted Wheat seeds"));
    assert_eq!(camp.farm.plots()[0].crop.as_deref(), Some("wheat"));
    // Walking up to the bed from beyond reach, the spot ahead is too close for a second one
    let (prompt, toast) = camp.farm_interact(Vec3::new(0.0, 0.0, -4.5), Vec3::Z, &mut bag, true, flat).unwrap();
    assert!(prompt.is_empty());
    assert_eq!(toast.as_deref(), Some("Too close to another bed"));
    // Steep ground is refused
    let steep = |s: Vec3| Some((s, Vec3::new(0.7, 0.7, 0.0).normalize()));
    let (_, toast) = camp.farm_interact(Vec3::new(20.0, 0.0, 0.0), ahead, &mut bag, true, steep).unwrap();
    assert_eq!(toast.as_deref(), Some("The ground there is too steep"));
    // The farm survives a save
    let mut sys = save::Systems::default();
    camp.save_into(&mut sys);
    let mut again = Camp::new(7, Arc::new(ItemRegistry::from_repo().unwrap())).unwrap();
    again.load_from(&sys);
    assert_eq!(again.farm.plots().len(), 1);
    assert_eq!(again.farm.plots()[0].crop.as_deref(), Some("wheat"));
}

#[test]
fn upgrades_start_tick_save_roundtrip() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(42, items.clone()).unwrap();
    let mut bag = Inventory::with_registry(items.clone());

    // Fund wallet and bag with required items for walls level 1
    camp.wallet.add(200);
    bag.add("wood", 20);

    let view = camp.upgrades_view(&bag, &items).expect("upgrades view");
    assert_eq!(view.player_cash, 220);
    assert_eq!(view.wall_hp, 0.0);

    // Start walls upgrade
    let res = camp.apply(CampAction::StartUpgrade(UpgradeLine::Walls), &mut bag, &items, false);
    assert_eq!(res.as_deref(), Some("Started upgrade: walls"));
    assert!(camp.upgrades.in_progress.is_some());

    // Save roundtrip
    let mut sys = save::Systems::default();
    camp.save_into(&mut sys);

    let mut loaded_camp = Camp::new(42, items.clone()).unwrap();
    loaded_camp.load_from(&sys);
    assert!(loaded_camp.upgrades.in_progress.is_some());

    // Tick to completion
    let finished = loaded_camp.tick_upgrades(10.0);
    assert_eq!(finished, Some((UpgradeLine::Walls, 1)));
    assert_eq!(loaded_camp.upgrades.walls_level, 1);
    assert!(loaded_camp.upgrades.wall_hp > 0.0);
}

#[test]
fn camp_levels_matches_upgrades() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(42, items).unwrap();
    assert_eq!(camp.levels(), world::CampLevels::default());
    camp.upgrades.walls_level = 2;
    camp.upgrades.guards_level = 1;
    camp.upgrades.workshop_level = 3;
    camp.upgrades.traders_level = 2;
    assert_eq!(
        camp.levels(),
        world::CampLevels {
            walls: 2,
            guards: 1,
            workshop: 3,
            traders: 2,
            gunsmith: 0,
        }
    );
}

#[test]
fn camp_night_flag_override_fills_wall_hp() {
    let cfg = CampUpgradesConfig::load_default().unwrap();

    let mut state = CampUpgradeState {
        walls_level: 2,
        wall_hp: 0.0,
        ..Default::default()
    };
    fill_override_walls(&mut state, &cfg);
    assert_eq!(state.wall_hp, 1200.0);

    let mut no_walls = CampUpgradeState {
        walls_level: 0,
        wall_hp: 0.0,
        ..Default::default()
    };
    fill_override_walls(&mut no_walls, &cfg);
    assert_eq!(no_walls.wall_hp, 0.0);

    let mut damaged = CampUpgradeState {
        walls_level: 2,
        wall_hp: 300.0,
        ..Default::default()
    };
    fill_override_walls(&mut damaged, &cfg);
    assert_eq!(damaged.wall_hp, 300.0);
}

#[test]
fn night_wiring_save_round_trip_and_warnings() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items.clone()).unwrap();
    camp.nights
        .force_tonight(game::camp_nights::NightKind::Siege, 7, 12.0);
    let expected = camp.nights.to_save();

    let mut sys = save::Systems::default();
    camp.save_into(&mut sys);

    let mut loaded = Camp::new(7, items.clone()).unwrap();
    let warnings = loaded.load_from(&sys);
    assert!(warnings.is_empty());
    assert_eq!(loaded.nights.to_save(), expected);

    // Old save without "camp_nights" key loads cleanly with no warning.
    let mut old_camp = Camp::new(7, items.clone()).unwrap();
    assert!(old_camp.load_from(&save::Systems::default()).is_empty());

    // Damaged "camp_nights" JSON produces the warning.
    sys.extra
        .insert("camp_nights".into(), serde_json::json!("corrupt"));
    let mut bad_camp = Camp::new(7, items).unwrap();
    let bad_warnings = bad_camp.load_from(&sys);
    assert!(bad_warnings
        .iter()
        .any(|w| w == "Camp night data was damaged and was reset"));
}

#[test]
fn night_wiring_repair_walls_from_bag_cases() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items.clone()).unwrap();
    let mut bag = Inventory::with_registry(items);

    // Walls level 0 -> None.
    bag.add("wood", 10);
    assert!(camp.repair_walls_from_bag(&mut bag).is_none());

    // Level 1, full walls -> None.
    camp.upgrades.walls_level = 1;
    camp.upgrades.wall_hp = camp.effects().wall_hp_max;
    assert!(camp.repair_walls_from_bag(&mut bag).is_none());

    // Level 1, hp 100, bag wood 10 -> +125 HP, 5 wood left, hp 225.
    camp.upgrades.wall_hp = 100.0;
    let res = camp.repair_walls_from_bag(&mut bag).unwrap();
    assert_eq!(res.0, 125.0);
    assert_eq!(res.1, vec![("wood".to_string(), 5)]);
    assert_eq!(bag.count("wood"), 5);
    assert_eq!(camp.upgrades.wall_hp, 225.0);

    // Empty bag -> None.
    bag.remove("wood", 5);
    assert!(camp.repair_walls_from_bag(&mut bag).is_none());

    // Scrap used when no wood.
    bag.add("scrap_metal", 3);
    camp.upgrades.wall_hp = 400.0;
    let scrap_res = camp.repair_walls_from_bag(&mut bag).unwrap();
    assert_eq!(scrap_res.0, 100.0);
    assert_eq!(scrap_res.1, vec![("scrap_metal".to_string(), 2)]);
    assert_eq!(bag.count("scrap_metal"), 1);
    assert_eq!(camp.upgrades.wall_hp, 500.0);
}

#[test]
fn night_wiring_night_look_cases() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items).unwrap();
    camp.upgrades.walls_level = 1;

    camp.upgrades.wall_hp = 500.0;
    let whole = camp.night_look();
    assert_eq!(whole.wall, world::WallLook::Whole);
    assert!(!whole.red_smoke);

    camp.upgrades.wall_hp = 200.0;
    assert_eq!(camp.night_look().wall, world::WallLook::Damaged);

    camp.upgrades.wall_hp = 0.0;
    assert_eq!(camp.night_look().wall, world::WallLook::Breached);
}

#[test]
fn camp_sell_moves_stock_and_price_and_respects_closed() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items.clone()).unwrap();
    let mut bag = Inventory::with_registry(items.clone());
    bag.add("canned_beans", 5);
    let def = items.get("canned_beans").unwrap();

    let start_price = game::sell_price_now(&camp.trader, def, camp.economy.sell_rate);
    let msg = camp.apply(
        CampAction::Sell { item: "canned_beans".into(), count: 3 },
        &mut bag,
        &items,
        false,
    );
    assert_eq!(msg.as_deref(), Some("Sold 3 Canned Beans"));
    assert_eq!(bag.count("canned_beans"), 2);
    let lower_price = game::sell_price_now(&camp.trader, def, camp.economy.sell_rate);
    assert!(lower_price < start_price, "expected {lower_price} < {start_price}");

    // Closed (overrun) trader refuses selling
    camp.trader.set_closed(true);
    let refused = camp.apply(
        CampAction::Sell { item: "canned_beans".into(), count: 1 },
        &mut bag,
        &items,
        false,
    );
    assert_eq!(refused.as_deref(), Some("Can't sell that"));
    assert_eq!(bag.count("canned_beans"), 2);
}

#[test]
fn camp_award_combat_kill_xp_grants_body_and_headshot_xp() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items).unwrap();
    camp.award_combat_kill_xp(25.0, false);
    assert!((camp.skills.get_xp("combat") - 25.0).abs() < 1e-4);
    camp.award_combat_kill_xp(25.0, true);
    assert!((camp.skills.get_xp("combat") - 63.0).abs() < 1e-4);
}

#[test]
fn faction_standing_changes_prices_refuses_and_saves() {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    let mut camp = Camp::new(7, items.clone()).unwrap();
    let def = items.get("canned_beans").unwrap();

    camp.sync_trader_faction();
    let neutral = game::buy_price_now(&camp.trader, def, camp.economy.buy_rate);

    // Honored Free Traders (the camp trader's faction): 20% cheaper
    camp.factions
        .set_rep("free_traders", 60, &camp.factions_config);
    camp.sync_trader_faction();
    let honored = game::buy_price_now(&camp.trader, def, camp.economy.buy_rate);
    assert!(honored < neutral, "expected {honored} < {neutral}");

    // Hostile: the trader refuses to buy or sell
    camp.factions
        .set_rep("free_traders", -60, &camp.factions_config);
    camp.sync_trader_faction();
    assert!(camp.trader.faction_refuses());
    let mut bag = Inventory::with_registry(items.clone());
    bag.add("canned_beans", 1);
    let msg = camp.apply(
        CampAction::Buy { item: "canned_beans".into(), count: 1 },
        &mut bag,
        &items,
        false,
    );
    assert_eq!(msg.as_deref(), Some("They refuse to trade with you"));

    // The rep survives a save
    let mut sys = save::Systems::default();
    camp.save_into(&mut sys);
    let mut again = Camp::new(7, Arc::new(ItemRegistry::from_repo().unwrap())).unwrap();
    again.load_from(&sys);
    assert_eq!(again.factions.rep("free_traders"), -60);
}
