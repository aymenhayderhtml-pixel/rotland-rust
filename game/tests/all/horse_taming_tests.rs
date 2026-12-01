use std::collections::HashSet;

use game::horses::{
    apply_shot_scare, follow_step, from_save, scare, tame_tick, to_save, try_feed, HorseCoat,
    HorseConfig, HorseMode, HorseRecord, HorseSaveData, TameOutcome, TamedHorse, WildTameState,
    HORSE_SAVE_ID,
};
use game::items::{Inventory, ItemRegistry};
use glam::Vec3;

fn bag_with(items: &[(&str, u32)]) -> Inventory {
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

#[test]
fn horse_taming_scares_rear_and_recover() {
    let cfg = HorseConfig::default();

    // Close sprint (<= rearRangeM) -> Spooked { rear: true }.
    let mut close = WildTameState {
        trust: 60.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut close,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: true,
            trust: 60.0 - cfg.scare_trust_loss
        }
    );
    assert!(close.spooked);

    // Sprinting beside horse for 5 s costs scareTrustLoss only once.
    for _ in 0..50 {
        let out = tame_tick(
            &mut close,
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 5.0),
            false,
            true,
            7.0,
            &[],
            0.1,
            &cfg,
        );
        assert!(matches!(out, TameOutcome::Spooked { rear: true, .. }));
    }
    assert_eq!(close.trust, 60.0 - cfg.scare_trust_loss);
    assert_eq!(close.spook_timer, cfg.flee_seconds + cfg.calm_down_sec);

    // Refuses feed while spooked; clears after timer and feeding works again.
    let mut bag = bag_with(&[("apple", 2)]);
    assert!(try_feed(&mut close, 2.0, &mut bag, &cfg).is_err());

    tame_tick(
        &mut close,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 30.0),
        false,
        false,
        0.0,
        &[],
        cfg.flee_seconds + cfg.calm_down_sec,
        &cfg,
    );
    assert!(!close.spooked);
    assert!(try_feed(&mut close, 2.0, &mut bag, &cfg).is_ok());

    // Far sprint (> rearRangeM, <= scareSprintRangeM) -> Spooked { rear: false }.
    let mut far = WildTameState {
        trust: 50.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut far,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 10.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: false,
            trust: 50.0 - cfg.scare_trust_loss
        }
    );

    // Loud noise scares; quiet noise (< loudNoiseMinRadiusM) does not.
    let mut quiet_ok = WildTameState {
        trust: 50.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut quiet_ok,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[(Vec3::new(1.0, 0.0, 0.0), cfg.loud_noise_min_radius_m - 1.0)],
        0.1,
        &cfg,
    );
    assert!(!quiet_ok.spooked);
    assert_eq!(out, TameOutcome::None);

    let out = tame_tick(
        &mut quiet_ok,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[(Vec3::new(8.0, 0.0, 0.0), cfg.loud_noise_min_radius_m)],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: false,
            trust: 50.0 - cfg.scare_trust_loss
        }
    );
}

