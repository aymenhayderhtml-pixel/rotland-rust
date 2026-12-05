//! Saves the rowing boats under `systems.extra["boats"]`: where each boat was left.
//! Loading goes through `BoatWorld::new`, which reads the same value (missing = dock spots).

use game::items::Inventory;
use serde_json::Value;

use super::boat_world::BoatWorld;

/// The key in `systems.extra`.
pub const KEY: &str = "boats";

/// The save value for the current boats, with the motor boat's repair, fuel, health and found state.
pub fn to_extra(world: &BoatWorld) -> Value {
    game::boats::to_json_with_motor(&world.boats, &world.motor)
}

/// The key of the motor boat hold inside the boats save (only written when not empty).
#[cfg_attr(not(test), allow(dead_code))] // hold not wired yet: BoatWorld has no hold (R61-08 Worker notes)
pub const HOLD_KEY: &str = "hold";

/// The hold contents for the save: `None` when the hold is empty (no key is written).
#[cfg_attr(not(test), allow(dead_code))] // hold not wired yet: BoatWorld has no hold (R61-08 Worker notes)
pub fn hold_extra(hold: &Inventory) -> Option<Value> {
    if hold.slots().iter().all(|s| s.is_none()) {
        return None;
    }
    Some(game::horses::bags::bags_to_save(hold))
}

/// Replaces the hold contents with the saved ones. Missing key (old save or new game) = empty.
#[cfg_attr(not(test), allow(dead_code))] // hold not wired yet: BoatWorld has no hold (R61-08 Worker notes)
pub fn hold_restore(extra: Option<&Value>, hold: &mut Inventory) {
    hold.clear();
    let saved = extra.and_then(|v| game::horses::bags::bags_from_save(v.get(HOLD_KEY)));
    if let Some(data) = saved {
        data.read_into_inventory(hold);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_save_old_boat_save_has_no_hold() {
        let mut hold = Inventory::with_capacity(8, 60.0);
        hold.add("carrot", 3);
        hold_restore(None, &mut hold);
        assert_eq!(hold.count("carrot"), 0, "an old save loads with an empty hold");
        let old = serde_json::json!({ "boats": [] });
        hold_restore(Some(&old), &mut hold);
        assert_eq!(hold.count("carrot"), 0, "a boats save with no hold key loads empty");
    }

    #[test]
    fn storage_save_hold_round_trip_and_empty_writes_no_key() {
        let mut hold = Inventory::with_capacity(8, 60.0);
        assert!(hold_extra(&hold).is_none());
        hold.add("carrot", 3);
        let extra = hold_extra(&hold).expect("items are saved");
        let wrapped = serde_json::json!({ "boats": [], HOLD_KEY: extra });
        let mut back = Inventory::with_capacity(8, 60.0);
        hold_restore(Some(&wrapped), &mut back);
        assert_eq!(back.count("carrot"), 3);
    }
}
