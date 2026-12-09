//! V10 S2 clothing: the data links to items and the worn state saves and loads.

use game::clothing::{ClothingConfig, ClothingSlot, ClothingState, EquipOutcome};
use game::items::{Inventory, ItemCategory, ItemRegistry};

#[test]
fn clothing_data_names_real_clothing_items_and_every_slot_has_one() {
    let cfg = ClothingConfig::from_repo().expect("data/clothing.json loads");
    let items = ItemRegistry::from_repo().expect("data/items.json loads");
    assert!(cfg.items.len() >= 16, "expected at least 16 clothing items, got {}", cfg.items.len());
    assert!(cfg.max_warmth > 0.0);
    assert!((0.0..=1.0).contains(&cfg.max_bite_armor));
    assert!((0.0..=1.0).contains(&cfg.max_slash_armor));
    for slot in ClothingSlot::ALL {
        assert!(
            cfg.items.values().any(|def| def.slot == slot),
            "no clothing item for the {} slot",
            slot.id()
        );
    }
    for (id, def) in &cfg.items {
        let item = items
            .get(id)
            .unwrap_or_else(|| panic!("clothing item `{id}` is missing from data/items.json"));
        assert_eq!(item.category, ItemCategory::Clothing, "item `{id}` category");
        assert!(def.warmth >= 0.0, "item `{id}` warmth");
        assert!((0.0..=1.0).contains(&def.waterproof), "item `{id}` waterproof");
        assert!((0.0..=1.0).contains(&def.bite_armor), "item `{id}` bite armor");
        assert!((0.0..=1.0).contains(&def.slash_armor), "item `{id}` slash armor");
    }
}

#[test]
fn clothing_equips_from_the_bag_and_saves() {
    let cfg = ClothingConfig::from_repo().expect("data/clothing.json loads");
    let (id, def) = cfg.items.iter().next().expect("one clothing item");
    let mut inv = Inventory::new();
    assert_eq!(inv.add(id, 1), 0);
    let bag_slot = (0..inv.slot_count())
        .find(|&i| inv.slot(i).is_some_and(|s| s.item_id == *id))
        .expect("item in the bag");

    let mut state = ClothingState::new();
    assert!(matches!(
        state.equip_from_bag(bag_slot, &mut inv, &cfg),
        EquipOutcome::Equipped { .. }
    ));
    assert_eq!(state.worn(def.slot), Some(id.as_str()));
    assert_eq!(inv.count(id), 0);

    let saved = state.to_save();
    let mut loaded = ClothingState::new();
    loaded.from_save(&saved);
    assert_eq!(loaded.worn(def.slot), Some(id.as_str()));

    // Taking it off puts it back in the bag.
    assert_eq!(loaded.unequip_to_bag(def.slot, &mut inv), Some(id.clone()));
    assert_eq!(inv.count(id), 1);
    assert_eq!(loaded.worn(def.slot), None);
}
