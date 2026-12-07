//! Shared gunsmith types, errors and small helpers used by every transaction.

use game_core::items::{Inventory, ItemDef, ItemRegistry, ItemStack, WEIGHT_EPSILON};

use crate::gunsmith::config::GunsmithConfig;
use crate::gunsmith::stock::{GunsmithStock, ShopKind};

// new: DECISIONS 2026-11-26 (treat condition >= 0.9999 as undamaged)
pub(super) const FULL_CONDITION_EPS: f32 = 1e-4;
// new: DECISIONS 2026-11-26 (minimum condition factor when scrapping a broken gun)
pub(super) const BROKEN_SELL_FLOOR: f32 = 0.1;

/// Clear error enum for UI status messages and transaction refusals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GunsmithError {
    NotInShop,
    TierLocked { required: u8 },
    SoldOut,
    NotEnoughScrap { needed: u32, have: u32 },
    BagFull,
    TooHeavy,
    CannotSell,
    NotAWeapon,
    AlreadyRepaired,
    IncompatibleAttachment,
    AlreadyFitted,
    SlotOccupied { slot_mod: String },
    ModNotFitted,
}

impl std::fmt::Display for GunsmithError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotInShop => f.write_str("Not stocked here"),
            Self::TierLocked { required } => write!(f, "Requires camp tier {required}"),
            Self::SoldOut => f.write_str("Sold out"),
            Self::NotEnoughScrap { needed, have } => write!(f, "Need {needed} scrap (have {have})"),
            Self::BagFull => f.write_str("Bag is full"),
            Self::TooHeavy => f.write_str("Too heavy"),
            Self::CannotSell => f.write_str("Cannot sell that"),
            Self::NotAWeapon => f.write_str("Not a weapon"),
            Self::AlreadyRepaired => f.write_str("Already at full condition"),
            Self::IncompatibleAttachment => f.write_str("Doesn't fit this weapon"),
            Self::AlreadyFitted => f.write_str("Already fitted"),
            Self::SlotOccupied { .. } => f.write_str("Slot already has an attachment"),
            Self::ModNotFitted => f.write_str("Attachment is not fitted"),
        }
    }
}

impl std::error::Error for GunsmithError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuyResult {
    pub item_id: String,
    pub count_added: u32,
    pub scrap_spent: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SellResult {
    pub item_id: String,
    pub count_sold: u32,
    pub scrap_gained: u32,
    pub mods_returned: Vec<String>,
}

pub(super) fn capacity_error(
    bag: &Inventory,
    id: &str,
    count: u32,
    items: &ItemRegistry,
) -> GunsmithError {
    let Some(def) = items.get(id) else {
        return GunsmithError::BagFull;
    };
    let room = bag.max_weight() - bag.total_weight_with(items) + WEIGHT_EPSILON;
    if def.weight * (count as f32) > room {
        GunsmithError::TooHeavy
    } else {
        GunsmithError::BagFull
    }
}

pub(super) fn require_scrap(
    bag: &Inventory,
    cfg: &GunsmithConfig,
    needed: u32,
) -> Result<(), GunsmithError> {
    let have = bag.count(&cfg.scrap_item);
    if have < needed {
        return Err(GunsmithError::NotEnoughScrap { needed, have });
    }
    Ok(())
}

pub(super) fn repairable_weapon<'a>(
    stack: &ItemStack,
    items: &'a ItemRegistry,
) -> Option<&'a ItemDef> {
    let def = items.get(&stack.item_id)?;
    (def.is_weapon() && def.max_stack == 1).then_some(def)
}

/// Checks whether `item_id` is offered, unlocked at the current tier, and in stock at `kind`.
pub fn check_shop_offer(
    kind: &ShopKind,
    stock: &GunsmithStock,
    item_id: &str,
    cfg: &GunsmithConfig,
) -> Result<(), GunsmithError> {
    let Some(req_tier) = cfg.required_tier(kind, item_id) else {
        return Err(GunsmithError::NotInShop);
    };
    if let ShopKind::Camp { tier } = kind
        && req_tier > *tier
    {
        return Err(GunsmithError::TierLocked { required: req_tier });
    }
    if stock.qty(kind, item_id) == 0 {
        return Err(GunsmithError::SoldOut);
    }
    Ok(())
}

pub(super) fn with_bag_slot<T>(
    slot_index: usize,
    bag: &mut Inventory,
    f: impl FnOnce(&mut ItemStack, &mut Inventory) -> Result<T, GunsmithError>,
) -> Result<T, GunsmithError> {
    let mut stack = bag.slot(slot_index).cloned().ok_or(GunsmithError::NotAWeapon)?;
    let out = f(&mut stack, bag)?;
    bag.slots_mut()[slot_index] = Some(stack);
    bag.set_changed();
    Ok(out)
}
