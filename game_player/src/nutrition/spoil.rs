//! Food freshness in the bag (V10 S3).
//!
//! Freshness is a 0..1 number kept per stack in `ItemStack.wear` (weapons use the same
//! field for condition; an item is never both a weapon and food). It is saved with the
//! inventory already, so old saves load every food stack fresh.

use game_core::items::{Inventory, ItemDef, ItemRegistry, ItemStack};

/// 1.0 = fresh, 0.0 = spoiled.
pub fn freshness(stack: &ItemStack) -> f32 {
    stack.condition()
}

/// Freshness after `hours` more in-game hours in the bag (linear over `spoilDays`).
pub fn after_hours(def: &ItemDef, fresh: f32, hours: f32) -> f32 {
    let fresh = fresh.clamp(0.0, 1.0);
    if !def.is_perishable() || hours <= 0.0 || !hours.is_finite() {
        return fresh;
    }
    (fresh - hours / (def.spoil_days * 24.0)).clamp(0.0, 1.0)
}

/// Freshness is kept in whole percent steps, so the bag is not marked changed every frame.
// new: DECISIONS 2026-12-10 (1% steps: one inventory event per step instead of per frame)
const FRESHNESS_STEP: f32 = 0.01;

/// Decays every perishable stack by `hours` of in-game time. Preserved food
/// (no `spoilDays`) is never touched.
pub fn tick_inventory(inv: &mut Inventory, items: &ItemRegistry, hours: f32) {
    if hours <= 0.0 || !hours.is_finite() {
        return;
    }
    let mut touched = false;
    for slot in inv.slots_mut() {
        let Some(stack) = slot else { continue };
        let Some(def) = items.get(&stack.item_id) else { continue };
        if !def.is_perishable() {
            continue;
        }
        let before = freshness(stack);
        let now = (after_hours(def, before, hours) / FRESHNESS_STEP).floor() * FRESHNESS_STEP;
        if now < before - 1e-6 {
            stack.wear = Some(now.clamp(0.0, 1.0));
            touched = true;
        }
    }
    if touched {
        inv.set_changed();
    }
}

/// Least fresh stack of an item, or None when the bag has none.
pub fn worst_freshness(inv: &Inventory, item_id: &str) -> Option<f32> {
    inv.slots()
        .iter()
        .flatten()
        .filter(|s| s.item_id == item_id)
        .map(freshness)
        .reduce(f32::min)
}

/// Takes one unit of `item_id` from the least fresh stack (old food is eaten first).
/// Returns the freshness of the taken unit, or None when the bag has none.
pub fn take_one(inv: &mut Inventory, item_id: &str) -> Option<f32> {
    let mut worst: Option<(usize, f32)> = None;
    for (i, stack) in inv.slots().iter().enumerate() {
        let Some(s) = stack else { continue };
        if s.item_id != item_id {
            continue;
        }
        let f = freshness(s);
        if worst.is_none_or(|(_, w)| f < w) {
            worst = Some((i, f));
        }
    }
    let (slot, f) = worst?;
    inv.remove_from_slot(slot, 1);
    Some(f)
}
