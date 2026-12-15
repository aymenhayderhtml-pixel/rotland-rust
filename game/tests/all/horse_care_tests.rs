//! R52-06: horse care rules (feeding, saddle, whistle cooldown, names, price) and the save fields.

use game::economy::Wallet;
use game::horses::care::{
    CareConfig, HorseCare, buy_horse, is_hungry, pick_name, try_feed, try_saddle, tick_fed,
    whistle_ready,
};
use game::horses::{HorseCoat, HorseMode, TamedHorse, from_save, to_save, to_save_with_care};
use game::items::Inventory;
use glam::Vec3;

fn bag_with(items: &[(&str, u32)]) -> Inventory {
    let mut bag = Inventory::with_capacity(10, 20.0);
    for (id, n) in items {
        bag.add(id, *n);
    }
    bag
}

fn care(fed: f32) -> HorseCare {
    HorseCare {
        fed,
        saddled: false,
        barded: false,
        name: "Ash".to_string(),
    }
}

#[test]
fn horse_care_json_matches_the_defaults() {
    let from_file = CareConfig::from_repo().expect("data/horse_care.json loads");
    assert_eq!(from_file, CareConfig::default());
}

#[test]
fn horse_care_tick_fed_idle_30s_from_70_gives_69() {
    let cfg = CareConfig::default();
    let mut c = care(70.0);
    for _ in 0..30 {
        tick_fed(&mut c, 1.0, false, &cfg);
    }
    assert!((c.fed - 69.0).abs() < 0.01, "fed was {}", c.fed);
}

#[test]
fn horse_care_gallop_drains_5_more_than_idle_over_10s() {
    let cfg = CareConfig::default();
    let (mut idle, mut gallop) = (care(70.0), care(70.0));
    for _ in 0..10 {
        tick_fed(&mut idle, 1.0, false, &cfg);
        tick_fed(&mut gallop, 1.0, true, &cfg);
    }
    assert!(
        ((idle.fed - gallop.fed) - 5.0).abs() < 0.01,
        "idle {} gallop {}",
        idle.fed,
        gallop.fed
    );
}

#[test]
fn horse_care_tick_fed_never_goes_below_zero() {
    let cfg = CareConfig::default();
    let mut c = care(0.5);
    tick_fed(&mut c, 100.0, true, &cfg);
    assert_eq!(c.fed, 0.0);
}

#[test]
fn horse_care_apple_at_70_gives_95_and_uses_one_apple() {
    let cfg = CareConfig::default();
    let mut c = care(70.0);
    let mut bag = bag_with(&[("apple", 2)]);
    let text = try_feed(&mut c, &mut bag, &cfg).expect("an apple feeds the horse");
    assert_eq!(c.fed, 95.0);
    assert_eq!(bag.count("apple"), 1);
    assert_eq!(text, "The horse eats an apple (fed 95)");
}

#[test]
fn horse_care_carrot_at_90_clamps_to_100() {
    let cfg = CareConfig::default();
    let mut c = care(90.0);
    let mut bag = bag_with(&[("carrot", 1)]);
    try_feed(&mut c, &mut bag, &cfg).expect("a carrot feeds the horse");
    assert_eq!(c.fed, 100.0);
    assert_eq!(bag.count("carrot"), 0);
}

#[test]
fn horse_care_full_horse_refuses_and_keeps_the_food() {
    let cfg = CareConfig::default();
    let mut c = care(100.0);
    let mut bag = bag_with(&[("apple", 1)]);
    let err = try_feed(&mut c, &mut bag, &cfg).unwrap_err();
    assert_eq!(err, "The horse is full");
    assert_eq!(bag.count("apple"), 1, "the food is not used up");
}

#[test]
fn horse_care_no_food_is_refused() {
    let cfg = CareConfig::default();
    let mut c = care(40.0);
    let mut bag = bag_with(&[("bandage", 3)]);
    assert_eq!(try_feed(&mut c, &mut bag, &cfg).unwrap_err(), "You have no food");
    assert_eq!(c.fed, 40.0);
}

