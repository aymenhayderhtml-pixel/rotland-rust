//! Selling items back to the gunsmith for scrap.

use game_core::items::{Inventory, ItemRegistry, ItemStack};

use super::common::{
    BROKEN_SELL_FLOOR, GunsmithError, SellResult, capacity_error,
};
use crate::gunsmith::config::GunsmithConfig;

/// Scrap gained for selling `count` units of `stack` (`None` if not sellable or 0 scrap).
pub fn sell_value(
    stack: &ItemStack,
    count: u32,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Option<u32> {
    if count == 0 || stack.item_id == cfg.scrap_item {
        return None;
    }
    let def = items.get(&stack.item_id)?;
    let unit_price = if let Some(entry) = cfg.price_entry(&stack.item_id) {
        entry.price as f32 / entry.pack_size.max(1) as f32
    } else if def.value > 0 {
        def.value as f32 / cfg.scrap_dollar_value.max(1) as f32
    } else {
        return None;
    };
    let cond = if def.is_weapon() {
        stack.condition().clamp(0.0, 1.0).max(BROKEN_SELL_FLOOR)
    } else {
        1.0
    };
    let scrap = (unit_price * (count as f32) * cfg.sell_rate * cond).floor() as u32;
    (scrap > 0).then_some(scrap)
}

fn finish_sell(
    test_bag: &mut Inventory,
    mods: &[String],
    scrap: u32,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<(), GunsmithError> {
    for mod_id in mods {
        if !test_bag.can_add_with(mod_id, 1, items) {
            return Err(capacity_error(test_bag, mod_id, 1, items));
        }
        test_bag.add_with_registry(mod_id, 1, items);
    }
    if !test_bag.can_add_with(&cfg.scrap_item, scrap, items) {
        return Err(capacity_error(test_bag, &cfg.scrap_item, scrap, items));
    }
    test_bag.add_with_registry(&cfg.scrap_item, scrap, items);
    Ok(())
}

/// Sells the whole `stack`, returning any fitted mods to `bag` first, then adding scrap.
pub fn sell(
    stack: &ItemStack,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<u32, GunsmithError> {
    let scrap = sell_value(stack, stack.count, cfg, items).ok_or(GunsmithError::CannotSell)?;
    let mut test_bag = bag.clone();
    finish_sell(&mut test_bag, &stack.mods, scrap, cfg, items)?;
    *bag = test_bag;
    bag.set_changed();
    Ok(scrap)
}

/// Sells `count` (or whole stack if 0) from `bag` at `slot_index`, returning fitted mods first.
pub fn sell_slot(
    slot_index: usize,
    count: u32,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<SellResult, GunsmithError> {
    let stack = bag.slot(slot_index).cloned().ok_or(GunsmithError::CannotSell)?;
    let sell_count = if count == 0 { stack.count } else { count.min(stack.count) };
    let scrap = sell_value(&stack, sell_count, cfg, items).ok_or(GunsmithError::CannotSell)?;

    let mut test_bag = bag.clone();
    test_bag.remove_from_slot(slot_index, sell_count);
    let mods_returned = if sell_count == stack.count { stack.mods.clone() } else { Vec::new() };
    finish_sell(&mut test_bag, &mods_returned, scrap, cfg, items)?;
    *bag = test_bag;
    bag.set_changed();

    Ok(SellResult {
        item_id: stack.item_id,
        count_sold: sell_count,
        scrap_gained: scrap,
        mods_returned,
    })
}
