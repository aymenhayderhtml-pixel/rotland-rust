use game::horses::{
    tame_tick, try_feed, HorseCoat, HorseConfig, HorseMode, TameOutcome, WildTameState,
};
use game::items::{Inventory, ItemRegistry};
use glam::Vec3;

pub(crate) fn bag_with(items: &[(&str, u32)]) -> Inventory {
    let mut bag = Inventory::new();
    for &(id, count) in items {
        let leftover = bag.add(id, count);
        assert_eq!(leftover, 0, "failed to add {count}x {id} to test bag");
    }
    bag
}

fn simulate_careful_tame(crouching: bool, cfg: &HorseConfig) -> (f32, u32, WildTameState) {
    let horse_pos = Vec3::ZERO;
    let player_pos = Vec3::new(0.0, 0.0, 2.0);
    let speed = if crouching { 2.0 } else { 4.0 };
    let mut state = WildTameState::default();
    let mut bag = bag_with(&[("apple", cfg.feeds_needed)]);
    let dt = 0.05_f32;
    let mut elapsed = 0.0_f32;
    let mut feeds_used = 0_u32;

    for _ in 0..4000 {
        if state.eat_timer <= 0.0
            && state.feed_cooldown <= 0.0
            && !state.spooked
            && try_feed(&mut state, horse_pos.distance(player_pos), &mut bag, cfg).is_ok()
        {
            feeds_used += 1;
        }
        let out = tame_tick(
            &mut state,
            horse_pos,
            player_pos,
            crouching,
            false,
            speed,
            &[],
            dt,
            cfg,
        );
        elapsed += dt;
        if out == TameOutcome::Tamed {
            return (elapsed, feeds_used, state);
        }
    }
    panic!("horse did not tame within 200 s (state={state:?})");
}