#[test]
fn horse_care_saddle_once_then_refused() {
    let mut c = care(70.0);
    let mut bag = bag_with(&[("saddle", 1)]);
    assert!(try_saddle(&mut c, &mut bag).is_ok());
    assert!(c.saddled);
    assert_eq!(bag.count("saddle"), 0, "one saddle is used");
    assert_eq!(try_saddle(&mut c, &mut bag).unwrap_err(), "Already saddled");
}

#[test]
fn horse_care_no_saddle_item_is_refused() {
    let mut c = care(70.0);
    let mut bag = bag_with(&[("apple", 1)]);
    assert_eq!(try_saddle(&mut c, &mut bag).unwrap_err(), "You need a saddle");
    assert!(!c.saddled);
}

#[test]
fn horse_care_whistle_ready_only_at_zero_cooldown() {
    let cfg = CareConfig::default();
    assert!(whistle_ready(0.0));
    assert!(!whistle_ready(0.1));
    assert!(!whistle_ready(cfg.whistle_cooldown_sec));
}

#[test]
fn horse_care_pick_name_is_stable_and_uses_all_eight() {
    let cfg = CareConfig::default();
    assert_eq!(pick_name(1, &cfg), pick_name(1, &cfg));
    let mut names: Vec<String> = (0..8).map(|seed| pick_name(seed, &cfg)).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 8, "eight seeds give eight names");
    for n in &cfg.names {
        assert!(names.contains(n), "{n} is never picked");
    }
}

#[test]
fn horse_care_buy_needs_250_and_only_one_horse() {
    let cfg = CareConfig::default();
    let mut poor = Wallet::new(249);
    assert_eq!(
        buy_horse(&mut poor, false, &cfg).unwrap_err(),
        "A horse costs $250. You have $249."
    );
    assert_eq!(poor.dollars(), 249);

    let mut rich = Wallet::new(250);
    assert!(buy_horse(&mut rich, false, &cfg).is_ok());
    assert_eq!(rich.dollars(), 0);

    let mut richer = Wallet::new(1000);
    assert_eq!(
        buy_horse(&mut richer, true, &cfg).unwrap_err(),
        "You already have a horse."
    );
    assert_eq!(richer.dollars(), 1000);
}

#[test]
fn horse_care_hungry_below_30() {
    let cfg = CareConfig::default();
    assert!(is_hungry(&care(29.9), &cfg));
    assert!(!is_hungry(&care(30.0), &cfg));
}

fn horse() -> TamedHorse {
    TamedHorse {
        id: 9,
        wild_uid: Some(109),
        coat: HorseCoat::Bay,
        name: "Ash".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(1.0, 2.0, 3.0),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    }
}

#[test]
fn horse_care_old_r51_record_loads_fed_and_not_saddled() {
    // The R51 record shape: no `fed` and no `saddled` key.
    let r51 = serde_json::json!({
        "horses": [{
            "id": 9, "wild_uid": 109, "coat": "bay", "name": "Ash", "mode": "follow",
            "x": 1.0, "y": 2.0, "z": 3.0, "yaw": 0.0
        }],
        "tamed_wild_ids": [109]
    });
    let loaded = from_save(&r51);
    assert_eq!(loaded.horses.len(), 1);
    assert_eq!(loaded.horses[0].fed, 70.0);
    assert!(!loaded.horses[0].saddled);
    assert_eq!(loaded.care.fed, 70.0);
    assert!(!loaded.care.saddled);
    assert_eq!(loaded.care.name, "Ash");
}

#[test]
fn horse_care_round_trip_keeps_fed_and_saddle() {
    let state = HorseCare {
        fed: 42.5,
        saddled: true,
        barded: true,
        name: "Ash".to_string(),
    };
    let json = to_save_with_care(&[horse()], &[109], &state);
    let loaded = from_save(&json);
    assert_eq!(loaded.care.fed, 42.5);
    assert!(loaded.care.saddled);
    assert!(loaded.care.barded);
    assert_eq!(loaded.horses[0].fed, 42.5);
    assert!(loaded.horses[0].saddled);
    assert!(loaded.horses[0].barded);
}

#[test]
fn horse_care_plain_save_has_the_default_care() {
    let loaded = from_save(&to_save(&[horse()], &[109]));
    assert_eq!(loaded.care.fed, HorseCare::default().fed);
    assert!(!loaded.care.saddled);
}
