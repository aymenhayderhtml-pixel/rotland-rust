//! Tests for the carry weight rules (V10 S5): weight sums, the carry limit and the speed steps.

use std::sync::Arc;

use game_core::items::{Inventory, ItemRegistry};

use super::*;
use crate::clothing::{ClothingConfig, ClothingState};

fn cfg() -> WeightConfig {
    WeightConfig::from_json(
        r#"{
            "baseKg": 30.0,
            "categoryKg": { "food": 0.4, "ammo": 0.02 },
            "packKg": { "pack_small": 5.0 },
            "packQuickSlots": { "pack_small": 2 },
            "maxQuickSlots": 4,
            "strengthSkill": "agility",
            "strengthKgPerLevel": 0.5,
            "steps": {
                "slowAtRatio": 1.0,
                "slowSpeedMul": 0.7,
                "crawlAtRatio": 1.5,
                "crawlSpeedMul": 0.35,
                "hardCapMul": 1.6
            }
        }"#,
    )
    .expect("test weight config")
}

fn registry() -> ItemRegistry {
    ItemRegistry::from_json(
        r#"{
            "beans":    { "name": "Beans",  "category": "food",     "weight": 0.5, "maxStack": 10 },
            "bullet":   { "name": "Bullet", "category": "ammo",     "weight": 0.0, "maxStack": 60 },
            "rock":     { "name": "Rock",   "category": "material", "weight": 2.0, "maxStack": 5 },
            "pack_small": { "name": "Small Pack", "category": "clothing", "weight": 1.0, "maxStack": 1 }
        }"#,
    )
    .expect("test items")
}

fn bag(registry: &ItemRegistry) -> Inventory {
    Inventory::with_capacity_and_registry(10, 500.0, Arc::new(registry.clone()))
}

#[test]
fn an_item_without_a_weight_uses_its_category_default() {
    let reg = registry();
    let cfg = cfg();
    let bullet = reg.get("bullet").expect("bullet");
    assert!((item_weight(bullet, &cfg) - 0.02).abs() < 1e-6);
    let beans = reg.get("beans").expect("beans");
    assert_eq!(item_weight(beans, &cfg), 0.5);
    // A category with no default weighs nothing.
    let rock = reg.get("rock").expect("rock");
    assert_eq!(item_weight(rock, &cfg), 2.0);
}

#[test]
fn carried_weight_sums_every_stack() {
    let reg = registry();
    let cfg = cfg();
    let mut inv = bag(&reg);
    inv.add("beans", 3); // 3 x 0.5
    inv.add("bullet", 10); // 10 x 0.02 (category default)
    inv.add("rock", 2); // 2 x 2.0
    let total = carried_weight(&inv, &reg, &cfg);
    assert!((total - 5.7).abs() < 1e-5, "got {total}");
    assert_eq!(carried_weight(&bag(&reg), &reg, &cfg), 0.0);
}

#[test]
fn carry_limit_adds_base_gear_strength_and_meal() {
    let cfg = cfg();
    assert_eq!(carry_limit(&CarryInputs::default(), &cfg), 30.0);
    let inputs = CarryInputs {
        gear_kg: 6.5,
        quick_slots: 2,
        strength_level: 4,
        extra_kg: 2.0,
    };
    let limit = carry_limit(&inputs, &cfg);
    assert!(
        (limit - (30.0 + 6.5 + 2.0 + 2.0)).abs() < 1e-5,
        "got {limit}"
    );
    // A broken config can never make the limit zero (a divide by zero later).
    let tiny = WeightConfig {
        base_kg: 0.0,
        strength_kg_per_level: 0.0,
        ..cfg
    };
    assert!(carry_limit(&CarryInputs::default(), &tiny) >= 1.0);
}

