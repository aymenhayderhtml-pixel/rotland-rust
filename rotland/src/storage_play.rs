//! Storage screens (R61-08): the car trunk, the horse's saddlebags and the boat hold share the trunk
//! screen. This file picks the store for an open key, the E prompt text, the close rule and the
//! `--storage` test demo. The rules are pure; the glue is small.

use glam::Vec3;

use game::storage::StorageTarget;
use game::{Cars, Inventory};
use glam::Vec2;

use game::horses::{HorseCoat, HorseMode, TamedHorse};

use crate::app::state::{ActorsState, UiState};
use crate::boat_world::BoatWorld;
use crate::app::test_flags::StorageDemo;
use crate::horse_tame_play::flat_dist;
use crate::horse_view::HorseSim;
use crate::{hub_ui, trunk_play};

/// The storage screen closes when the player is farther than this (the car trunk rule, frame_camp.rs).
// new: DECISIONS 2026-12-05 (R61 saddlebags and hold reuse the car trunk's 3.5 m close rule)
pub const CLOSE_DIST_M: f32 = 3.5;

/// What the close rule looks at, measured this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StorageFacts {
    /// Distance from the player to the car, the horse, or the boat (infinite when there is none).
    pub player_dist_m: f32,
    pub horse_saddled: bool,
    pub horse_stopped: bool,
    pub riding: bool,
    pub car_gone: bool,
}

impl Default for StorageFacts {
    fn default() -> Self {
        Self {
            player_dist_m: f32::INFINITY,
            horse_saddled: false,
            horse_stopped: false,
            riding: false,
            car_gone: false,
        }
    }
}

/// The close rule per storage. Car: the car is gone or driven, or the player walked off.
/// Horse: no saddled and stopped horse in reach. Boat: walked off, or the player is riding.
pub fn should_close(target: &StorageTarget, facts: StorageFacts) -> bool {
    let far = facts.player_dist_m > CLOSE_DIST_M;
    match target {
        StorageTarget::Car(_) => facts.car_gone || far,
        StorageTarget::Horse => !facts.horse_saddled || !facts.horse_stopped || far,
        StorageTarget::Boat(_) => far || facts.riding,
    }
}

/// Reads the facts the close rule needs for one open storage.
pub fn close_facts(
    target: &StorageTarget,
    player: Vec3,
    riding: bool,
    cars: Option<&Cars>,
    horse: Option<&HorseSim>,
    boats: Option<&BoatWorld>,
) -> StorageFacts {
    let mut facts = StorageFacts {
        riding,
        ..StorageFacts::default()
    };
    match target {
        StorageTarget::Car(id) => match cars.and_then(|c| c.get(id)) {
            Some(car) => {
                facts.player_dist_m = car.body.position.distance(player);
                facts.car_gone = car.is_driven();
            }
            None => facts.car_gone = true,
        },
        StorageTarget::Horse => {
            if let Some(h) = horse {
                facts.horse_saddled = h.care.saddled;
                if let Some(t) = h.tamed.as_ref() {
                    facts.player_dist_m = flat_dist(t.position, player);
                    facts.horse_stopped = t.speed <= h.ride_cfg.mount_max_speed_mps;
                }
            }
        }
        StorageTarget::Boat(_) => {
            // The hold is measured from the motor boat's hull (flat distance); no boat = closed
            let boat = boats.and_then(|bw| bw.motor_boat());
            facts.player_dist_m = boat.map_or(f32::INFINITY, |b| b.pos.distance(Vec2::new(player.x, player.z)));
        }
    }
    facts
}

/// The E prompt for opening a storage.
pub fn open_prompt(target: &StorageTarget) -> &'static str {
    match target {
        StorageTarget::Car(_) => trunk_play::OPEN_TRUNK_PROMPT,
        StorageTarget::Horse => "[E] Open saddlebags",
        StorageTarget::Boat(_) => "[E] Open boat hold",
    }
}

/// The store the trunk screen moves items into. `None` when that storage is not there.
pub fn store_mut<'a>(
    target: &StorageTarget,
    cars: Option<&'a mut Cars>,
    horse: Option<&'a mut HorseSim>,
    boats: Option<&'a mut BoatWorld>,
) -> Option<&'a mut Inventory> {
    match target {
        StorageTarget::Car(id) => cars?.get_mut(id).map(|c| &mut c.trunk),
        StorageTarget::Horse => horse.map(|h| &mut h.bags),
        StorageTarget::Boat(_) => boats.map(|b| &mut b.hold),
    }
}

