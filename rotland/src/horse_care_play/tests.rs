//! Tests of the owner's horse care (R52-08, R52-10): the dealer, the E order, the whistle, the map
//! marker and the save. Each one drives the real rule functions the game calls.

use game::horse_herds::HerdStepConfig;
use game::horses::care::{CareConfig, SADDLE_ITEM};
use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
use game::economy::Wallet;
use game::Inventory;
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;

use super::*;
use crate::horse_view::HorseSim;

fn sim() -> HorseSim {
    HorseSim::new(HorseConfig::default(), HerdStepConfig::default())
}

fn horse(mode: HorseMode, at: Vec3) -> TamedHorse {
    TamedHorse {
        id: DEALER_HORSE_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: "Ash".to_string(),
        mode,
        position: at,
        yaw: 0.5,
        clip: "idle".to_string(),
        speed: 0.0,
    }
}

/// Runs `f` with the real world (seed 42) and no solids, the ground the dealer's horse lands on.
fn with_ground<R>(f: impl FnOnce(&HorseGround) -> R) -> R {
    let wgen = WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads");
    let physics = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    f(&HorseGround { wgen: &wgen, physics: &physics, ground: &ground })
}

/// A dry, open ground point with a free horse spot, found on a grid around the origin.
fn open_spot(g: &HorseGround) -> Vec3 {
    (0..40)
        .flat_map(|i| (0..40).map(move |j| Vec3::new(-300.0 + i as f32 * 15.0, 0.0, -300.0 + j as f32 * 15.0)))
        .find(|&p| purchase_spot(g.wgen, g.physics, g.ground, p).is_some())
        .expect("the world has an open spot for a horse")
}

#[test]
fn horse_care_play_prompt_names_the_next_buy() {
    let cfg = CareConfig::default();
    assert_eq!(dealer_prompt(false, false, &cfg), "[E] Horse dealer: horse $250");
    assert_eq!(dealer_prompt(true, false, &cfg), "[E] Horse dealer: saddle $40");
    assert_eq!(dealer_prompt(true, true, &cfg), "[E] Horse dealer (you have a horse and a saddle)");
}

#[test]
fn horse_care_play_buy_horse_spends_the_price_and_refuses_a_second() {
    with_ground(|g| {
        let mut s = sim();
        let mut wallet = Wallet::new(300);
        let cand = open_spot(g);
        let text = buy_dealer_horse(&mut s, &mut wallet, cand, 0.2, 3, g).expect("a horse for $250");
        assert!(text.contains("You bought"), "{text}");
        assert_eq!(wallet.dollars(), 50, "the horse costs $250");
        let h = s.tamed.as_ref().expect("the bought horse is tamed");
        assert!(h.position.with_y(0.0).distance(cand.with_y(0.0)) < 3.0, "it appears at the free spot near the player");
        assert_eq!(h.mode, HorseMode::Follow);
        assert!(!s.care.saddled, "a new horse has no saddle");
        assert_eq!(s.care.fed, CareConfig::default().fed_start);
        assert_eq!(s.care.name, h.name, "the name comes from the seed");
        let second = buy_dealer_horse(&mut s, &mut wallet, cand, 0.2, 4, g);
        assert_eq!(second.unwrap_err(), "You already have a horse.");
        assert_eq!(wallet.dollars(), 50, "a refused horse costs nothing");
    });
}

#[test]
fn horse_care_play_buy_horse_refuses_when_poor() {
    with_ground(|g| {
        let mut s = sim();
        let mut wallet = Wallet::new(100);
        let err = buy_dealer_horse(&mut s, &mut wallet, open_spot(g), 0.0, 0, g).unwrap_err();
        assert!(err.contains("A horse costs $250"), "{err}");
        assert!(s.tamed.is_none());
        assert_eq!(wallet.dollars(), 100);
    });
}

#[test]
fn horse_care_play_buy_saddle_needs_a_horse_and_one_saddle() {
    let mut s = sim();
    let mut wallet = Wallet::new(100);
    let mut bag = Inventory::default();
    assert!(buy_dealer_saddle(&s, &mut wallet, &mut bag).is_err(), "no horse, no saddle");
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    buy_dealer_saddle(&s, &mut wallet, &mut bag).expect("a saddle for $40");
    assert!(bag.has(SADDLE_ITEM, 1));
    assert_eq!(wallet.dollars(), 60);
    let again = buy_dealer_saddle(&s, &mut wallet, &mut bag).unwrap_err();
    assert_eq!(again, "You already have a saddle");
    assert_eq!(wallet.dollars(), 60);
}

