//! Unit tests of the clothing rules.

use std::sync::Arc;

use game_core::items::{Inventory, ItemRegistry};

use super::{
    ClothingConfig, ClothingSlot, ClothingState, EquipOutcome, SAVE_ID,
};

fn test_cfg() -> ClothingConfig {
    ClothingConfig::from_json(
        r#"{
            "maxWarmth": 50.0,
            "maxBiteArmor": 0.5,
            "maxSlashArmor": 0.5,
            "minWoundChanceMul": 0.1,
            "wetness": {
                "rainSoakPerSec": 0.1,
                "swimSoakPerSec": 0.5,
                "dryPerSec": 0.01,
                "dryNearFirePerSec": 0.2,
                "wetWarmthLoss": 0.5,
                "innerLayerSoakMul": 0.5
            },
            "items": {
                "cap":   { "slot": "head",   "warmth": 10.0, "waterproof": 0.0, "biteArmor": 0.1, "slashArmor": 0.05 },
                "beanie":{ "slot": "head",   "warmth": 12.0, "waterproof": 0.0, "biteArmor": 0.1, "slashArmor": 0.05 },
                "coat":  { "slot": "jacket", "warmth": 20.0, "waterproof": 0.5, "biteArmor": 0.2, "slashArmor": 0.2 },
                "shirt": { "slot": "torso",  "warmth": 10.0, "waterproof": 0.0, "biteArmor": 0.1, "slashArmor": 0.1 },
                "heavy": { "slot": "boots",  "warmth": 1.0,  "waterproof": 0.0, "biteArmor": 0.4, "slashArmor": 0.4 }
            }
        }"#,
    )
    .expect("valid test clothing json")
}

fn test_inventory() -> Inventory {
    let registry = ItemRegistry::from_json(
        r#"{
            "cap":    { "name": "Cap",    "category": "clothing", "weight": 0.1, "maxStack": 1, "value": 1 },
            "beanie": { "name": "Beanie", "category": "clothing", "weight": 0.2, "maxStack": 1, "value": 1 },
            "coat":   { "name": "Coat",   "category": "clothing", "weight": 1.0, "maxStack": 1, "value": 1 },
            "rock":   { "name": "Rock",   "category": "material", "weight": 0.5, "maxStack": 5, "value": 1 }
        }"#,
    )
    .expect("valid test items json");
    Inventory::with_capacity_and_registry(8, 40.0, Arc::new(registry))
}

#[test]
fn every_slot_has_a_unique_id_and_index() {
    let mut seen = Vec::new();
    for slot in ClothingSlot::ALL {
        assert_eq!(ClothingSlot::from_id(slot.id()), Some(slot));
        assert!(!seen.contains(&slot.index()), "duplicate index for {}", slot.id());
        seen.push(slot.index());
        assert!(slot.index() < ClothingSlot::COUNT);
    }
    assert_eq!(seen.len(), ClothingSlot::COUNT);
    assert_eq!(ClothingSlot::from_id("hat"), None);
}

#[test]
fn equip_swaps_the_layer_and_unequip_clears_it() {
    let mut state = ClothingState::new();
    assert_eq!(state.equip(ClothingSlot::Head, "cap"), None);
    assert_eq!(state.worn(ClothingSlot::Head), Some("cap"));
    assert_eq!(state.equip(ClothingSlot::Head, "beanie"), Some("cap".into()));
    assert_eq!(state.worn(ClothingSlot::Head), Some("beanie"));
    assert_eq!(state.worn_count(), 1);
    assert!(state.is_worn("beanie"));
    assert_eq!(state.unequip(ClothingSlot::Head), Some("beanie".into()));
    assert_eq!(state.unequip(ClothingSlot::Head), None);
    assert_eq!(state.worn_count(), 0);
}

#[test]
fn equip_from_the_bag_moves_the_item_and_returns_the_old_one() {
    let cfg = test_cfg();
    let mut inv = test_inventory();
    inv.add("cap", 1);
    inv.add("beanie", 1);
    let mut state = ClothingState::new();

    let cap_slot = (0..inv.slot_count()).find(|&i| inv.slot(i).is_some_and(|s| s.item_id == "cap")).unwrap();
    match state.equip_from_bag(cap_slot, &mut inv, &cfg) {
        EquipOutcome::Equipped { item, replaced } => {
            assert_eq!(item, "cap");
            assert_eq!(replaced, None);
        }
        other => panic!("expected Equipped, got {other:?}"),
    }
    assert_eq!(inv.count("cap"), 0);
    assert_eq!(state.worn(ClothingSlot::Head), Some("cap"));

    let beanie_slot = (0..inv.slot_count()).find(|&i| inv.slot(i).is_some_and(|s| s.item_id == "beanie")).unwrap();
    match state.equip_from_bag(beanie_slot, &mut inv, &cfg) {
        EquipOutcome::Equipped { item, replaced } => {
            assert_eq!(item, "beanie");
            assert_eq!(replaced, Some("cap".into()));
        }
        other => panic!("expected Equipped, got {other:?}"),
    }
    assert_eq!(inv.count("cap"), 1, "the old layer goes back into the bag");
    assert_eq!(state.worn(ClothingSlot::Head), Some("beanie"));

    inv.add("rock", 1);
    let rock_slot = (0..inv.slot_count()).find(|&i| inv.slot(i).is_some_and(|s| s.item_id == "rock")).unwrap();
    assert_eq!(state.equip_from_bag(rock_slot, &mut inv, &cfg), EquipOutcome::NotClothing);
    assert_eq!(state.equip_from_bag(99, &mut inv, &cfg), EquipOutcome::NoItem);
}

