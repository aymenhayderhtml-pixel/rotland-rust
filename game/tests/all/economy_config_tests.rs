//! economy config tests.

use crate::economy_tests_common::*;

#[test]
fn economy_config_loads_from_repo_and_validates() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    assert_eq!(config.start_dollars, 20);
    assert!((config.sell_rate - 0.5).abs() < 1e-6);
    assert!((config.buy_rate - 1.0).abs() < 1e-6);
    assert_eq!(config.restock_hour, 6);
    assert_eq!(config.bank_slots, 40);
    assert!((config.interact_range - 4.0).abs() < 1e-6);

    config.validate(Some(&items)).expect("validate with real items");

    let mut stock_count = 0;
    for entry in &config.stock {
        assert!(items.contains(&entry.id), "item '{}' must exist in items.json", entry.id);
        assert!(entry.qty > 0, "quantity for '{}' must be positive", entry.id);
        stock_count += 1;
    }

    assert_eq!(stock_count, 39);
    assert!(stock_count > 0);
}

#[test]
fn price_math_on_real_data_counts_and_matches_all_items() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    let mut compared = 0;
    for def in items.all() {
        let expected_buy = ((def.value as f32 * config.buy_rate).floor() as i32).max(1);
        // river water has sellValue 0: the trader never buys it
        let expected_sell = if def.sell_value == Some(0) {
            0
        } else {
            ((def.value as f32 * config.sell_rate).floor() as i32).max(1)
        };

        let actual_buy = buy_price(def, config.buy_rate);
        let actual_sell = sell_price(def, config.sell_rate);

        assert_eq!(actual_buy, expected_buy, "buy price mismatch for '{}'", def.id);
        assert_eq!(actual_sell, expected_sell, "sell price mismatch for '{}'", def.id);
        assert!(actual_buy >= 1);
        assert!(actual_sell >= 1 || def.sell_value == Some(0));

        compared += 1;
    }

    // every item in data/items.json is compared
    assert_eq!(compared, items.all().count());
    assert!(compared > 0);

    // Verify key hand-calculated prices from items.json
    let beans = items.get("canned_beans").expect("canned_beans");
    assert_eq!(beans.value, 7);
    assert_eq!(buy_price(beans, config.buy_rate), 7);
    assert_eq!(sell_price(beans, config.sell_rate), 3); // floor(7 * 0.5) = 3

    let medkit = items.get("medkit").expect("medkit");
    assert_eq!(medkit.value, 45);
    assert_eq!(buy_price(medkit, config.buy_rate), 45);
    assert_eq!(sell_price(medkit, config.sell_rate), 22); // floor(45 * 0.5) = 22

    let ammo = items.get("pistol_ammo").expect("pistol_ammo");
    assert_eq!(ammo.value, 1);
    assert_eq!(buy_price(ammo, config.buy_rate), 1);
    assert_eq!(sell_price(ammo, config.sell_rate), 1); // floor(1 * 0.5) = 0, clamped to 1
}