#[test]
fn horse_care_play_e_rule_orders_feed_saddle_saddling_mount_toggle() {
    let cfg = CareConfig::default();
    let max = cfg.feed_max;
    // (a) food in the bag, in reach, not full: feed, even with a saddle in the bag
    assert_eq!(tamed_action(true, true, 70.0, max, true, false, false), TamedAction::Feed);
    // at fed 100 the feed is refused, so E falls through (here: the saddle)
    assert_eq!(tamed_action(true, true, max, max, true, false, false), TamedAction::Saddle);
    // (b) a saddle in the bag and no saddle on the horse: saddle
    assert_eq!(tamed_action(true, false, 70.0, max, true, false, false), TamedAction::Saddle);
    // the saddle is going on: nothing else, not even the follow/stay toggle
    assert_eq!(tamed_action(true, false, 70.0, max, false, false, true), TamedAction::Saddling);
    // saddled: mount
    assert_eq!(tamed_action(true, false, 70.0, max, false, true, false), TamedAction::Mount);
    // unsaddled, nothing in the bag: the R51 follow/stay toggle still works at fed 100
    assert_eq!(tamed_action(true, false, max, max, false, false, false), TamedAction::Toggle);
    // out of reach, food in the bag: no feed
    assert_eq!(tamed_action(false, true, 70.0, max, false, false, false), TamedAction::Toggle);
}

#[test]
fn horse_care_play_food_in_bag_counts_only_horse_food() {
    let cfg = CareConfig::default();
    let mut bag = Inventory::default();
    bag.add(SADDLE_ITEM, 1);
    assert!(!food_in_bag(&bag, &cfg), "a saddle is not food");
    bag.add("apple", 1);
    assert!(food_in_bag(&bag, &cfg));
}

#[test]
fn horse_care_play_whistle_sets_follow_then_waits_out_the_cooldown() {
    let mut s = sim();
    assert_eq!(whistle(&mut s), "You have no horse to whistle for");
    s.tamed = Some(horse(HorseMode::Stay, Vec3::ZERO));
    assert_eq!(whistle(&mut s), "Your horse comes to you");
    assert_eq!(s.tamed.as_ref().unwrap().mode, HorseMode::Follow, "a whistle while Stay sets Follow");
    s.tamed.as_mut().unwrap().mode = HorseMode::Stay;
    assert_eq!(whistle(&mut s), "Wait a moment before the next whistle");
    assert_eq!(s.tamed.as_ref().unwrap().mode, HorseMode::Stay, "a second whistle inside 8 s does nothing");
    s.tick_care(7.9, false);
    assert_eq!(whistle(&mut s), "Wait a moment before the next whistle", "still cooling at 7.9 s");
    s.tick_care(0.2, false);
    assert_eq!(whistle(&mut s), "Your horse comes to you", "ready again after 8 s");
    assert_eq!(s.tamed.as_ref().unwrap().mode, HorseMode::Follow);
}

#[test]
fn horse_care_play_map_mark_is_the_horse_position() {
    let mut s = sim();
    assert!(horse_map_mark(&s).is_none(), "no horse, no mark");
    s.tamed = Some(horse(HorseMode::Follow, Vec3::new(412.5, 3.0, -88.25)));
    let (at, yaw) = horse_map_mark(&s).expect("the owned horse has a mark");
    assert!(at.distance(Vec2::new(412.5, -88.25)) < 0.01, "the mark is the horse's x and z");
    assert_eq!(yaw, 0.5);
}

#[test]
fn horse_care_play_save_round_trip_keeps_fed_saddle_and_name() {
    let mut a = sim();
    a.tamed = Some(horse(HorseMode::Stay, Vec3::new(10.0, 1.0, -20.0)));
    a.care.fed = 42.5;
    a.care.saddled = true;
    a.care.name = "Ash".to_string();
    let value = crate::horse_save::to_extra(&a);
    let mut b = sim();
    crate::horse_save::restore(&mut b, Some(&value), &|_, _| 4.0);
    assert_eq!(b.care.fed, 42.5);
    assert!(b.care.saddled);
    assert_eq!(b.care.name, "Ash");
    assert_eq!(b.tamed.as_ref().map(|t| t.name.as_str()), Some("Ash"));
}

#[test]
fn horse_care_play_old_save_loads_fed_70_and_no_saddle() {
    // An R51 save record: no `fed` and no `saddled` field
    let old = serde_json::json!({
        "horses": [{ "id": 77, "x": 10.0, "y": 1.0, "z": -20.0, "yaw": 0.5, "name": "Ash" }],
        "tamed_wild_ids": [77]
    });
    let mut b = sim();
    crate::horse_save::restore(&mut b, Some(&old), &|_, _| 4.0);
    assert!(b.tamed.is_some(), "the old horse loads");
    assert_eq!(b.care.fed, 70.0, "an old save starts fed");
    assert!(!b.care.saddled, "an old save has no saddle");
}