#[test]
fn horse_taming_config_matches_default_and_food_exists() {
    let from_repo = HorseConfig::from_repo().expect("data/horse.json should load");
    let def = HorseConfig::default();
    assert_eq!(from_repo, def);
    assert!(from_repo.validate().is_ok());

    let parsed = HorseConfig::from_json(r#"{"feedsNeeded": 2}"#).expect("partial json uses defaults");
    assert_eq!(parsed.feeds_needed, 2);

    let bad = HorseConfig {
        feeds_needed: 0,
        ..HorseConfig::default()
    };
    assert!(bad.validate().is_err());

    let bad_hysteresis = HorseConfig {
        trot_up_distance_m: 2.0,
        trot_down_distance_m: 3.0,
        ..HorseConfig::default()
    };
    assert!(bad_hysteresis.validate().is_err());

    let err_file = HorseConfig::from_file(std::path::Path::new("/nonexistent/horse.json"));
    assert!(err_file.is_err());

    let reg = ItemRegistry::from_repo().expect("data/items.json should load");
    for item_id in &from_repo.food_items {
        assert!(
            reg.get(item_id).is_some(),
            "horse food item '{item_id}' must exist in data/items.json"
        );
    }
}

#[test]
fn horse_taming_coats_and_modes_roundtrip() {
    assert_eq!(HorseCoat::all().len(), 4);
    let expected = [
        (HorseCoat::Bay, "horse_bay", "Bay"),
        (HorseCoat::Chestnut, "horse_chestnut", "Chestnut"),
        (HorseCoat::Black, "horse_black", "Black"),
        (HorseCoat::Dapple, "horse_dapple", "Dapple"),
    ];
    for (coat, model, label) in expected {
        assert_eq!(coat.model_name(), model);
        assert_eq!(coat.label(), label);
        assert_eq!(HorseCoat::from_str_loose(label), coat);
        assert_eq!(HorseCoat::from_str_loose(model), coat);
    }
    assert_eq!(HorseMode::default(), HorseMode::Follow);
    assert_eq!(HorseMode::Follow.label(), "Follow");
    assert_eq!(HorseMode::Stay.label(), "Stay");
    assert_eq!(HorseMode::from_str_loose("stay"), HorseMode::Stay);
    assert_eq!(HorseMode::from_str_loose("unknown"), HorseMode::Follow);
}

#[test]
fn horse_taming_crouch_and_walk_take_one_to_two_minutes() {
    let cfg = HorseConfig::default();

    let (crouch_sec, crouch_feeds, crouch_state) = simulate_careful_tame(true, &cfg);
    assert_eq!(crouch_feeds, 3);
    assert_eq!(crouch_state.trust, 100.0);
    assert!(
        (60.0..=120.0).contains(&crouch_sec),
        "crouching tame took {crouch_sec:.2}s, expected 60-120s"
    );
    assert!(
        (crouch_sec - 68.0).abs() < 0.25,
        "crouching tame took {crouch_sec:.2}s, expected ~68s"
    );

    let (walk_sec, walk_feeds, walk_state) = simulate_careful_tame(false, &cfg);
    assert_eq!(walk_feeds, 3);
    assert_eq!(walk_state.trust, 100.0);
    assert!(
        (60.0..=120.0).contains(&walk_sec),
        "walking tame took {walk_sec:.2}s, expected 60-120s"
    );
    assert!(
        (walk_sec - 89.45).abs() < 0.25,
        "walking tame took {walk_sec:.2}s, expected ~89.4s"
    );
}

#[test]
fn horse_taming_feed_guards_do_not_consume_items() {
    let cfg = HorseConfig::default();
    let mut state = WildTameState::default();
    let mut empty_bag = Inventory::new();
    assert!(try_feed(&mut state, 1.5, &mut empty_bag, &cfg).is_err());

    let mut bag = bag_with(&[("carrot", 2), ("wheat", 1)]);
    // Out of range: item must stay in bag.
    assert!(try_feed(&mut state, cfg.feed_range_m + 0.5, &mut bag, &cfg).is_err());
    assert_eq!(bag.count("carrot"), 2);
    assert_eq!(bag.count("wheat"), 1);

    // Valid feed consumes 1 carrot, starts eat timer & cooldown.
    let ate = try_feed(&mut state, 2.0, &mut bag, &cfg).expect("feed in range succeeds");
    assert_eq!(ate, "carrot");
    assert_eq!(bag.count("carrot"), 1);
    assert_eq!(state.feeds, 1);
    assert_eq!(state.trust, cfg.feed_trust_gain);
    assert_eq!(state.eat_timer, cfg.eat_seconds);
    assert_eq!(state.feed_cooldown, cfg.feed_cooldown_sec);

    // Cannot feed while eating or during cooldown.
    assert!(try_feed(&mut state, 2.0, &mut bag, &cfg).is_err());
    assert_eq!(bag.count("carrot"), 1);

    // Finish eat timer; feed_cooldown must still block feeding until it reaches 0.
    let out = tame_tick(
        &mut state,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.eat_seconds,
        &cfg,
    );
    assert_eq!(out, TameOutcome::None);
    assert_eq!(state.eat_timer, 0.0);
    assert_eq!(state.feed_cooldown, cfg.feed_cooldown_sec);
    assert!(try_feed(&mut state, 2.0, &mut bag, &cfg).is_err());

    // Finish cooldown; now second feed works.
    tame_tick(
        &mut state,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.feed_cooldown_sec,
        &cfg,
    );
    assert_eq!(state.feed_cooldown, 0.0);
    assert!(try_feed(&mut state, 2.0, &mut bag, &cfg).is_ok());
    assert_eq!(bag.count("carrot"), 0);
}

#[test]
fn horse_taming_calm_trust_caps_and_fast_walk_without_sprint_is_calm() {
    let cfg = HorseConfig::default();
    let mut state = WildTameState::default();

    // 200 seconds of crouching with 0 feeds never exceeds calm_trust_max (25).
    for _ in 0..2000 {
        let out = tame_tick(
            &mut state,
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 5.0),
            true,
            false,
            2.0,
            &[],
            0.1,
            &cfg,
        );
        assert_eq!(out, TameOutcome::None);
    }
    assert!((state.calm_trust - cfg.calm_trust_max).abs() < 1e-4);
    assert!((state.trust - cfg.calm_trust_max).abs() < 1e-4);

    // Walking at 5.5 m/s with sprinting = false does NOT scare it.
    let out = tame_tick(
        &mut state,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 3.0),
        false,
        false,
        5.5,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(out, TameOutcome::None);
    assert!(!state.spooked);
}
