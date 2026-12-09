//! Tests for meal buffs and food spoilage (V10 S3).

use std::collections::BTreeMap;

use game_core::items::{Inventory, ItemRegistry, ItemStack};

use super::*;

/// A small registry: meat and apples spoil, jerky never does.
fn items() -> ItemRegistry {
    ItemRegistry::from_json(
        r#"{
          "raw_meat": { "name": "Raw Meat", "category": "food", "weight": 0.5, "maxStack": 10, "spoilDays": 2 },
          "apple":    { "name": "Apple", "category": "food", "weight": 0.2, "maxStack": 10, "spoilDays": 5 },
          "jerky":    { "name": "Jerky", "category": "food", "weight": 0.1, "maxStack": 10 }
        }"#,
    )
    .expect("test items")
}

/// Four one-minute meals: two max HP, one stamina, one warmth.
fn cfg() -> NutritionConfig {
    let meal = |buff: MealBuff, amount: f32| MealBuffDef { buff, amount, minutes: 1.0 };
    let mut meals = BTreeMap::new();
    meals.insert("meal_a".to_string(), meal(MealBuff::MaxHp, 0.1));
    meals.insert("meal_b".to_string(), meal(MealBuff::MaxHp, 0.1));
    meals.insert("meal_c".to_string(), meal(MealBuff::StaminaRegen, 0.25));
    meals.insert("meal_d".to_string(), meal(MealBuff::Warmth, 0.2));
    NutritionConfig { slot_count: 3, meals }
}

#[test]
fn real_data_file_loads_and_names_real_items() {
    let cfg = NutritionConfig::from_repo().expect("data/nutrition.json");
    assert!(cfg.slot_count >= 1);
    let items = ItemRegistry::from_repo().expect("data/items.json");
    for id in cfg.meals.keys() {
        assert!(items.contains(id), "nutrition.json names missing item '{id}'");
    }
}

#[test]
fn meals_fill_three_slots_then_replace_the_oldest() {
    let cfg = cfg();
    let mut state = NutritionState::new();
    for id in ["meal_a", "meal_b", "meal_c"] {
        assert!(state.eat(id, &cfg).is_some(), "{id} is a meal");
    }
    assert_eq!(state.meals().len(), 3);

    assert_eq!(state.eat("meal_d", &cfg), Some(MealBuff::Warmth));
    assert_eq!(state.meals().len(), 3);
    assert!(state.meals().iter().all(|m| m.item_id != "meal_a"), "oldest is gone");
    assert_eq!(state.meals().last().unwrap().item_id, "meal_d");
}

#[test]
fn eating_the_same_meal_again_refreshes_its_slot() {
    let cfg = cfg();
    let mut state = NutritionState::new();
    state.eat("meal_a", &cfg);
    state.tick(30.0);
    assert!(state.meals()[0].seconds_left < 60.0);

    state.eat("meal_a", &cfg);
    assert_eq!(state.meals().len(), 1, "no duplicate slot");
    assert!((state.meals()[0].seconds_left - 60.0).abs() < 1e-4);
}

#[test]
fn buffs_stack_by_kind_and_expire() {
    let cfg = cfg();
    let mut state = NutritionState::new();
    state.eat("meal_a", &cfg);
    state.eat("meal_b", &cfg);
    state.eat("meal_c", &cfg);
    assert!((state.max_health_multiplier() - 1.2).abs() < 1e-6);
    assert!((state.stamina_multiplier() - 1.25).abs() < 1e-6);

    state.tick(61.0);
    assert!(state.meals().is_empty());
    assert_eq!(state.max_health_multiplier(), 1.0);
    assert_eq!(state.xp_multiplier(), 1.0);
}

#[test]
fn ordinary_food_gives_no_meal_buff() {
    let mut state = NutritionState::new();
    assert!(state.eat("apple", &cfg()).is_none());
    assert!(state.meals().is_empty());
}

#[test]
fn nutrition_state_round_trips_through_save() {
    let cfg = cfg();
    let mut state = NutritionState::new();
    state.eat("meal_a", &cfg);
    state.eat("meal_d", &cfg);
    state.tick(5.0);

    let mut back = NutritionState::new();
    back.from_save(&state.to_save());
    assert_eq!(back, state);

    // Broken data keeps the old state.
    back.from_save(&serde_json::json!({ "meals": "nope" }));
    assert_eq!(back, state);
}

#[test]
fn raw_food_spoils_over_days_and_preserved_food_keeps() {
    let reg = items();
    let mut inv = Inventory::from_registry(reg.clone());
    inv.add("raw_meat", 3);
    inv.add("jerky", 2);

    // 24 hours = half of raw meat's 2 days.
    tick_inventory(&mut inv, &reg, 24.0);
    let meat = inv.slot(0).expect("meat stack");
    assert!((freshness(meat) - 0.5).abs() < 1e-4, "half spoiled, got {}", freshness(meat));
    assert_eq!(inv.slot(1).expect("jerky stack").wear, None, "jerky never spoils");

    tick_inventory(&mut inv, &reg, 1000.0);
    assert_eq!(inv.slot(0).unwrap().wear, Some(0.0), "spoiled, never negative");
    assert_eq!(after_hours(reg.get("raw_meat").unwrap(), 0.4, 48.0), 0.0);
}

#[test]
fn eats_the_least_fresh_stack_first() {
    let reg = items();
    let mut inv = Inventory::from_registry(reg);
    inv.add("raw_meat", 1);
    inv.slots_mut()[1] = Some(ItemStack { wear: Some(0.2), ..ItemStack::new("raw_meat", 2) });

    assert_eq!(worst_freshness(&inv, "raw_meat"), Some(0.2));
    assert_eq!(take_one(&mut inv, "raw_meat"), Some(0.2));
    assert_eq!(inv.slot(1).unwrap().count, 1);
    assert_eq!(inv.slot(0).unwrap().count, 1);
    assert_eq!(take_one(&mut inv, "apple"), None);
}

#[test]
fn a_stack_at_zero_freshness_counts_as_spoiled() {
    let mut stack = ItemStack::new("raw_meat", 1);
    assert_eq!(freshness(&stack), 1.0, "no wear = fresh");
    stack.wear = Some(0.0);
    assert_eq!(freshness(&stack), 0.0);
}