#[test]
fn horse_care_play_dealer_in_front_needs_range_and_facing() {
    let place = HorseDealerPlace { position: Vec3::new(0.0, 0.0, -5.0), yaw: 0.0 };
    let places = [place.clone()];
    let facing_it = Vec3::new(0.0, 0.0, -1.0);
    let (found, dist) = dealer_in_front(&places, Vec3::ZERO, facing_it, 6.0).expect("in front and in range");
    assert_eq!(found.position, place.position);
    assert!((dist - 5.0).abs() < 1e-4);
    assert!(dealer_in_front(&places, Vec3::ZERO, Vec3::new(0.0, 0.0, 1.0), 6.0).is_none(), "behind the player");
    assert!(dealer_in_front(&places, Vec3::ZERO, facing_it, 4.0).is_none(), "out of range");
}

// R53-09: healing, the dead horse and the buy check. Names contain `horse_heal`.

#[test]
fn horse_heal_bandage_rule_refuses_full_or_empty_bag() {
    assert_eq!(heal::try_bandage(true, true), Err("The horse is not hurt."), "full health: no bandage used");
    assert_eq!(heal::try_bandage(false, false), Err("You have no bandage."));
    assert_eq!(heal::try_bandage(false, true), Ok(()));
}

#[test]
fn horse_heal_feed_allowed_when_fed_full_but_hurt() {
    let mut s = sim();
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    s.care.fed = s.care_cfg.feed_max;
    s.danger.hp = 60.0;
    let mut bag = Inventory::new();
    bag.add("apple", 2);
    let text = heal::feed(&mut s, &mut bag).expect("a hurt horse eats even when full");
    assert!(text.contains("feels better"), "{text}");
    assert_eq!(s.danger.hp, 60.0 + s.danger_cfg.feed_heal_hp, "feeding heals feedHealHp");
    assert_eq!(bag.count("apple"), 1, "one food is used");
    assert_eq!(s.care.fed, s.care_cfg.feed_max, "the fed value does not change");
}

#[test]
fn horse_heal_feed_refused_when_fed_full_and_healthy() {
    let mut s = sim();
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    s.care.fed = s.care_cfg.feed_max;
    s.danger.hp = s.danger.max;
    let mut bag = Inventory::new();
    bag.add("apple", 1);
    assert_eq!(heal::feed(&mut s, &mut bag), Err("The horse is full".to_string()));
    assert_eq!(bag.count("apple"), 1, "a refused feed uses no food");
}

#[test]
fn horse_heal_dead_horse_refuses_feed_and_bandage() {
    let mut s = sim();
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    s.danger.mood = game::horses::danger::HorseMood::Dead;
    let mut bag = Inventory::new();
    bag.add("apple", 1);
    bag.add("bandage", 1);
    assert_eq!(heal::feed(&mut s, &mut bag), Err("The horse is dead".to_string()));
    assert_eq!(heal::bandage(&mut s, &mut bag), Err("The horse is dead".to_string()));
    assert_eq!(bag.count("bandage"), 1, "nothing is used");
}

#[test]
fn horse_heal_e_order_puts_heal_first() {
    // Hurt, food in reach: feed. Hurt with only a bandage: bandage. Healthy with a bandage: no heal.
    assert_eq!(heal_action(true, true, true, true, false), Some(TamedAction::Feed));
    assert_eq!(heal_action(true, false, true, true, false), Some(TamedAction::Bandage));
    assert_eq!(heal_action(true, false, true, false, false), None, "a healthy horse is not bandaged");
    assert_eq!(heal_action(false, true, true, true, true), None, "out of reach");
    assert_eq!(tamed_action(true, false, 70.0, 100.0, true, false, false), TamedAction::Saddle, "R52 order kept");
}

#[test]
fn horse_heal_e_on_a_dead_horse_is_dead_not_mount() {
    let mut s = sim();
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    s.care.saddled = true;
    s.danger.mood = game::horses::danger::HorseMood::Dead;
    let mut bag = Inventory::new();
    let (action, toast) = tamed_e(&mut s, &mut bag, 0.5, 2.5, true);
    assert_eq!(action, TamedAction::Dead);
    assert_eq!(toast, None);
    assert_eq!(tamed_prompt_for(action, &s), "Your horse is dead");
}

#[test]
fn horse_heal_dead_body_is_not_a_horse_for_buying_or_whistling() {
    let mut s = sim();
    s.tamed = Some(horse(HorseMode::Follow, Vec3::ZERO));
    assert!(has_living_horse(&s), "a live horse counts");
    s.danger.mood = game::horses::danger::HorseMood::Dead;
    assert!(!has_living_horse(&s), "after death the player can buy a new horse");
    assert_eq!(whistle(&mut s), "The horse is dead");
    let mut wallet = Wallet::new(300);
    assert!(buy_horse_gate(&s, &mut wallet), "the dealer takes a new horse after a death");
}

/// The dealer's horse check and price, as `buy_dealer_horse` uses them (no ground needed).
fn buy_horse_gate(s: &HorseSim, wallet: &mut Wallet) -> bool {
    game::horses::care::buy_horse(wallet, has_living_horse(s), &CareConfig::default()).is_ok()
}