/// The store for reading (the screen's list). Same rule as `store_mut`.
pub fn store_ref<'a>(
    target: &StorageTarget,
    cars: Option<&'a Cars>,
    horse: Option<&'a HorseSim>,
    boats: Option<&'a BoatWorld>,
) -> Option<&'a Inventory> {
    match target {
        StorageTarget::Car(id) => cars?.get(id).map(|c| &c.trunk),
        StorageTarget::Horse => horse.map(|h| &h.bags),
        StorageTarget::Boat(_) => boats.map(|b| &b.hold),
    }
}

/// Opens the trunk screen on a storage key (the same state the car E press sets).
pub fn open_screen(key: String, open_trunk: &mut Option<String>, hub: &mut Option<hub_ui::HubUiState>) {
    *open_trunk = Some(key);
    *hub = Some(hub_ui::HubUiState::new(hub_ui::HubScreen::Trunk));
}

/// Id of the saddled test horse of `--storage=saddlebags` (a test id, not a wild uid).
const STORAGE_TEST_HORSE_ID: u64 = 4_000_000_001;
/// Id of the parked test car of `--storage=car` when no car is near (a test id).
const STORAGE_TEST_CAR_ID: &str = "storage_demo_car";
/// The test items put into the saddlebags and the boat hold. All three are light enough for both.
const DEMO_ITEMS: [&str; 3] = ["bandage", "canned_beans", "wood"];
/// How far in front of the player the demo horse, boat and car are placed.
// new: DECISIONS 2026-12-05 (test demo: 2 m east of the player, inside the 3.5 m close rule)
const DEMO_OFFSET_M: f32 = 2.0;

/// The column heading of the storage's contents. No storage (the car trunk default) reads "In the trunk".
pub fn list_label(target: Option<&StorageTarget>) -> &'static str {
    match target {
        None | Some(StorageTarget::Car(_)) => "In the trunk",
        Some(StorageTarget::Horse) => "In the saddlebags",
        Some(StorageTarget::Boat(_)) => "In the boat hold",
    }
}

/// Where the `--storage=car` test car is parked: beside the player, in reach of the trunk screen.
pub fn demo_car_spot(player: Vec3) -> Vec3 {
    Vec3::new(player.x + DEMO_OFFSET_M, player.y + 1.0, player.z)
}

