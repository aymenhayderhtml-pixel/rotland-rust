//! owner choice tests.

use crate::economy_tests_common::*;

#[test]
fn owner_choice_water_bottle_buys_at_six_but_is_never_sold() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg_arc = Arc::new(items.clone());
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let water = items.get("water_bottle").expect("water_bottle");

    assert_eq!(buy_price(water, config.buy_rate), 6);
    assert_eq!(sell_price(water, config.sell_rate), 0);

    let mut wallet = Wallet::new(10);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, reg_arc);
    bag.add("water_bottle", 2);

    let sold = sell(&mut wallet, &mut bag, "water_bottle", 2, config.sell_rate, &items);
    assert_eq!(sold, 0);
    assert_eq!(wallet.dollars(), 10);
    assert_eq!(bag.count("water_bottle"), 2);
}

#[test]
fn owner_choice_other_items_sell_price_unchanged() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    let soda = items.get("soda").expect("soda");
    assert_eq!(soda.sell_value, None);
    assert_eq!(sell_price(soda, config.sell_rate), ((soda.value as f32 * config.sell_rate).floor() as i32).max(1));
    let dirty = items.get("dirty_water").expect("dirty_water");
    assert_eq!(sell_price(dirty, config.sell_rate), 1);
}

#[test]
fn camp_fix_trader_level_0_lists_the_farming_items_first() {
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let cfg = game::camp_upgrades::CampUpgradesConfig::load_default().expect("camp_upgrades.json");
    let shown: Vec<&str> = config
        .stock
        .iter()
        .take(cfg.trader_base_slots as usize)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(shown.len(), 12, "level 0 shows traderBaseSlots kinds");
    for want in ["hoe", "watering_can", "seeds_wheat"] {
        assert!(shown.contains(&want), "{want} must be in the first {} stock kinds", cfg.trader_base_slots);
    }
}
