//! Unit tests for the claim list, the clear check and saving.

use glam::Vec3;
use serde_json::json;

use super::*;

fn cfg() -> ClaimsConfig {
    ClaimsConfig::from_repo().expect("data/claims.json loads")
}

#[test]
fn claim_data_loads_and_is_sane() {
    let c = cfg();
    assert_eq!(c.max_claims, 3);
    assert!(c.claim_radius_m > 0.0);
    assert!(c.inside_radius_m > 0.0);
    assert!(c.interact_range_m > 0.0);
    assert!((0.0..24.0).contains(&c.sleep_hour));
    assert!(!c.prompts.storage.is_empty());
}

#[test]
fn adding_claims_respects_the_max_and_keeps_ids_unique() {
    let mut c = Claims::new();
    assert!(c.is_empty());
    let a = c.add(Vec3::new(1.0, 0.0, 2.0), 3).expect("first claim");
    let b = c.add(Vec3::new(10.0, 0.0, 2.0), 3).expect("second claim");
    let d = c.add(Vec3::new(20.0, 0.0, 2.0), 3).expect("third claim");
    assert_ne!(a, b);
    assert_ne!(b, d);
    assert!(c.is_full(3));
    assert_eq!(c.add(Vec3::new(30.0, 0.0, 2.0), 3), None);
    assert_eq!(c.len(), 3);
    assert!(c.remove(b));
    assert!(!c.remove(b));
    assert_eq!(c.len(), 2);
    // The next claim gets a fresh id again.
    let e = c.add(Vec3::new(30.0, 0.0, 2.0), 3).expect("room again");
    assert!(c.get(e).is_some());
}

#[test]
fn a_bad_position_is_never_claimed() {
    let mut c = Claims::new();
    assert_eq!(c.add(Vec3::new(f32::NAN, 0.0, 0.0), 3), None);
    assert!(c.is_empty());
}

#[test]
fn inside_any_and_nearest_use_the_radius() {
    let mut c = Claims::new();
    c.add(Vec3::new(100.0, 0.0, 0.0), 3).expect("claim");
    assert!(c.inside_any(Vec3::new(105.0, 0.0, 0.0), 12.0));
    assert!(!c.inside_any(Vec3::new(120.0, 0.0, 0.0), 12.0));
    assert!(c.nearest(Vec3::new(101.0, 0.0, 0.0), 5.0).is_some());
    assert!(c.nearest(Vec3::new(101.0, 0.0, 0.0), 0.5).is_none());
    // Height does not matter: a claim is a spot on the ground.
    assert!(c.inside_any(Vec3::new(100.0, 40.0, 0.0), 12.0));
}

#[test]
fn boards_are_capped_and_removable() {
    let mut c = Claims::new();
    let id = c.add(Vec3::ZERO, 3).expect("claim");
    assert!(c.add_board(id, 3));
    assert!(c.add_board(id, 3));
    assert!(c.add_board(id, 3));
    assert!(!c.add_board(id, 3));
    assert_eq!(c.get(id).map(|x| x.boards), Some(3));
    assert!(c.remove_board(id));
    assert_eq!(c.get(id).map(|x| x.boards), Some(2));
    assert!(!c.add_board(99, 3), "an unknown claim gets no board");
}

#[test]
fn claim_check_blocks_each_reason() {
    let c = cfg();
    let mut claims = Claims::new();
    assert_eq!(
        claim_check(&claims, Vec3::ZERO, false, 0, &c),
        Err(ClaimBlock::NotIndoors)
    );
    assert_eq!(
        claim_check(&claims, Vec3::ZERO, true, 2, &c),
        Err(ClaimBlock::ZombiesNear(2))
    );
    for i in 0..3 {
        assert!(claims.add(Vec3::new(i as f32 * 100.0, 0.0, 0.0), 3).is_some());
    }
    assert_eq!(
        claim_check(&claims, Vec3::new(500.0, 0.0, 0.0), true, 0, &c),
        Err(ClaimBlock::Full)
    );
    assert!(claims.remove(claims.list()[0].id));
    assert!(claims.add(Vec3::new(0.5, 0.0, 0.0), 3).is_some());
    assert_eq!(
        claim_check(&claims, Vec3::ZERO, true, 0, &c),
        Err(ClaimBlock::AlreadyClaimed)
    );
}

