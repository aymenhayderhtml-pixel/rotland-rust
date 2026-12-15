//! Storage screens (R61-08): the car trunk, the horse's saddlebags and the boat hold share the trunk
//! screen. This file picks the store for an open key, the E prompt text, the close rule and the
//! `--storage` test demo. The rules are pure; the glue is small.

mod demo;
mod rules;

pub use demo::{apply_storage_demo, list_label};
#[allow(unused_imports)]
pub use demo::demo_car_spot;
pub use rules::{
    close_facts, open_prompt, open_screen, should_close, store_mut, store_ref,
};
#[allow(unused_imports)]
pub use rules::{CLOSE_DIST_M, StorageFacts};

#[cfg(test)]
mod tests {
    use super::demo::DEMO_ITEMS;
    use super::*;
    use game::Inventory;
    use crate::horse_view::HorseSim;
    use crate::trunk_play;
    use game::ItemRegistry;
    use game::horse_herds::HerdStepConfig;
    use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
    use game::storage::StorageTarget;
    use glam::{Vec2, Vec3};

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
        assert_eq!(open_prompt(&StorageTarget::Cart("hand_cart".into())), "[E] Open cart");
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
        let facts = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, Some(&sim), None, None, None);
        assert!(facts.horse_saddled && facts.horse_stopped);
        assert!((facts.player_dist_m - 2.0).abs() < 1e-4);
        sim.tamed = Some(near_horse(5.0, 2.0));
        let fast = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, Some(&sim), None, None, None);
        assert!(!fast.horse_stopped);
        let none = close_facts(&StorageTarget::Horse, Vec3::ZERO, false, None, None, None, None, None);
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
            let store = store_mut(&StorageTarget::Horse, None, Some(&mut sim), None, None, None).expect("horse bags");
            assert!(trunk_play::apply_storage_action(&put, store, &mut bag, &items).is_some());
        }
        assert_eq!(sim.bags.count("bandage"), 2);
        assert_eq!(bag.count("bandage"), 1);
        let take = crate::hub_ui::HubAction::TrunkMove { from_trunk: true, slot: 0, count: 0 };
        {
            let store = store_mut(&StorageTarget::Horse, None, Some(&mut sim), None, None, None).expect("horse bags");
            trunk_play::apply_storage_action(&take, store, &mut bag, &items);
        }
        assert_eq!(bag.count("bandage"), 3);
        assert!(store_mut(&StorageTarget::Boat("motor".into()), None, None, None, None, None).is_none());
    }

    #[test]
    fn storage_look_list_label_per_target() {
        assert_eq!(list_label(None), "In the trunk");
        assert_eq!(list_label(Some(&StorageTarget::Car("car_1".into()))), "In the trunk");
        assert_eq!(list_label(Some(&StorageTarget::Horse)), "In the saddlebags");
        assert_eq!(list_label(Some(&StorageTarget::Boat("motor".into()))), "In the boat hold");
        assert_eq!(list_label(Some(&StorageTarget::Cart("hand_cart".into()))), "In the cart");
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
        assert!(store_ref(&StorageTarget::Car("car_1".into()), None, None, None, None, None).is_none());
        let mut open = None;
        let mut hub = None;
        open_screen("horse".to_string(), &mut open, &mut hub);
        assert_eq!(open.as_deref(), Some("horse"));
        assert!(hub.is_some());
    }
}