#[test]
fn speed_steps_are_normal_then_slow_then_crawl() {
    let cfg = cfg();
    let normal = evaluate(29.9, 30.0, &cfg);
    assert_eq!(normal.level, CarryLevel::Normal);
    assert_eq!(normal.speed_mul, 1.0);
    assert!(normal.can_sprint);

    // At the limit the walk slows and the sprint stops.
    let heavy = evaluate(30.0, 30.0, &cfg);
    assert_eq!(heavy.level, CarryLevel::Heavy);
    assert_eq!(heavy.speed_mul, 0.7);
    assert!(!heavy.can_sprint);
    assert_eq!(evaluate(44.0, 30.0, &cfg).level, CarryLevel::Heavy);

    // Far over: crawl speed.
    let crawl = evaluate(45.0, 30.0, &cfg);
    assert_eq!(crawl.level, CarryLevel::Crawl);
    assert_eq!(crawl.speed_mul, 0.35);
    assert!(!crawl.can_sprint);

    // A zero limit is the worst case, never a panic or a speed-up.
    assert_eq!(evaluate(1.0, 0.0, &cfg).level, CarryLevel::Crawl);
    // Negative weights are clamped to nothing carried.
    assert_eq!(
        evaluate(-3.0, 30.0, &cfg),
        Encumbrance {
            level: CarryLevel::Normal,
            speed_mul: 1.0,
            can_sprint: true,
        }
    );
}

#[test]
fn gear_kg_and_quick_slots_come_from_rigs_and_packs() {
    let cfg = cfg();
    let clothing_cfg = ClothingConfig::from_json(
        r#"{
            "items": {
                "jacket": { "slot": "jacket", "carryKg": 3.0, "quickSlots": 2 },
                "pants":  { "slot": "legs",   "carryKg": 1.5, "quickSlots": 2 },
                "cap":    { "slot": "head" }
            }
        }"#,
    )
    .expect("test clothing");
    let reg = registry();
    let mut inv = bag(&reg);
    inv.add("pack_small", 1);
    let mut worn = ClothingState::new();
    assert!(
        worn.equip(crate::clothing::ClothingSlot::Jacket, "jacket")
            .is_none()
    );
    assert!(
        worn.equip(crate::clothing::ClothingSlot::Legs, "pants")
            .is_none()
    );
    assert!(
        worn.equip(crate::clothing::ClothingSlot::Head, "cap")
            .is_none()
    );

    let kg = gear_bonus_kg(&inv, &worn, &clothing_cfg, &cfg);
    assert!((kg - (3.0 + 1.5 + 5.0)).abs() < 1e-5, "got {kg}");
    // 2 + 2 from the clothing and 2 from the pack, capped at 4.
    assert_eq!(gear_quick_slots(&inv, &worn, &clothing_cfg, &cfg), 4);

    // Nothing worn or carried: no bonus.
    let empty = Inventory::with_capacity_and_registry(10, 500.0, Arc::new(reg));
    assert_eq!(
        gear_bonus_kg(&empty, &ClothingState::new(), &clothing_cfg, &cfg),
        0.0
    );
    assert_eq!(
        gear_quick_slots(&empty, &ClothingState::new(), &clothing_cfg, &cfg),
        0
    );
}

#[test]
fn level_index_and_label() {
    assert_eq!(CarryLevel::Normal.index(), 0);
    assert_eq!(CarryLevel::Heavy.index(), 1);
    assert_eq!(CarryLevel::Crawl.index(), 2);
    assert!(!CarryLevel::Normal.is_heavy());
    assert!(CarryLevel::Heavy.is_heavy());
    assert_eq!(CarryLevel::Crawl.label(), "Overloaded");
}

#[test]
fn shipped_weight_and_clothing_data_load() {
    let cfg = WeightConfig::from_repo().expect("data/weight.json loads");
    assert!(cfg.base_kg > 0.0);
    assert!(cfg.steps.crawl_at_ratio >= cfg.steps.slow_at_ratio);
    assert!(cfg.steps.hard_cap_mul >= cfg.steps.crawl_at_ratio);
    let clothing = ClothingConfig::from_repo().expect("data/clothing.json loads");
    assert!(
        clothing.items.values().any(|def| def.carry_kg > 0.0),
        "no clothing item gives carry capacity"
    );
}
