//! Fitting and removing weapon attachments.

use game_core::items::{Inventory, ItemRegistry, ItemStack};
use game_core::weapons::AttachmentRegistry;

use super::common::{
    GunsmithError, capacity_error, check_shop_offer, require_scrap, with_bag_slot,
};
use crate::gunsmith::config::GunsmithConfig;
use crate::gunsmith::stock::{GunsmithStock, ShopKind};

/// Scrap cost to buy and fit `attachment_id` (`price + fit_labour`).
pub fn fit_cost(
    attachment_id: &str,
    cfg: &GunsmithConfig,
    attachments: &AttachmentRegistry,
) -> u32 {
    cfg.price_entry(attachment_id)
        .map(|e| e.price)
        .or_else(|| attachments.get(attachment_id).map(|a| a.price_scrap))
        .map_or(0, |price| price + cfg.fit_labour)
}
/// Scrap actually charged to fit `attachment_id`: labour only when it is already carried
/// in the bag, otherwise the full buy-and-fit price. The shop screen shows this same number.
pub fn fit_cost_for(
    attachment_id: &str,
    from_bag: bool,
    cfg: &GunsmithConfig,
    attachments: &AttachmentRegistry,
) -> u32 {
    if from_bag {
        cfg.fit_labour
    } else {
        fit_cost(attachment_id, cfg, attachments)
    }
}

fn fit_inner(
    shop: Option<(&ShopKind, &mut GunsmithStock)>,
    stack: &mut ItemStack,
    attachment_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
    attachments: &AttachmentRegistry,
) -> Result<u32, GunsmithError> {
    let Some(item_def) = items.get(&stack.item_id) else {
        return Err(GunsmithError::NotAWeapon);
    };
    if !item_def.is_weapon() || item_def.weapon_id.is_empty() {
        return Err(GunsmithError::NotAWeapon);
    }
    let Some(att_def) = attachments.get(attachment_id) else {
        return Err(GunsmithError::IncompatibleAttachment);
    };
    if !att_def.fits_weapon(&item_def.weapon_id) {
        return Err(GunsmithError::IncompatibleAttachment);
    }
    if stack.has_mod(attachment_id) {
        return Err(GunsmithError::AlreadyFitted);
    }
    for existing in &stack.mods {
        if attachments.get(existing).is_some_and(|d| d.slot == att_def.slot) {
            return Err(GunsmithError::SlotOccupied { slot_mod: existing.clone() });
        }
    }

    let from_bag = bag.has(attachment_id, 1);
    if !from_bag
        && let Some((kind, ref stock)) = shop
    {
        check_shop_offer(kind, stock, attachment_id, cfg)?;
    }
    let cost = fit_cost_for(attachment_id, from_bag, cfg, attachments);
    require_scrap(bag, cfg, cost)?;

    if from_bag {
        bag.remove(attachment_id, 1);
    } else if let Some((kind, stock)) = shop {
        stock.take(kind, attachment_id, 1);
    }
    if cost > 0 {
        bag.remove(&cfg.scrap_item, cost);
    }
    stack.mods.push(attachment_id.to_string());
    Ok(cost)
}

/// Fits `attachment_id` onto `stack` (charges `fit_labour` if carried in `bag`, else `fit_cost`).
pub fn fit(
    stack: &mut ItemStack,
    attachment_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
    attachments: &AttachmentRegistry,
) -> Result<u32, GunsmithError> {
    fit_inner(None, stack, attachment_id, bag, cfg, items, attachments)
}

/// Fits `attachment_id` onto `stack` at a shop (enforcing stock & tier when buying the mod).
#[allow(clippy::too_many_arguments)]
pub fn fit_at_shop(
    kind: &ShopKind,
    stock: &mut GunsmithStock,
    stack: &mut ItemStack,
    attachment_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
    attachments: &AttachmentRegistry,
) -> Result<u32, GunsmithError> {
    fit_inner(Some((kind, stock)), stack, attachment_id, bag, cfg, items, attachments)
}

/// Removes `attachment_id` from `stack` and places the attachment item into `bag`.
pub fn remove_mod(
    stack: &mut ItemStack,
    attachment_id: &str,
    bag: &mut Inventory,
    items: &ItemRegistry,
) -> Result<(), GunsmithError> {
    let Some(pos) = stack.mods.iter().position(|m| m == attachment_id) else {
        return Err(GunsmithError::ModNotFitted);
    };
    if !bag.can_add_with(attachment_id, 1, items) {
        return Err(capacity_error(bag, attachment_id, 1, items));
    }
    stack.mods.remove(pos);
    bag.add_with_registry(attachment_id, 1, items);
    Ok(())
}

pub fn fit_slot(
    slot_index: usize,
    attachment_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
    attachments: &AttachmentRegistry,
) -> Result<u32, GunsmithError> {
    with_bag_slot(slot_index, bag, |s, b| fit(s, attachment_id, b, cfg, items, attachments))
}

#[allow(clippy::too_many_arguments)]
pub fn fit_slot_at_shop(
    kind: &ShopKind,
    stock: &mut GunsmithStock,
    slot_index: usize,
    attachment_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
    attachments: &AttachmentRegistry,
) -> Result<u32, GunsmithError> {
    with_bag_slot(slot_index, bag, |s, b| {
        fit_at_shop(kind, stock, s, attachment_id, b, cfg, items, attachments)
    })
}

pub fn remove_mod_slot(
    slot_index: usize,
    attachment_id: &str,
    bag: &mut Inventory,
    items: &ItemRegistry,
) -> Result<(), GunsmithError> {
    with_bag_slot(slot_index, bag, |s, b| remove_mod(s, attachment_id, b, items))
}
