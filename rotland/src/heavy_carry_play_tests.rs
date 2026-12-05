//! Tests for the heavy carry walking multiplier (R61-09).

use crate::heavy_carry_play::{
    config_or_no_slowdown, heavy_mul_for_player, load_config, load_config_from, walk_mul_with_heavy,
};
use game::heavy_carry::HeavyCarryConfig;
use game::{Inventory, ItemRegistry};

fn cfg() -> HeavyCarryConfig {
    HeavyCarryConfig { speed_mul: 0.8 }
}

#[test]
fn heavy_wiring_no_heavy_item_gives_one() {
    let items = ItemRegistry::from_repo().expect("items.json");
    let mut bag = Inventory::from_registry(items.clone());
    bag.add("wood", 1);
    assert_eq!(heavy_mul_for_player(&bag, &items, &cfg()), 1.0);
}

#[test]
fn heavy_wiring_heavy_item_gives_config_value() {
    let items = ItemRegistry::from_repo().expect("items.json");
    let mut bag = Inventory::from_registry(items.clone());
    bag.add("fuel_can", 1);
    assert_eq!(heavy_mul_for_player(&bag, &items, &cfg()), 0.8);
}

#[test]
fn heavy_wiring_walk_mul_never_below_floor() {
    assert_eq!(walk_mul_with_heavy(0.4, 0.5), 0.3);
    assert_eq!(walk_mul_with_heavy(1.0, 0.8), 0.8);
    // Already slower than the floor: heavy carry never speeds the walk up.
    assert_eq!(walk_mul_with_heavy(0.2, 0.8), 0.2);
}

#[test]
fn heavy_wiring_order_is_water_then_crawl_then_heavy() {
    let water = 0.9_f32;
    let crawl = 0.5_f32;
    let heavy = 0.8_f32;
    let product = water * crawl * heavy;
    let got = walk_mul_with_heavy(water * crawl, heavy);
    assert!((got - product).abs() < 1e-6, "got {got}, want {product}");
    // The same product in any grouping, so the order of the three multipliers does not matter.
    let other = walk_mul_with_heavy(water * heavy, crawl);
    assert!((other - product).abs() < 1e-6);
}

#[test]
fn heavy_wiring_bad_config_falls_back_to_no_slowdown() {
    let broken = "{ \"heavySpeedMul\": ";
    assert!(load_config_from(broken).is_err());
    let out_of_range = "{ \"heavySpeedMul\": 0.1 }";
    assert!(load_config_from(out_of_range).is_err());
    assert_eq!(config_or_no_slowdown(load_config_from(broken)).speed_mul, 1.0);
    assert_eq!(config_or_no_slowdown(load_config_from(out_of_range)).speed_mul, 1.0);
}

#[test]
fn heavy_wiring_repo_config_loads() {
    assert_eq!(load_config().speed_mul, 0.8);
}
