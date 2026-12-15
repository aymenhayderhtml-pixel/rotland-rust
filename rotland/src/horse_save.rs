//! Saves the tamed horse under `systems.extra["horses"]` (R51-06b) and restores it on load.
//! Loading (or starting a new game) first clears every horse state, so nothing of the old game stays.

use game::horses::bags::bags_from_save;
use game::horses::danger::HorseHealth;
use game::horses::{HORSE_SAVE_ID, from_save, to_save_with_health};
use game::items::Inventory;
use serde_json::Value;

use crate::horse_view::HorseSim;

/// The key in `systems.extra`.
pub const KEY: &str = HORSE_SAVE_ID;

/// The key of the saddlebag contents inside the horse save (only written when not empty).
pub const BAGS_KEY: &str = "bags";

/// The saddlebag contents for the save: `None` when the bags are empty (no key is written).
pub fn bags_extra(bags: &Inventory) -> Option<Value> {
    if bags.slots().iter().all(|s| s.is_none()) {
        return None;
    }
    Some(game::horses::bags::bags_to_save(bags))
}

/// Replaces the saddlebag contents with the saved ones. Missing key (old save or new game) = empty.
pub fn bags_restore(extra: Option<&Value>, bags: &mut Inventory) {
    bags.clear();
    let saved = extra.and_then(|v| bags_from_save(v.get(BAGS_KEY)));
    if let Some(data) = saved {
        data.read_into_inventory(bags);
    }
}

/// The save value: the tamed horse (none, or one) and the wild uids of tamed horses.
pub fn to_extra(sim: &HorseSim) -> Value {
    let horses: Vec<_> = sim.tamed.iter().cloned().collect();
    let mut ids: Vec<u64> = sim.tamed_wild_ids.iter().copied().collect();
    ids.sort_unstable();
    let mut value = to_save_with_health(&horses, &ids, &sim.care, &sim.danger);
    if let (Some(bags), Value::Object(map)) = (bags_extra(&sim.bags), &mut value) {
        map.insert(BAGS_KEY.to_string(), bags);
    }
    value
}

/// Replaces every horse state with the saved one (or with none when `extra` is missing: an old save
/// or a new game). A loaded horse gets the ground height here, and its wild twin never respawns.
pub fn restore(sim: &mut HorseSim, extra: Option<&Value>, ground: &dyn Fn(f32, f32) -> f32) {
    sim.reset_horses();
    bags_restore(extra, &mut sim.bags);
    sim.danger = HorseHealth::new(&sim.danger_cfg);
    sim.danger_events.clear();
    sim.getup_s = 0.0;
    let Some(value) = extra else {
        return;
    };
    let data = from_save(value);
    sim.care = data.care.clone();
    sim.tamed_wild_ids = data.tamed_wild_ids.into_iter().collect();
    if let Some(record) = data.horses.first() {
        sim.danger = HorseHealth::from_saved(record.hp, record.dead, record.flee_s, &sim.danger_cfg);
        // A dead horse's body is gone after a load: no tamed horse comes back, its wild uid stays
        if !record.dead {
            let mut horse = record.to_horse();
            horse.position.y = ground(horse.position.x, horse.position.z);
            sim.tamed = Some(horse);
            sim.tamed_draw_clip = "idle".to_string();
        }
    }
    // V10 V7: the loaded horse's breed sets its saddlebag carry
    crate::horse_ride::breed::apply_carry(sim);
    sim.reset_spots();
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::horse_herds::HerdStepConfig;
    use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
    use glam::Vec3;

    fn sim() -> HorseSim {
        HorseSim::new(HorseConfig::default(), HerdStepConfig::default())
    }

    fn flat_ground(_x: f32, _z: f32) -> f32 {
        4.0
    }

    fn tamed(mode: HorseMode) -> TamedHorse {
        TamedHorse {
            id: 77,
            wild_uid: Some(77),
            coat: HorseCoat::Chestnut,
            name: "Chestnut horse".to_string(),
            mode,
            position: Vec3::new(10.0, 1.0, -20.0),
            yaw: 0.5,
            clip: "idle".to_string(),
            speed: 0.0,
        }
    }

    #[test]
    fn horse_save_round_trip_keeps_the_same_horse_mode_and_place() {
        let mut a = sim();
        a.tamed = Some(tamed(HorseMode::Stay));
        a.tamed_wild_ids.insert(77);
        let value = to_extra(&a);
        let mut b = sim();
        restore(&mut b, Some(&value), &flat_ground);
        let h = b.tamed.as_ref().expect("the tamed horse comes back");
        assert_eq!(h.coat, HorseCoat::Chestnut);
        assert_eq!(h.mode, HorseMode::Stay);
        assert_eq!((h.position.x, h.position.z), (10.0, -20.0));
        assert_eq!(h.position.y, 4.0, "the ground height is set on load");
        assert!(b.tamed_wild_ids.contains(&77), "its wild twin never spawns again");
    }

    #[test]
    fn horse_save_old_save_and_new_game_have_no_horse() {
        let mut b = sim();
        b.tamed = Some(tamed(HorseMode::Follow));
        b.tamed_wild_ids.insert(5);
        restore(&mut b, None, &flat_ground);
        assert!(b.tamed.is_none(), "an old save loads with no horse");
        assert!(b.tamed_wild_ids.is_empty());
        let empty = to_extra(&sim());
        restore(&mut b, Some(&empty), &flat_ground);
        assert!(b.tamed.is_none(), "a new game has no horse");
    }

    #[test]
    fn storage_save_bags_round_trip() {
        let mut bags = Inventory::with_capacity(6, 30.0);
        bags.add("apple", 2);
        bags.add("carrot", 1);
        let extra = bags_extra(&bags).expect("two items are saved");
        let wrapped = serde_json::json!({ BAGS_KEY: extra });
        let mut back = Inventory::with_capacity(6, 30.0);
        bags_restore(Some(&wrapped), &mut back);
        assert_eq!(back.count("apple"), 2);
        assert_eq!(back.count("carrot"), 1);
    }

    #[test]
    fn storage_save_old_horse_save_has_no_bags() {
        let mut bags = Inventory::with_capacity(6, 30.0);
        bags.add("apple", 2);
        bags_restore(None, &mut bags);
        assert_eq!(bags.count("apple"), 0, "an old save loads with empty bags");
        let old = to_extra(&sim());
        bags_restore(Some(&old), &mut bags);
        assert_eq!(bags.count("apple"), 0, "a save with no bags key loads empty");
    }

    #[test]
    fn storage_save_empty_bags_write_no_key() {
        let bags = Inventory::with_capacity(6, 30.0);
        assert!(bags_extra(&bags).is_none());
    }
}