#[test]
fn horse_taming_shot_plus_noise_same_frame_and_win_back_after_3_feeds() {
    let cfg = HorseConfig::default();

    // Shot + its own noise in the same frame costs shotTrustLoss only.
    let mut shot_state = WildTameState {
        trust: 80.0,
        ..WildTameState::default()
    };
    let shot_out = apply_shot_scare(&mut shot_state, 5.0, &cfg);
    assert_eq!(
        shot_out,
        TameOutcome::Spooked {
            rear: true,
            trust: 80.0 - cfg.shot_trust_loss
        }
    );
    let noise_out = tame_tick(
        &mut shot_state,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        false,
        0.0,
        &[(Vec3::new(0.0, 0.0, 5.0), 40.0)],
        0.016,
        &cfg,
    );
    assert_eq!(
        noise_out,
        TameOutcome::Spooked {
            rear: true,
            trust: 80.0 - cfg.shot_trust_loss
        }
    );
    assert_eq!(shot_state.trust, 80.0 - cfg.shot_trust_loss);

    // Direct scare call also caps trust at 0.
    let mut low = WildTameState {
        trust: 10.0,
        ..WildTameState::default()
    };
    assert_eq!(
        scare(&mut low, cfg.shot_trust_loss, 20.0, &cfg),
        TameOutcome::Spooked {
            rear: false,
            trust: 0.0
        }
    );

    // A horse scared after 3 feeds can still be tamed with more food.
    let mut almost = WildTameState {
        trust: 90.0,
        feeds: 3,
        calm_trust: cfg.calm_trust_max,
        ..WildTameState::default()
    };
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(almost.trust, 90.0 - cfg.scare_trust_loss); // 65.0

    // Wait out spook timer.
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.flee_seconds + cfg.calm_down_sec,
        &cfg,
    );
    assert!(!almost.spooked);

    let mut bag = bag_with(&[("wheat", 2)]);
    // Feed #4: 65 -> 90, wait eat+cooldown, feed #5: 90 -> 100.
    assert!(try_feed(&mut almost, 2.0, &mut bag, &cfg).is_ok());
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.eat_seconds + cfg.feed_cooldown_sec,
        &cfg,
    );
    assert!(try_feed(&mut almost, 2.0, &mut bag, &cfg).is_ok());
    assert_eq!(almost.feeds, 5);
    assert_eq!(almost.trust, 100.0);

    // Must still eat first, then become Tamed once eat_timer hits 0.
    let eating = tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 2.0),
        true,
        false,
        0.0,
        &[],
        1.0,
        &cfg,
    );
    assert_eq!(eating, TameOutcome::Eating);

    let tamed = tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 2.0),
        true,
        false,
        0.0,
        &[],
        cfg.eat_seconds,
        &cfg,
    );
    assert_eq!(tamed, TameOutcome::Tamed);
}

#[test]
fn horse_taming_follow_stay_and_behind_view_teleport() {
    let cfg = HorseConfig::default();
    let player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z; // facing -Z; behind is +Z
    let always_free = |p: Vec3| Some(p);

    let mut horse = TamedHorse {
        id: 1,
        wild_uid: Some(42),
        coat: HorseCoat::Chestnut,
        name: "Roach".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(0.0, 0.0, 25.0),
        yaw: 0.0,
        clip: "gallop".to_string(),
        speed: 9.0,
    };

    // Stay: velocity 0 and idle clip.
    let stay_vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
    assert_eq!(stay_vel, Vec3::ZERO);
    assert_eq!(horse.clip, "idle");
    assert_eq!(horse.speed, 0.0);

    // Follow: catches up with gallop, then trot, walk, and idle.
    horse.mode = HorseMode::Follow;
    let mut saw_gallop = false;
    let mut saw_trot = false;
    let mut saw_walk = false;
    for _ in 0..200 {
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        match horse.clip.as_str() {
            "gallop" => {
                saw_gallop = true;
                assert!((horse.speed - cfg.gallop_speed_mps).abs() < 1e-4);
            }
            "trot" => {
                saw_trot = true;
                assert!((horse.speed - cfg.trot_speed_mps).abs() < 1e-4);
            }
            "walk" => {
                saw_walk = true;
                assert!((horse.speed - cfg.walk_speed_mps).abs() < 1e-4);
            }
            "idle" => break,
            other => panic!("unexpected follow clip: {other}"),
        }
        horse.position += vel * 0.05;
    }
    assert!(saw_gallop && saw_trot && saw_walk);
    assert_eq!(horse.clip, "idle");

    // Standing directly on the player is handled without NaN.
    let mut overlap = horse.clone();
    overlap.position = player_pos;
    let overlap_vel = follow_step(&mut overlap, player_pos, camera_fwd, &always_free, &cfg);
    assert!(overlap_vel.is_finite());

    // Teleport c1: in-view horse NEVER teleports, even past teleportDistanceM.
    let front_pos = Vec3::new(0.0, 0.0, -(cfg.teleport_distance_m + 15.0));
    horse.position = front_pos;
    let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
    assert_eq!(horse.position, front_pos);
    assert_eq!(horse.clip, "gallop");
    assert!((vel.length() - cfg.gallop_speed_mps).abs() < 1e-4);

    // Teleport c2: if free_spot returns None, nothing moves.
    let far_behind = Vec3::new(0.0, 0.0, cfg.teleport_distance_m + 15.0);
    horse.position = far_behind;
    let none_spot = |_: Vec3| None;
    let tp_none_vel = follow_step(&mut horse, player_pos, camera_fwd, &none_spot, &cfg);
    assert_eq!(tp_none_vel, Vec3::ZERO);
    assert_eq!(horse.position, far_behind);

    // Teleport c3: if free_spot returns a point that IS in view, reject it (nothing moves).
    let bad_in_view = |_: Vec3| Some(Vec3::new(0.0, 3.0, -5.0));
    let tp_bad_vel = follow_step(&mut horse, player_pos, camera_fwd, &bad_in_view, &cfg);
    assert_eq!(tp_bad_vel, Vec3::ZERO);
    assert_eq!(horse.position, far_behind);

    // Teleport c4: if free_spot returns an out-of-view point with custom height, land on that exact point.
    let custom_ground = |cand: Vec3| Some(Vec3::new(cand.x + 1.0, 12.5, cand.z));
    let tp_ok_vel = follow_step(&mut horse, player_pos, camera_fwd, &custom_ground, &cfg);
    assert_eq!(tp_ok_vel, Vec3::ZERO);
    assert_eq!(horse.clip, "idle");
    assert_eq!(
        horse.position,
        Vec3::new(1.0, 12.5, cfg.teleport_behind_m)
    );
}

