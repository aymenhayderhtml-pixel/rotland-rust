//! economy trade tests.

use crate::economy_tests_common::*;

#[test]
fn buy_and_sell_moves_money_and_items() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg_arc = Arc::new(items.clone());
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    let mut wallet = Wallet::new(100);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, reg_arc);
    let mut stock = TraderStock::new(&config);

    // Initial check: trader has 6 canned beans
    assert_eq!(stock.qty("canned_beans"), 6);
    assert_eq!(bag.count("canned_beans"), 0);

    // Buy 2 canned beans at $7 each = $14
    let bought = buy(
        &mut wallet,
        &mut bag,
        &mut stock,
        "canned_beans",
        2,
        config.buy_rate,
        &items,
    );
    assert_eq!(bought, 2);
    assert_eq!(wallet.dollars(), 100 - 14);
    assert_eq!(bag.count("canned_beans"), 2);
    assert_eq!(stock.qty("canned_beans"), 4);

    // Sell 1 canned bean at $3
    let sold = sell(
        &mut wallet,
        &mut bag,
        "canned_beans",
        1,
        config.sell_rate,
        &items,
    );
    assert_eq!(sold, 1);
    assert_eq!(wallet.dollars(), 86 + 3);
    assert_eq!(bag.count("canned_beans"), 1);
    // Sold items do not increase trader stock
    assert_eq!(stock.qty("canned_beans"), 4);
}

#[test]
fn cannot_buy_without_money_or_bag_space() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg_arc = Arc::new(items.clone());
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    // Case 1: Not enough dollars
    let wallet_broke = Wallet::new(0);
    let bag = Inventory::with_capacity_and_registry(24, 40.0, reg_arc.clone());
    let mut stock = TraderStock::new(&config);

    let blocker = buy_blocker(
        &wallet_broke,
        &bag,
        &stock,
        "canned_beans",
        config.buy_rate,
        &items,
    );
    assert_eq!(blocker, Some(BuyBlocker::NotEnoughDollars));

    // Case 2: Sold out
    let wallet_rich = Wallet::new(100);
    stock.take("medkit", 1); // medkit has initial qty 1, now 0
    assert_eq!(stock.qty("medkit"), 0);

    let blocker_sold_out = buy_blocker(
        &wallet_rich,
        &bag,
        &stock,
        "medkit",
        config.buy_rate,
        &items,
    );
    assert_eq!(blocker_sold_out, Some(BuyBlocker::SoldOut));

    // Case 3: Too heavy
    // Bag with 1.0 kg max weight, holding 1.0 kg of wood
    let mut bag_heavy = Inventory::with_capacity_and_registry(5, 1.0, reg_arc.clone());
    bag_heavy.add("wood", 1); // 1.0 kg
    let blocker_heavy = buy_blocker(
        &wallet_rich,
        &bag_heavy,
        &stock,
        "canned_beans",
        config.buy_rate,
        &items,
    );
    assert_eq!(blocker_heavy, Some(BuyBlocker::TooHeavy));

    // Case 4: Bag is full (no free slots)
    // 1-slot bag with 1 crowbar (max_stack 1, weight 2.0 kg out of 100.0 kg)
    let mut bag_full_slots = Inventory::with_capacity_and_registry(1, 100.0, reg_arc);
    bag_full_slots.add("crowbar", 1);
    let blocker_full = buy_blocker(
        &wallet_rich,
        &bag_full_slots,
        &stock,
        "canned_beans",
        config.buy_rate,
        &items,
    );
    assert_eq!(blocker_full, Some(BuyBlocker::BagIsFull));
}

#[test]
fn trader_stock_deplete_and_restock_after_a_day() {
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let mut stock = TraderStock::new(&config);

    assert_eq!(stock.qty("fuel_can"), 2);
    assert_eq!(stock.qty("water_bottle"), 6);
    assert_eq!(stock.last_restock_day(), 0);

    // Deplete stock
    assert!(stock.take("fuel_can", 2));
    assert_eq!(stock.qty("fuel_can"), 0);
    assert!(stock.take("water_bottle", 4));
    assert_eq!(stock.qty("water_bottle"), 2);

    // Hour 5 on day 1: restock_hour is 6, so no restock yet
    stock.tick(1, 5, config.restock_hour);
    assert_eq!(stock.qty("fuel_can"), 0);
    assert_eq!(stock.qty("water_bottle"), 2);
    assert_eq!(stock.last_restock_day(), 0);

    // Hour 6 on day 1: triggers refill
    stock.tick(1, 6, config.restock_hour);
    assert_eq!(stock.qty("fuel_can"), 2);
    assert_eq!(stock.qty("water_bottle"), 6);
    assert_eq!(stock.last_restock_day(), 1);

    // Take one more on day 1
    assert!(stock.take("fuel_can", 1));
    assert_eq!(stock.qty("fuel_can"), 1);

    // Later on day 1: does not restock again on the same day
    stock.tick(1, 14, config.restock_hour);
    assert_eq!(stock.qty("fuel_can"), 1);
    assert_eq!(stock.last_restock_day(), 1);

    // Day 2 at hour 6: triggers second restock
    stock.tick(2, 6, config.restock_hour);
    assert_eq!(stock.qty("fuel_can"), 2);
    assert_eq!(stock.last_restock_day(), 2);
}
