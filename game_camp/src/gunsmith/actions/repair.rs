//! Repairing weapons for scrap.

use game_core::items::{Inventory, ItemRegistry, ItemStack};

use super::common::{
    FULL_CONDITION_EPS, GunsmithError, repairable_weapon, require_scrap, with_bag_slot,
};
use crate::gunsmith::config::GunsmithConfig;

/// Scrap cost to repair `stack` to 1.0 condition (`0` if undamaged or not repairable).
pub fn repair_cost(stack: &ItemStack, cfg: &GunsmithConfig, items: &ItemRegistry) -> u32 {
    let Some(def) = repairable_weapon(stack, items) else {
        return 0;
    };
    let cond = stack.condition().clamp(0.0, 1.0);
    if cond >= 1.0 - FULL_CONDITION_EPS {
        return 0;
    }
    let price = cfg
        .price_entry(&stack.item_id)
        .map(|e| e.price)
        .unwrap_or_else(|| (def.value / cfg.scrap_dollar_value.max(1)).max(1));
    (cfg.repair_rate * (price as f32) * (1.0 - cond)).ceil().max(1.0) as u32
}

/// Repairs `stack` to full condition (`wear = None`), charging `repair_cost` scrap.
pub fn repair(
    stack: &mut ItemStack,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<u32, GunsmithError> {
    if repairable_weapon(stack, items).is_none() {
        return Err(GunsmithError::NotAWeapon);
    }
    let cost = repair_cost(stack, cfg, items);
    if cost == 0 {
        return Err(GunsmithError::AlreadyRepaired);
    }
    require_scrap(bag, cfg, cost)?;
    bag.remove(&cfg.scrap_item, cost);
    stack.wear = None;
    Ok(cost)
}

pub fn repair_all_cost(bag: &Inventory, cfg: &GunsmithConfig, items: &ItemRegistry) -> u32 {
    bag.slots().iter().flatten().map(|s| repair_cost(s, cfg, items)).sum()
}

/// Repairs every worn weapon in `bag` atomically. Returns `(weapons_repaired, total_scrap_spent)`.
pub fn repair_all(
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<(u32, u32), GunsmithError> {
    let total = repair_all_cost(bag, cfg, items);
    if total == 0 {
        return Err(GunsmithError::AlreadyRepaired);
    }
    require_scrap(bag, cfg, total)?;
    bag.remove(&cfg.scrap_item, total);
    let mut count = 0;
    for slot in bag.slots_mut().iter_mut().flatten() {
        if repair_cost(slot, cfg, items) > 0 {
            slot.wear = None;
            count += 1;
        }
    }
    bag.set_changed();
    Ok((count, total))
}

pub fn repair_slot(
    slot_index: usize,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<u32, GunsmithError> {
    with_bag_slot(slot_index, bag, |s, b| repair(s, b, cfg, items))
}
