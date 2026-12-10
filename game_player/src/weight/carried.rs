//! What the bag weighs: every item's own weight, or the default of its category.

use game_core::items::{Inventory, ItemDef, ItemRegistry};

use super::config::WeightConfig;

/// Weight of one unit of an item in kg: its own weight, or the category default
/// from `data/weight.json` when the item has none (0).
pub fn item_weight(def: &ItemDef, cfg: &WeightConfig) -> f32 {
    if def.weight > 0.0 {
        def.weight
    } else {
        cfg.category_default(def.category.as_str())
    }
}

/// Total weight of the bag in kg. Every unit of a stack counts.
pub fn carried_weight(inventory: &Inventory, registry: &ItemRegistry, cfg: &WeightConfig) -> f32 {
    inventory
        .slots()
        .iter()
        .flatten()
        .filter_map(|stack| {
            registry
                .get(&stack.item_id)
                .map(|def| item_weight(def, cfg) * stack.count as f32)
        })
        .sum()
}