#[test]
fn unequip_goes_back_into_the_bag() {
    let mut inv = test_inventory();
    let mut state = ClothingState::new();
    state.equip(ClothingSlot::Jacket, "coat");
    assert_eq!(state.unequip_to_bag(ClothingSlot::Jacket, &mut inv), Some("coat".into()));
    assert_eq!(inv.count("coat"), 1);
    assert_eq!(state.worn(ClothingSlot::Jacket), None);

    // A full bag keeps the item worn.
    let mut full = test_inventory();
    for _ in 0..full.slot_count() {
        full.add("rock", 5);
    }
    state.equip(ClothingSlot::Jacket, "coat");
    assert_eq!(state.unequip_to_bag(ClothingSlot::Jacket, &mut full), None);
    assert_eq!(state.worn(ClothingSlot::Jacket), Some("coat"));
}

#[test]
fn warmth_drops_as_the_layers_get_wet_and_comes_back_near_fire() {
    let cfg = test_cfg();
    let mut state = ClothingState::new();
    state.equip(ClothingSlot::Head, "cap"); // 10
    state.equip(ClothingSlot::Jacket, "coat"); // 20
    assert!((state.warmth_points(&cfg) - 30.0).abs() < 1e-5);
    assert!((state.warmth_insulation(&cfg) - 0.6).abs() < 1e-5);

    // 10 s of full rain: the cap (waterproof 0) soaks to 1.0, the coat (0.5) to 0.5.
    state.step_wetness(&cfg, 10.0, 1.0, false, false);
    assert!((state.wetness(ClothingSlot::Head) - 1.0).abs() < 1e-5);
    assert!((state.wetness(ClothingSlot::Jacket) - 0.5).abs() < 1e-5);
    // Warmth: 10 * (1 - 0.5 * 1.0) + 20 * (1 - 0.5 * 0.5) = 5 + 15 = 20.
    assert!((state.warmth_points(&cfg) - 20.0).abs() < 1e-4);

    state.step_wetness(&cfg, 5.0, 0.0, false, true);
    assert!(state.wetness(ClothingSlot::Head) < 1.0);
    assert!(state.warmth_points(&cfg) > 20.0);
}

#[test]
fn swimming_soaks_faster_and_inner_layers_slower() {
    let cfg = test_cfg();
    let mut state = ClothingState::new();
    state.equip(ClothingSlot::Head, "cap");
    state.equip(ClothingSlot::Torso, "shirt");
    state.step_wetness(&cfg, 1.0, 0.0, true, false);
    let cap = state.wetness(ClothingSlot::Head);
    let shirt = state.wetness(ClothingSlot::Torso);
    assert!((cap - 0.5).abs() < 1e-5, "cap {cap}");
    assert!((shirt - 0.25).abs() < 1e-5, "shirt {shirt}");
}

#[test]
fn armor_sums_per_layer_and_is_capped() {
    let cfg = test_cfg();
    let mut state = ClothingState::new();
    state.equip(ClothingSlot::Head, "cap"); // 0.1
    state.equip(ClothingSlot::Jacket, "coat"); // 0.2
    assert!((state.bite_armor(&cfg) - 0.3).abs() < 1e-5);
    assert!((state.wound_chance_mul(&cfg) - 0.7).abs() < 1e-5);

    state.equip(ClothingSlot::Boots, "heavy"); // 0.4 more: capped at 0.5
    assert!((state.bite_armor(&cfg) - 0.5).abs() < 1e-5);
    assert!((state.wound_chance_mul(&cfg) - 0.5).abs() < 1e-5);
    // Slash: 0.05 + 0.2 + 0.4 = 0.65, capped at maxSlashArmor 0.5.
    assert!((state.slash_armor(&cfg) - 0.5).abs() < 1e-5);
}

#[test]
fn save_round_trip_keeps_worn_items_and_wetness() {
    let mut state = ClothingState::new();
    state.equip(ClothingSlot::Head, "cap");
    state.equip(ClothingSlot::Jacket, "coat");
    state.step_wetness(&test_cfg(), 4.0, 1.0, false, false);
    let saved = state.to_save();
    assert_eq!(saved["worn"]["head"], "cap");
    assert_eq!(SAVE_ID, "clothing");

    let mut loaded = ClothingState::new();
    loaded.from_save(&saved);
    assert_eq!(loaded.worn(ClothingSlot::Head), Some("cap"));
    assert_eq!(loaded.worn(ClothingSlot::Jacket), Some("coat"));
    assert!((loaded.wetness(ClothingSlot::Head) - state.wetness(ClothingSlot::Head)).abs() < 1e-6);

    // A damaged value clears the state instead of panicking.
    loaded.from_save(&serde_json::json!("nonsense"));
    assert_eq!(loaded.worn_count(), 0);
    assert_eq!(loaded.wettest(), 0.0);
}
