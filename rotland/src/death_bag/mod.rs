//! The death bag (v3.1 K1): the items the death rule takes lie in one bag where the player fell.
//! Walk back to it and press E to take everything that fits.

mod props;

use glam::Vec3;

use crate::play::PlayState;

pub use props::placed;

/// The E prompt when the player stands within reach of the bag.
pub const TAKE_PROMPT: &str = "[E] Take your bag";
/// The death line added after the wallet line when a bag is left.
const BAG_LINE: &str = "Your bag is where you fell (marked on the map)";

/// Death: the items the death rule takes go into one bag at `at`. The newest bag replaces the old one.
/// Returns the death line for the toast.
// new: DECISIONS 2026-12-16 (owner: the bag drops where you die and you can go back and take it)
pub fn on_death(ps: &mut PlayState, seed: u64, at: Vec3) -> String {
    let before = ps.inventory.slots().to_vec();
    let msg = ps.camp.on_death(&mut ps.inventory, seed);
    let items = game::difficulty::lost_stacks(&before, ps.inventory.slots());
    if items.is_empty() {
        return msg;
    }
    ps.death_bag = Some(game::difficulty::DeathBag { pos: at, items });
    format!("{msg}. {BAG_LINE}")
}

/// The take prompt when the bag is within reach of `ppos`.
pub fn prompt(ps: &PlayState, ppos: Vec3) -> Option<&'static str> {
    let bag = ps.death_bag.as_ref()?;
    (bag.pos.distance(ppos) <= crate::crates::INTERACT_RANGE).then_some(TAKE_PROMPT)
}

/// E at the bag: items go back into the inventory as far as they fit. The bag is gone when empty.
/// Returns the line for the toast, or None when there is no bag.
pub fn take(ps: &mut PlayState) -> Option<String> {
    let bag = ps.death_bag.as_mut()?;
    let taken = game::difficulty::take_back(&mut bag.items, &mut ps.inventory);
    let left: u32 = bag.items.iter().map(|s| s.count).sum();
    if left == 0 {
        ps.death_bag = None;
        return Some(format!("You took your bag back ({taken} items)"));
    }
    Some(format!("You took {taken} items; {left} did not fit and stay in the bag"))
}
