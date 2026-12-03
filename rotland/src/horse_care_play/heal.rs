//! Healing the owned horse (R53-09): feeding heals a little, a bandage heals a lot. Both are refused
//! for a dead horse. Feeding a full horse that is hurt still eats the food and heals it.

use game::Inventory;
use game::horses::care::try_feed;

use crate::horse_danger::react::push_events;
use crate::horse_view::HorseSim;

/// The refusal for any heal or feed when the horse is dead.
pub const DEAD_TEXT: &str = "The horse is dead";

/// A bandage needs a hurt horse and one bandage in the bag. Returns the refusal text otherwise.
pub fn try_bandage(hp_full: bool, has_item: bool) -> Result<(), &'static str> {
    if hp_full {
        return Err("The horse is not hurt.");
    }
    if !has_item {
        return Err("You have no bandage.");
    }
    Ok(())
}

/// Feeds the horse. Hungry horses use `try_feed` as before. A full horse that is hurt eats one food
/// item from the bag and heals (`feedHealHp`), without a fed change. Returns the toast text.
pub fn feed(sim: &mut HorseSim, inventory: &mut Inventory) -> Result<String, String> {
    if sim.danger.is_dead() {
        return Err(DEAD_TEXT.to_string());
    }
    let cfg = sim.care_cfg.clone();
    let hurt = sim.danger.hp < sim.danger.max;
    let text = if sim.care.fed < cfg.feed_max || !hurt {
        try_feed(&mut sim.care, inventory, &cfg).map_err(str::to_string)?
    } else {
        let id = cfg
            .feed_restore
            .keys()
            .find(|id| inventory.has(id, 1))
            .cloned()
            .ok_or_else(|| "You have no food".to_string())?;
        inventory.remove(&id, 1);
        "The horse eats and feels better".to_string()
    };
    let events = sim.danger.heal_feed(&sim.danger_cfg);
    push_events(sim, events);
    Ok(text)
}

/// Bandages the horse: one bandage from the bag, `bandageHealHp` back. Returns the toast text.
pub fn bandage(sim: &mut HorseSim, inventory: &mut Inventory) -> Result<String, String> {
    if sim.danger.is_dead() {
        return Err(DEAD_TEXT.to_string());
    }
    let item = sim.danger_cfg.bandage_item.clone();
    let hp_full = sim.danger.hp >= sim.danger.max;
    try_bandage(hp_full, inventory.has(&item, 1)).map_err(str::to_string)?;
    inventory.remove(&item, 1);
    let events = sim.danger.heal_bandage(&sim.danger_cfg);
    push_events(sim, events);
    Ok("You bandaged the horse".to_string())
}