#[test]
fn horse_taming_save_roundtrip_and_missing_or_garbage() {
    assert_eq!(HORSE_SAVE_ID, "horses");

    let horses = vec![TamedHorse {
        id: 7,
        wild_uid: Some(9001),
        coat: HorseCoat::Dapple,
        name: "Cloud".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(12.5, 1.0, -44.25),
        yaw: -1.2,
        clip: "idle".to_string(),
        speed: 0.0,
    }];
    let tamed_ids = vec![9001, 9002];

    let json = to_save(&horses, &tamed_ids);
    let loaded: HorseSaveData = from_save(&json);
    assert_eq!(loaded.horses.len(), 1);
    assert_eq!(loaded.tamed_wild_ids, tamed_ids);

    let expected_rec = HorseRecord::from_horse(&horses[0]);
    assert_eq!(loaded.horses[0], expected_rec);
    assert_eq!(loaded.horses[0].to_horse(), horses[0]);

    let uid_set: HashSet<u64> = loaded.tamed_wild_ids.into_iter().collect();
    assert!(uid_set.contains(&9001));

    // Missing / old save / garbage returns empty list safely.
    for bad in [
        serde_json::Value::Null,
        serde_json::json!({}),
        serde_json::json!("garbage"),
        serde_json::json!({"horses": "not_an_array", "tamed_wild_ids": "bad"}),
    ] {
        let empty = from_save(&bad);
        assert!(empty.horses.is_empty());
        assert!(empty.tamed_wild_ids.is_empty());
    }

    // Partial/loose case records still parse cleanly and skip garbage items.
    let partial = serde_json::json!({
        "horses": [
            42,
            {"id": 3, "coat": "dapple", "mode": "stay", "x": 5.0, "z": -3.0}
        ],
        "tamed_wild_ids": [10, "oops", 20]
    });
    let recovered = from_save(&partial);
    assert_eq!(recovered.horses.len(), 1);
    assert_eq!(recovered.horses[0].coat, HorseCoat::Dapple);
    assert_eq!(recovered.horses[0].mode, HorseMode::Stay);
    assert_eq!(recovered.horses[0].x, 5.0);
    assert_eq!(recovered.tamed_wild_ids, vec![10, 20]);
}

fn sim_follow_run(
    player_speed: f32,
    seconds: f32,
    cfg: &HorseConfig,
) -> (usize, usize, f32, f32) {
    let dt = 1.0_f32 / 60.0;
    let steps = (seconds / dt).round() as usize;
    let mut player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z;
    let always_free = |p: Vec3| Some(p);
    let mut horse = TamedHorse {
        id: 1,
        wild_uid: Some(1),
        coat: HorseCoat::Bay,
        name: "Spirit".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    };

    let mut last_clip = horse.clip.clone();
    let mut segment_sec = 0.0_f32;
    let mut min_gait_sec = f32::MAX;
    let mut total_changes = 0_usize;
    let mut changes_after_5s = 0_usize;
    let mut max_dist = 0.0_f32;
    let mut started_moving = false;

    for i in 0..steps {
        let t = (i as f32) * dt;
        player_pos += camera_fwd * (player_speed * dt);
        let prev_pos = horse.position;
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, cfg);
        assert!(
            horse.position.distance(prev_pos) < 10.0,
            "unexpected teleport at t={t:.2}"
        );
        horse.position += vel * dt;
        max_dist = max_dist.max(horse.position.distance(player_pos));

        if horse.clip != last_clip {
            if started_moving {
                min_gait_sec = min_gait_sec.min(segment_sec);
            }
            total_changes += 1;
            if t >= 5.0 {
                changes_after_5s += 1;
            }
            last_clip = horse.clip.clone();
            segment_sec = 0.0;
            if horse.clip != "idle" {
                started_moving = true;
            }
        }
        segment_sec += dt;
    }
    if started_moving {
        min_gait_sec = min_gait_sec.min(segment_sec);
    }
    (total_changes, changes_after_5s, min_gait_sec, max_dist)
}