/// `--storage=car|saddlebags|hold` (R61-08 pictures, test only): opens the trunk screen on a storage.
/// Car: the first parked car within reach, or a test car parked 2 m east. Saddlebags: a saddled
/// tamed horse 2 m east of the player, with three items in its bags. Hold: a repaired motor boat
/// 2 m east, with three items in its hold.
pub fn apply_storage_demo(demo: Option<&StorageDemo>, actors: &mut ActorsState, ui: &mut UiState) {
    let Some(demo) = demo else {
        return;
    };
    let player = actors.player;
    match demo {
        StorageDemo::Car => {
            let Some(cars) = actors.cars.as_mut() else {
                log::warn!("--storage=car: no car system");
                return;
            };
            let near = cars
                .live_cars()
                .find(|c| !c.is_driven() && c.body.position.distance(player) < CLOSE_DIST_M)
                .map(|c| c.id.clone());
            let id = match near {
                Some(id) => id,
                None => {
                    let cfg = cars.config.clone();
                    let at = demo_car_spot(player);
                    let fuel = cfg.camp_fuel_frac * cfg.tank_litres;
                    cars.spawn_car(STORAGE_TEST_CAR_ID, &cfg.camp_colour, at, 0.0, fuel, cfg.health);
                    STORAGE_TEST_CAR_ID.to_string()
                }
            };
            log::info!("--storage=car: trunk of {id} open");
            open_screen(id, &mut actors.open_trunk, &mut ui.hub);
        }
        StorageDemo::Saddlebags => {
            let Some(view) = actors.horses.as_mut() else {
                log::warn!("--storage=saddlebags: no horse system");
                return;
            };
            let sim = &mut view.sim;
            sim.care.saddled = true;
            sim.tamed = Some(TamedHorse {
                id: STORAGE_TEST_HORSE_ID,
                wild_uid: None,
                coat: HorseCoat::Bay,
                name: "Bay horse".to_string(),
                mode: HorseMode::Stay,
                position: Vec3::new(player.x + DEMO_OFFSET_M, player.y, player.z),
                yaw: 0.0,
                clip: "idle".to_string(),
                speed: 0.0,
            });
            sim.tamed_draw_clip = "idle".to_string();
            for id in DEMO_ITEMS {
                sim.bags.add(id, 1);
            }
            log::info!("--storage=saddlebags: saddled horse 2 m east, three items in the bags");
            open_screen(StorageTarget::Horse.key(), &mut actors.open_trunk, &mut ui.hub);
        }
        StorageDemo::Hold => {
            let Some(bw) = actors.boats.as_mut() else {
                log::warn!("--storage=hold: no boat system");
                return;
            };
            // The motor boat, repaired, floats 2 m east of the player with three items in the hold
            let yaw = bw.motor_boat().map_or(0.0, |b| b.yaw);
            bw.motor.repaired = true;
            bw.motor.health = bw.motor_cfg().max_health;
            bw.place_motor_boat(Vec2::new(player.x + DEMO_OFFSET_M, player.z), yaw);
            for id in DEMO_ITEMS {
                bw.hold.add(id, 1);
            }
            log::info!("--storage=hold: motor boat 2 m east, three items in the hold");
            open_screen(StorageTarget::Boat(game::boats::MOTOR_BOAT_ID.to_string()).key(), &mut actors.open_trunk, &mut ui.hub);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::horse_herds::HerdStepConfig;
    use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
    use game::ItemRegistry;

    fn horse_sim() -> HorseSim {
        HorseSim::new(HorseConfig::default(), HerdStepConfig::default())
    }

    fn near_horse(speed: f32, dist: f32) -> TamedHorse {
        TamedHorse {
            id: 9,
            wild_uid: None,
            coat: HorseCoat::Bay,
            name: "Bay horse".to_string(),
            mode: HorseMode::Stay,
            position: Vec3::new(dist, 0.0, 0.0),
            yaw: 0.0,
            clip: "idle".to_string(),
            speed,
        }
    }

    #[test]
    fn storage_wiring_prompt_text_per_target() {
        assert_eq!(open_prompt(&StorageTarget::Car("car_1".into())), "[E] Open trunk");
        assert_eq!(open_prompt(&StorageTarget::Horse), "[E] Open saddlebags");
        assert_eq!(open_prompt(&StorageTarget::Boat("motor".into())), "[E] Open boat hold");
    }

    #[test]
    fn storage_wiring_close_rule_horse() {
        let horse = StorageTarget::Horse;
        let open = StorageFacts {
            player_dist_m: 1.0,
            horse_saddled: true,
            horse_stopped: true,
            ..StorageFacts::default()
        };
        assert!(!should_close(&horse, open), "saddled, stopped and near: stays open");
        assert!(should_close(&horse, StorageFacts { horse_saddled: false, ..open }), "not saddled: closes");
        assert!(should_close(&horse, StorageFacts { horse_stopped: false, ..open }), "too fast: closes");
        assert!(should_close(&horse, StorageFacts { player_dist_m: 4.0, ..open }), "4 m away: closes");
    }

    #[test]
    fn storage_wiring_close_rule_car_and_boat() {
        let car = StorageTarget::Car("car_1".into());
        let near = StorageFacts { player_dist_m: 1.0, ..StorageFacts::default() };
        assert!(!should_close(&car, near));
        assert!(should_close(&car, StorageFacts { car_gone: true, ..near }));
        assert!(should_close(&car, StorageFacts { player_dist_m: 4.0, ..near }));
        let boat = StorageTarget::Boat("motor".into());
        assert!(!should_close(&boat, near));
        assert!(should_close(&boat, StorageFacts { riding: true, ..near }));
    }

    #[test]
    fn storage_fix_horse_bags_need_saddled_and_stopped() {
        let mut sim = horse_sim();
        assert!(!game::horses::bags::can_open(&sim.care, true), "an unsaddled horse has no bags");
        sim.care.saddled = true;
        assert!(game::horses::bags::can_open(&sim.care, true));
        assert!(!game::horses::bags::can_open(&sim.care, false), "a moving horse never opens the bags");
    }

    #[test]
    fn storage_wiring_close_facts_reads_the_horse() {
        let mut sim = horse_sim();
        sim.care.saddled = true;
        sim.tamed = Some(near_horse(0.0, 2.0));
        let facts = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, Some(&sim), None);
        assert!(facts.horse_saddled && facts.horse_stopped);
        assert!((facts.player_dist_m - 2.0).abs() < 1e-4);
        sim.tamed = Some(near_horse(5.0, 2.0));
        let fast = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, Some(&sim), None);
        assert!(!fast.horse_stopped);
        let none = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, None, None);
        assert!(!none.horse_saddled && none.player_dist_m.is_infinite());
    }

    #[test]
    fn storage_wiring_horse_bags_save_round_trip() {
        let mut a = horse_sim();
        a.bags.add("bandage", 2);
        a.bags.add("wood", 1);
        let value = crate::horse_save::to_extra(&a);
        let mut b = horse_sim();
        crate::horse_save::restore(&mut b, Some(&value), &|_, _| 0.0);
        assert_eq!(b.bags.count("bandage"), 2);
        assert_eq!(b.bags.count("wood"), 1);
    }

    #[test]
    fn storage_wiring_apply_to_horse_moves_items() {
        let items = ItemRegistry::from_repo().expect("items.json");
        let mut sim = horse_sim();
        let mut bag = Inventory::from_registry(items.clone());
        assert_eq!(bag.add_with_registry("bandage", 3, &items), 0);
        let put = crate::hub_ui::HubAction::TrunkMove { from_trunk: false, slot: 0, count: 2 };
        {
            let store = store_mut(&StorageTarget::Horse, None, Some(&mut sim), None).expect("horse bags");
            assert!(trunk_play::apply_storage_action(&put, store, &mut bag, &items).is_some());
        }
        assert_eq!(sim.bags.count("bandage"), 2);
        assert_eq!(bag.count("bandage"), 1);
        let take = crate::hub_ui::HubAction::TrunkMove { from_trunk: true, slot: 0, count: 0 };
        {
            let store = store_mut(&StorageTarget::Horse, None, Some(&mut sim), None).expect("horse bags");
            trunk_play::apply_storage_action(&take, store, &mut bag, &items);
        }
        assert_eq!(bag.count("bandage"), 3);
        assert!(store_mut(&StorageTarget::Boat("motor".into()), None, None, None).is_none());
    }

    #[test]
    fn storage_look_list_label_per_target() {
        assert_eq!(list_label(None), "In the trunk");
        assert_eq!(list_label(Some(&StorageTarget::Car("car_1".into()))), "In the trunk");
        assert_eq!(list_label(Some(&StorageTarget::Horse)), "In the saddlebags");
        assert_eq!(list_label(Some(&StorageTarget::Boat("motor".into()))), "In the boat hold");
    }

    #[test]
    fn storage_look_demo_items_exist_and_fit_both_stores() {
        let items = ItemRegistry::from_repo().expect("items.json");
        let care = game::horses::care::CareConfig::from_repo().expect("horse_care.json");
        let hold = game::boats::hold::HoldConfig::from_motor_json(
            &std::fs::read_to_string(paths::repo_path("data/motor_boat.json")).expect("motor_boat.json"),
        )
        .expect("hold keys");
        let total: f32 = DEMO_ITEMS
            .iter()
            .map(|id| items.get(id).unwrap_or_else(|| panic!("{id} is an item")).weight)
            .sum();
        assert!(total <= care.saddlebag_max_weight, "three demo items fit the saddlebags");
        assert!(total <= hold.max_weight, "three demo items fit the boat hold");
        assert!(DEMO_ITEMS.len() <= care.saddlebag_slots && DEMO_ITEMS.len() <= hold.slots);
    }

    #[test]
    fn storage_look_demo_car_is_in_reach_of_the_trunk_screen() {
        let player = Vec3::new(10.0, 0.5, -4.0);
        let spot = demo_car_spot(player);
        assert!(Vec2::new(spot.x, spot.z).distance(Vec2::new(player.x, player.z)) < CLOSE_DIST_M);
        assert!(spot.x > player.x, "the test car is east of the player");
    }

    #[test]
    fn storage_wiring_car_path_unchanged() {
        assert_eq!(StorageTarget::from_key("car_1"), Some(StorageTarget::Car("car_1".into())));
        assert_eq!(open_prompt(&StorageTarget::Car("car_1".into())), trunk_play::OPEN_TRUNK_PROMPT);
        assert!(store_ref(&StorageTarget::Car("car_1".into()), None, None, None).is_none());
        let mut open = None;
        let mut hub = None;
        open_screen("horse".to_string(), &mut open, &mut hub);
        assert_eq!(open.as_deref(), Some("horse"));
        assert!(hub.is_some());
    }
}
