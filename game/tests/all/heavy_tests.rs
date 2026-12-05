//! R61-03: heavy salvage items and the heavy carry rule (pure).

use std::sync::Arc;

use game::items::{Inventory, InventorySaveData, ItemRegistry};
use game_player::heavy_carry::{carries_heavy, heavy_speed_mul, HeavyCarryConfig};

fn registry() -> Arc<ItemRegistry> {
    Arc::new(ItemRegistry::from_repo().expect("data/items.json"))
}

fn carry_config() -> HeavyCarryConfig {
    let text = std::fs::read_to_string(paths::repo_path("data/carry.json")).expect("read data/carry.json");
    HeavyCarryConfig::from_json(&text).expect("parse data/carry.json")
}

#[test]
fn heavy_json_has_the_speed_key() {
    let cfg = carry_config();
    assert_eq!(cfg.speed_mul, 0.8);
    assert!(cfg.validate().is_ok());
}

#[test]
fn heavy_validate_rejects_zero_and_above_one() {
    let at = |v: f32| HeavyCarryConfig { speed_mul: v }.validate();
    assert!(at(0.0).is_err());
    assert!(at(0.2).is_err());
    assert!(at(1.01).is_err());
    assert!(at(f32::NAN).is_err());
    assert!(at(0.3).is_ok());
    assert!(at(1.0).is_ok());
}

#[test]
fn heavy_items_json_flags_only_the_big_salvage() {
    let items = registry();
    assert!(items.get("car_parts").expect("car_parts").heavy);
    assert!(items.get("fuel_can").expect("fuel_can").heavy);
    assert!(!items.get("scrap_metal").expect("scrap_metal").heavy);
    assert!(!items.get("wood").expect("wood").heavy);
    assert!(!items.get("rifle").expect("rifle").heavy);
}

#[test]
fn heavy_carries_heavy_needs_one_heavy_item() {
    let items = registry();
    let mut bag = Inventory::with_registry(items.clone());
    assert!(!carries_heavy(&bag, &items));

    bag.add("wood", 3);
    assert!(!carries_heavy(&bag, &items));

    bag.add("fuel_can", 1);
    assert!(carries_heavy(&bag, &items));
}

#[test]
fn heavy_speed_mul_is_one_when_not_carrying() {
    let cfg = carry_config();
    assert_eq!(heavy_speed_mul(false, &cfg), 1.0);
}

#[test]
fn heavy_speed_mul_is_config_when_carrying() {
    let cfg = carry_config();
    assert_eq!(heavy_speed_mul(true, &cfg), cfg.speed_mul);
}

#[test]
fn heavy_old_inventory_save_without_flag_still_loads() {
    let items = registry();
    let old_json = r#"{"stacks":[{"slot":0,"id":"wood","count":2}]}"#;
    let save: InventorySaveData = serde_json::from_str(old_json).expect("parse old save");
    let mut bag = Inventory::with_registry(items.clone());
    save.read_into_inventory(&mut bag);
    assert_eq!(bag.count("wood"), 2);
    assert!(!carries_heavy(&bag, &items));
}