#[test]
fn horse_taming_follow_camera_orbit_does_not_move_idle_horse() {
    let cfg = HorseConfig::default();
    let player_pos = Vec3::ZERO;
    let always_free = |p: Vec3| Some(p);
    let dt = 1.0_f32 / 60.0;
    let steps = 300; // 5 s

    for start_pos in [
        Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(0.0, 0.0, 5.0),
    ] {
        let mut horse = TamedHorse {
            id: 1,
            wild_uid: Some(1),
            coat: HorseCoat::Bay,
            name: "Spirit".to_string(),
            mode: HorseMode::Follow,
            position: start_pos,
            yaw: 0.0,
            clip: "idle".to_string(),
            speed: 0.0,
        };
        for i in 0..steps {
            let angle = std::f32::consts::TAU * (i as f32) / (steps as f32);
            let cam_fwd = Vec3::new(-angle.sin(), 0.0, -angle.cos());
            let vel = follow_step(&mut horse, player_pos, cam_fwd, &always_free, &cfg);
            assert_eq!(vel, Vec3::ZERO, "horse moved when camera turned at step {i}");
            assert_eq!(horse.position, start_pos);
            assert_eq!(horse.clip, "idle");
            let _ = dt;
        }
    }
}

#[test]
fn horse_taming_follow_gaits_have_no_flicker_and_stop_stays_idle() {
    let cfg = HorseConfig::default();

    let (total_4, after5_4, min_4, max_dist_4) = sim_follow_run(4.0, 30.0, &cfg);
    assert_eq!(total_4, 2);
    assert_eq!(after5_4, 0);
    assert!(after5_4 <= 2);
    assert!(
        (2.40..=2.60).contains(&min_4),
        "4.0 m/s min gait {min_4:.3}s"
    );
    assert!(max_dist_4 < cfg.teleport_distance_m);

    let (total_7, _, min_7, max_dist_7) = sim_follow_run(7.0, 30.0, &cfg);
    assert_eq!(total_7, 11);
    assert!(
        (1.0..=1.25).contains(&min_7),
        "7.0 m/s min gait {min_7:.3}s"
    );
    assert!(max_dist_7 < cfg.teleport_distance_m);

    let (total_2, _, min_2, max_dist_2) = sim_follow_run(2.0, 30.0, &cfg);
    assert_eq!(total_2, 3);
    assert!(
        (2.80..=3.10).contains(&min_2),
        "2.0 m/s min gait {min_2:.3}s"
    );
    assert!(max_dist_2 < cfg.teleport_distance_m);

    // Player moves at 7.0 m/s for 10 s, then stops for 15 s: horse catches up, stops, and stays idle.
    let dt = 1.0_f32 / 60.0;
    let mut player_pos = Vec3::ZERO;
    let camera_fwd = Vec3::NEG_Z;
    let always_free = |p: Vec3| Some(p);
    let mut horse = TamedHorse {
        id: 2,
        wild_uid: Some(2),
        coat: HorseCoat::Black,
        name: "Shadow".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(0.0, 0.0, cfg.follow_distance_m),
        yaw: 0.0,
        clip: "idle".to_string(),
        speed: 0.0,
    };
    for _ in 0..600 {
        player_pos += camera_fwd * (7.0 * dt);
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        horse.position += vel * dt;
    }
    let mut idle_at = None;
    for step in 0..900 {
        let vel = follow_step(&mut horse, player_pos, camera_fwd, &always_free, &cfg);
        horse.position += vel * dt;
        if horse.clip == "idle" {
            if idle_at.is_none() {
                idle_at = Some(step);
            }
            assert_eq!(vel, Vec3::ZERO);
        } else {
            assert!(idle_at.is_none(), "horse left idle after stopping at step {step}");
        }
    }
    assert!(idle_at.is_some(), "horse never stopped after player stopped");
}
