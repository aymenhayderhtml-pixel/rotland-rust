//! Turning in a deliver bounty: the items it asks for leave the bag.

use game_core::items::Inventory;

use crate::bounties::config::DELIVER_ITEMS;
use crate::bounties::def::BountyDef;

/// Checks a deliver bounty is finished and takes its items out of the bag.
/// `item_name` is the display name shown in messages. Non-deliver bounties pass without
/// touching the bag. On Err nothing is removed.
// Godot: BountyManager.cs Claim (Inventory.Remove; "You need N item in the bag")
pub fn turn_in_deliver(bounty: &BountyDef, bag: &mut Inventory, item_name: &str) -> Result<(), String> {
    if bounty.bounty_type != DELIVER_ITEMS {
        return Ok(());
    }
    let Some(item) = bounty.item.as_deref() else {
        return Ok(());
    };
    if !bounty.is_done() {
        let left = (bounty.target - bounty.progress).max(0);
        return Err(format!("Not done yet: bring {left} {item_name}"));
    }
    let need = bounty.target.max(0) as u32;
    if !bag.has(item, need) {
        return Err(format!("You need {need} {item_name} in the bag"));
    }
    bag.remove(item, need);
    Ok(())
}
