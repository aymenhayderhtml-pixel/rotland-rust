//! economy wallet tests.

use crate::economy_tests_common::*;

#[test]
fn wallet_operations_and_death_penalty_hook() {
    let mut wallet = Wallet::new(20);
    assert_eq!(wallet.dollars(), 20);

    wallet.add(30);
    assert_eq!(wallet.dollars(), 50);

    assert!(wallet.try_spend(15));
    assert_eq!(wallet.dollars(), 35);

    assert!(!wallet.try_spend(100));
    assert_eq!(wallet.dollars(), 35);

    assert!(!wallet.try_spend(-10));
    assert_eq!(wallet.dollars(), 35);

    // Death penalty: empties the wallet completely
    let emptied = wallet.take_all();
    assert_eq!(emptied, 35);
    assert_eq!(wallet.dollars(), 0);

    assert_eq!(wallet.take_all(), 0);
}

#[test]
fn bank_deposit_withdraw_and_item_transfer() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg_arc = Arc::new(items);

    let mut bank = Bank::with_slots_and_registry(40, reg_arc.clone());
    let mut wallet = Wallet::new(50);

    // Deposit dollars
    let deposited = bank.deposit(&mut wallet, 30);
    assert_eq!(deposited, 30);
    assert_eq!(bank.dollars(), 30);
    assert_eq!(wallet.dollars(), 20);

    // Withdraw dollars
    let withdrawn = bank.withdraw(&mut wallet, 10);
    assert_eq!(withdrawn, 10);
    assert_eq!(bank.dollars(), 20);
    assert_eq!(wallet.dollars(), 30);

    // Transfer items between bag and bank
    let mut bag = Inventory::with_capacity_and_registry(10, 40.0, reg_arc);
    bag.add("canned_beans", 5);
    assert_eq!(bag.slot(0).unwrap().count, 5);

    // Move 3 beans from bag slot 0 to bank
    let moved_to_bank = bank.move_to_bank(&mut bag, 0, 3);
    assert_eq!(moved_to_bank, 3);
    assert_eq!(bag.slot(0).unwrap().count, 2);
    assert_eq!(bank.items().count("canned_beans"), 3);

    // Move 2 beans back from bank slot 0 to bag
    let moved_to_bag = bank.move_to_bag(&mut bag, 0, 2);
    assert_eq!(moved_to_bag, 2);
    assert_eq!(bank.items().count("canned_beans"), 1);
    assert_eq!(bag.count("canned_beans"), 4);
}

#[test]
fn save_round_trip_for_wallet_bank_trader() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg_arc = Arc::new(items);
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");

    // 1. Wallet save round trip
    let wallet = Wallet::new(125);
    let wallet_json = wallet.to_save();
    assert_eq!(wallet_json["dollars"], 125);

    let loaded_wallet = Wallet::from_save_value(&wallet_json);
    assert_eq!(loaded_wallet.dollars(), 125);

    // 2. TraderStock save round trip
    let mut stock = TraderStock::new(&config);
    stock.tick(3, 8, config.restock_hour);
    assert!(stock.take("fuel_can", 1));
    assert_eq!(stock.qty("fuel_can"), 1);
    assert_eq!(stock.last_restock_day(), 3);

    let stock_json = stock.to_save();
    assert_eq!(stock_json["restockDay"], 3);
    assert_eq!(stock_json["qty"]["fuel_can"], 1);

    let loaded_stock = TraderStock::from_save_value(&stock_json, &config);
    assert_eq!(loaded_stock.last_restock_day(), 3);
    assert_eq!(loaded_stock.qty("fuel_can"), 1);
    assert_eq!(loaded_stock.qty("water_bottle"), 6);

    // 3. Bank save round trip
    let mut bank = Bank::with_slots_and_registry(40, reg_arc.clone());
    let mut temp_wallet = Wallet::new(75);
    bank.deposit(&mut temp_wallet, 75);
    bank.items_mut().add("bandage", 5);

    let bank_json = bank.to_save();
    assert_eq!(bank_json["dollars"], 75);
    assert!(bank_json.get("items").is_some());

    let loaded_bank = Bank::from_save_value(&bank_json, reg_arc, 40);
    assert_eq!(loaded_bank.dollars(), 75);
    assert_eq!(loaded_bank.items().count("bandage"), 5);
}
