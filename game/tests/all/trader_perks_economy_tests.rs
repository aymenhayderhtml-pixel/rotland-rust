//! trader perks economy tests.

use crate::economy_tests_common::*;

#[test]
fn trader_perks_restock_multiplier_doubles_refill() {
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let mut stock = TraderStock::new(&config);
    stock.take("fuel_can", 2);
    stock.set_restock_mult(2.0);
    stock.fill_all();
    assert_eq!(stock.qty("fuel_can"), 4);
    assert_eq!(stock.qty("water_bottle"), 12);
}

#[test]
fn trader_perks_restock_multiplier_one_keeps_base_counts() {
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let mut stock = TraderStock::new(&config);
    stock.take("water_bottle", 6);
    stock.set_restock_mult(1.0);
    stock.fill_all();
    assert_eq!(stock.qty("water_bottle"), 6);
}

#[test]
fn trader_perks_save_round_trip_keeps_quantities_and_setter_applies() {
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let mut stock = TraderStock::new(&config);
    stock.take("fuel_can", 1);
    let saved = stock.to_save();
    let mut loaded = TraderStock::from_save_value(&saved, &config);
    assert_eq!(loaded.qty("fuel_can"), 1);
    // The multiplier is not saved: a loaded stock refills at x1 until the camp sets it again.
    loaded.fill_all();
    assert_eq!(loaded.qty("fuel_can"), 2);
    loaded.set_restock_mult(2.0);
    loaded.fill_all();
    assert_eq!(loaded.qty("fuel_can"), 4);
}