#[test]
fn zombies_within_counts_only_near_ones() {
    let at = Vec3::new(10.0, 0.0, 10.0);
    let spots = [
        Vec3::new(10.0, 0.0, 10.0),
        Vec3::new(15.0, 0.0, 10.0),
        Vec3::new(10.0, 3.0, 34.0),
        Vec3::new(40.0, 0.0, 10.0),
    ];
    assert_eq!(zombies_within(spots, at, 25.0), 3);
    assert_eq!(zombies_within(spots, at, 1.0), 1);
    assert_eq!(zombies_within(spots, at, 0.0), 1);
}

#[test]
fn board_rules_default_matches_breaching() {
    let breach = crate::building::breach::BreachConfig::from_repo().expect("data/breaching.json");
    let rules = BoardRules::default();
    assert_eq!(rules.board_wood, breach.board_wood);
    assert_eq!(rules.max_boards, breach.max_boards);
    assert_eq!(rules.board_seconds, breach.board_seconds);
}

#[test]
fn save_round_trip_and_damaged_values() {
    let mut a = Claims::new();
    let id = a.add(Vec3::new(4.0, 1.0, -8.0), 3).expect("claim");
    a.add_board(id, 3);
    a.add(Vec3::new(-20.0, 0.0, 3.0), 3).expect("claim");
    let saved = a.to_save();
    let mut b = Claims::new();
    b.from_save(&saved, 3);
    assert_eq!(a, b);

    // Junk and wrong types start an empty list instead of breaking the game.
    let mut c = Claims::new();
    c.from_save(&json!("junk"), 3);
    assert!(c.is_empty());
    c.from_save(&json!({ "claims": [ { "x": "bad" } ] }), 3);
    assert!(c.is_empty());

    // More claims than the max are cut down, broken positions dropped.
    let big = json!({
        "nextId": 9,
        "claims": [
            { "id": 1, "x": 0.0, "y": 0.0, "z": 0.0 },
            { "id": 2, "x": 1.0, "y": 0.0, "z": 0.0 },
            { "id": 3, "x": 2.0, "y": 0.0, "z": 0.0 },
            { "id": 4, "x": 3.0, "y": 0.0, "z": 0.0 },
            { "id": 2, "x": 0.0, "y": 0.0, "z": 0.0 }
        ]
    });
    let mut d = Claims::new();
    d.from_save(&big, 3);
    assert_eq!(d.len(), 3);
    assert_eq!(d.list()[0].id, 1);
    let mut e = Claims::new();
    e.from_save(&big, 10);
    assert_eq!(e.len(), 4, "duplicate ids and extra claims are dropped");
}

#[test]
fn outpost_beds_ignore_the_claim_cap_and_survive_a_load() {
    let mut c = Claims::new();
    for i in 0..3 {
        assert!(c.add(Vec3::new(i as f32 * 100.0, 0.0, 0.0), 3).is_some());
    }
    assert!(c.is_full(3));
    let out = c.add_outpost(Vec3::new(500.0, 0.0, 500.0)).expect("outpost ignores the cap");
    assert!(c.get(out).is_some_and(|x| x.outpost));
    assert_eq!(c.len(), 4);

    let saved = c.to_save();
    let mut back = Claims::new();
    back.from_save(&saved, 3);
    assert_eq!(back.len(), 4, "an outpost bed survives the 3-claim cap");
    assert!(back.get(out).is_some_and(|x| x.outpost));
    assert_eq!(back.list().iter().filter(|x| !x.outpost).count(), 3);
}

#[test]
fn bad_configs_are_rejected() {
    assert!(ClaimsConfig::from_json("not json").is_err());
    assert!(ClaimsConfig::from_json(r#"{ "maxClaims": 0 }"#).is_err());
    assert!(ClaimsConfig::from_json(r#"{ "claimRadiusM": -1 }"#).is_err());
    assert!(ClaimsConfig::from_json(r#"{ "insideRadiusM": 0 }"#).is_err());
    assert!(ClaimsConfig::from_json(r#"{ "interactRangeM": 0 }"#).is_err());
    assert!(ClaimsConfig::from_json(r#"{ "sleepHour": 99 }"#).is_err());
    // An empty object falls back to the shipped defaults, which are sane.
    assert!(ClaimsConfig::from_json("{}").unwrap().validate().is_ok());
}
