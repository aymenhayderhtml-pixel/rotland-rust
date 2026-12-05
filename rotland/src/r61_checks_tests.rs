//! Round checks for R61 (R61-12): every new data file loads together, and a save from before R61
//! (no `bags`, no `hold`, no stalker) loads through the real restore code with empty storage.

use game::heavy_carry::HeavyCarryConfig;
use game::horse_herds::HerdStepConfig;
use game::horses::HorseConfig;
use game::horses::bags::SaddlebagConfig;
use game::horses::care::CareConfig;
use game::boats::BoatConfig;
use game::boats::hold::HoldConfig;
use game::spawner_config::SpawnConfig;
use game::zombie::StalkerConfig;
use game::zombie::defs::ZombieDefs;
use game::ItemRegistry;
use save::SaveFile;
use serde_json::{Value, json};

use crate::boat_world::BoatWorld;
use crate::horse_view::HorseSim;

fn read_repo(rel: &str) -> String {
    std::fs::read_to_string(paths::repo_path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn lake() -> world::WorldGenerator {
    world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
}

fn sim() -> HorseSim {
    HorseSim::new(HorseConfig::default(), HerdStepConfig::default())
}

/// The R51 horse record, written before saddles, bags and the fed meter existed.
fn old_horse_save() -> Value {
    json!({
        "horses": [{ "id": 77, "x": 10.0, "y": 1.0, "z": -20.0, "yaw": 0.5, "name": "Ash" }],
        "tamed_wild_ids": [77]
    })
}

#[test]
fn r61_all_new_data_files_load() {
    HeavyCarryConfig::from_json(&read_repo("data/carry.json")).expect("carry.json loads");
    game::NoiseRingConfig::from_json(&read_repo("data/noise_rings.json")).expect("noise_rings.json loads");
    StalkerConfig::from_json(&read_repo("data/stalker.json")).expect("stalker.json loads");
    let care = CareConfig::from_repo().expect("horse_care.json loads");
    let bags = SaddlebagConfig::from_care(&care);
    assert!(bags.slots > 0 && bags.max_weight > 0.0, "saddlebag keys are set");
    HoldConfig::from_motor_json(&read_repo("data/motor_boat.json")).expect("motor_boat.json hold keys load");
    let defs = ZombieDefs::load(&paths::repo_path("data/zombies.json")).expect("zombies.json loads");
    let stalker = defs.types.get("stalker").expect("zombies.json has a stalker row");
    assert_eq!(stalker.models, vec!["zombie_stalker".to_string()]);
    let spawn = SpawnConfig::load(&paths::repo_path("data/spawning.json")).expect("spawning.json loads");
    assert!(spawn.types.night.iter().any(|e| e.id == "stalker"), "stalker is in the night table");
    assert!(!spawn.types.day.iter().any(|e| e.id == "stalker"), "stalker is never in the day table");
    let items = ItemRegistry::from_repo().expect("items.json loads");
    assert!(items.get("car_parts").expect("car_parts").heavy, "car parts are heavy");
    assert!(items.get("fuel_can").expect("fuel_can").heavy, "fuel cans are heavy");
    assert!(!items.get("saddle").expect("saddle").heavy, "a saddle is not heavy");
}

#[test]
fn r61_old_horse_save_without_bags_loads() {
    let mut old_sim = sim();
    old_sim.bags.add("apple", 2);
    crate::horse_save::restore(&mut old_sim, Some(&old_horse_save()), &|_, _| 4.0);
    assert!(old_sim.tamed.is_some(), "the old horse loads");
    assert_eq!(old_sim.care.fed, 70.0, "an old save starts fed");
    assert!(!old_sim.care.saddled, "an old save has no saddle");
    assert_eq!(old_sim.bags.count("apple"), 0, "an old save has empty saddlebags");
}

#[test]
fn r61_old_boat_save_without_hold_loads() {
    let wgen = lake();
    let lake = wgen.lake().unwrap();
    let before = BoatWorld::new(lake, None, BoatConfig::default());
    let old = crate::boat_save::to_extra(&before);
    assert!(old.get(crate::boat_save::HOLD_KEY).is_none(), "an empty hold writes no key (old shape)");
    let loaded = BoatWorld::new(lake, Some(&old), BoatConfig::default());
    assert_eq!(loaded.hold.count("carrot"), 0);
    assert_eq!(loaded.hold.slot_count(), 8, "the hold keeps its slots from motor_boat.json");
}

#[test]
fn r61_old_save_file_loads_with_empty_storage() {
    // A whole save file as an old game wrote it: `horses` and `boats` with no R61 keys
    let wgen = lake();
    let lake = wgen.lake().unwrap();
    let boats = crate::boat_save::to_extra(&BoatWorld::new(lake, None, BoatConfig::default()));
    let mut file = SaveFile::new();
    file.systems.extra.insert(crate::horse_save::KEY.to_string(), old_horse_save());
    file.systems.extra.insert(crate::boat_save::KEY.to_string(), boats);
    let text = file.to_json_pretty().expect("the save writes");
    let back = SaveFile::from_json_str(&text).expect("the save reads back");

    let mut loaded_sim = sim();
    crate::horse_save::restore(&mut loaded_sim, back.systems.extra.get(crate::horse_save::KEY), &|_, _| 4.0);
    assert!(loaded_sim.tamed.is_some(), "the horse loads from the whole file");
    assert_eq!(loaded_sim.bags.count("apple"), 0, "no saddlebag contents");

    let loaded_boats = BoatWorld::new(lake, back.systems.extra.get(crate::boat_save::KEY), BoatConfig::default());
    assert_eq!(loaded_boats.hold.count("carrot"), 0, "no hold contents");
}
