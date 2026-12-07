//! Buying packs of items from a shop.

use game_core::items::{Inventory, ItemRegistry};

use super::common::{BuyResult, GunsmithError, capacity_error, check_shop_offer, require_scrap};
use crate::gunsmith::config::GunsmithConfig;
use crate::gunsmith::stock::{GunsmithStock, ShopKind};

/// Checks whether 1 pack of `item_id` can be bought at `kind`, returning `(scrap_price, pack_size)`.
pub fn buy_check(
    kind: &ShopKind,
    stock: &GunsmithStock,
    item_id: &str,
    bag: &Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<(u32, u32), GunsmithError> {
    check_shop_offer(kind, stock, item_id, cfg)?;
    if !items.contains(item_id) {
        return Err(GunsmithError::NotInShop);
    }
    let entry = cfg.price_entry(item_id).ok_or(GunsmithError::NotInShop)?;
    require_scrap(bag, cfg, entry.price)?;

    let pack = entry.pack_size.max(1);
    // Avoid cloning the bag on the common path when the item already fits before scrap removal.
    if !bag.can_add_with(item_id, pack, items) {
        let mut test_bag = bag.clone();
        test_bag.remove(&cfg.scrap_item, entry.price);
        if !test_bag.can_add_with(item_id, pack, items) {
            return Err(capacity_error(&test_bag, item_id, pack, items));
        }
    }
    Ok((entry.price, pack))
}

/// Buys 1 pack of `item_id` from `kind`, paying in `scrap_metal` from `bag`.
pub fn buy(
    kind: &ShopKind,
    stock: &mut GunsmithStock,
    item_id: &str,
    bag: &mut Inventory,
    cfg: &GunsmithConfig,
    items: &ItemRegistry,
) -> Result<BuyResult, GunsmithError> {
    let (price, pack) = buy_check(kind, stock, item_id, bag, cfg, items)?;
    bag.remove(&cfg.scrap_item, price);
    bag.add_with_registry(item_id, pack, items);
    stock.take(kind, item_id, 1);
    Ok(BuyResult {
        item_id: item_id.to_string(),
        count_added: pack,
        scrap_spent: price,
    })
}
