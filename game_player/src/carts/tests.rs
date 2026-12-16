//! Unit tests of the cart rules: follow math, hitch math and storage size.

use std::f32::consts::TAU;
use std::sync::Arc;

use game_core::items::{Inventory, ItemRegistry};
use glam::Vec2;

use super::*;

fn test_cfg() -> CartConfig {
    CartConfig::from_json(
        r#"{
            "handPullDistanceM": 2.0,
            "handMaxSpeedMps": 1000.0,
            "handWalkMul": 0.5,
            "handSlots": 10,
            "handMaxWeight": 100.0,
            "trailerHitchGapM": 0.5,
            "trailerMaxSpeedMps": 1000.0,
            "trailerYawLerp": 1000.0,
            "trailerSlots": 20,
            "trailerMaxWeight": 500.0,
            "interactRangeM": 3.0,
            "hitchRangeM": 3.5,
            "handModel": "hand_cart",
            "trailerModel": "car_trailer",
            "handId": "hand_cart",
            "trailerId": "car_trailer"
        }"#,
    )
    .expect("valid test carts json")
}

fn ore_inventory(slots: usize, max_weight: f32) -> Inventory {
    let registry = ItemRegistry::from_json(
        r#"{
            "ore":  { "name": "Ore",  "category": "material", "weight": 10.0, "maxStack": 20, "value": 1 },
            "rock": { "name": "Rock", "category": "material", "weight": 0.5,  "maxStack": 5,  "value": 1 }
        }"#,
    )
    .expect("valid test items json");
    Inventory::with_capacity_and_registry(slots, max_weight, Arc::new(registry))
}

#[test]
fn carts_hand_cart_trails_behind_the_player() {
    let cfg = test_cfg();
    // Player at (10, 10) facing yaw 0 = forward (0, -1): behind is +z.
    let player = Vec2::new(10.0, 10.0);
    let pose = pull_pose(Vec2::new(10.0, 12.0), 0.0, player, 0.0, &cfg, 0.1);
    assert!(
        (pose.pos - Vec2::new(10.0, 12.0)).length() < 0.01,
        "kept at the pull distance"
    );
    let behind = player - yaw_forward(0.0) * cfg.hand_pull_distance_m;
    assert!((behind - Vec2::new(10.0, 12.0)).length() < 0.01);
    // Facing +x (yaw -PI/2) puts the cart at -x.
    let side = pull_pose(
        Vec2::new(8.0, 10.0),
        0.0,
        player,
        -std::f32::consts::FRAC_PI_2,
        &cfg,
        0.1,
    );
    let want = player - yaw_forward(-std::f32::consts::FRAC_PI_2) * cfg.hand_pull_distance_m;
    assert!((side.pos - want).length() < 0.01);
}

#[test]
fn carts_hand_cart_never_jumps_in_one_frame() {
    let mut cfg = test_cfg();
    cfg.hand_max_speed_mps = 4.0;
    let pose = pull_pose(Vec2::ZERO, 0.0, Vec2::new(100.0, 0.0), 0.0, &cfg, 0.1);
    assert!(
        pose.pos.length() <= 0.4 + 0.001,
        "moved at most max speed * dt"
    );
}

#[test]
fn carts_trailer_sits_behind_the_car_rear() {
    let cfg = test_cfg();
    let rear = Vec2::new(3.0, -2.0);
    let car_yaw = 0.0; // forward (0, -1)
    let pose = hitch_pose(rear, 0.0, rear, car_yaw, &cfg, 0.1);
    let want = rear - yaw_forward(car_yaw) * cfg.trailer_hitch_gap_m;
    assert!((pose.pos - want).length() < 0.01);
    assert!(pose.yaw.abs() < 0.01);
}

#[test]
fn carts_yaw_eases_the_short_way_around() {
    // From just above 0 to just below 0 the long way would be almost a full turn.
    let to = -0.1 + TAU;
    let got = lerp_angle(0.1, to, 1000.0, 1.0);
    assert!(
        (wrap_pi(got) - (-0.1)).abs() < 0.001,
        "went the short way: {got}"
    );
    assert!((wrap_pi(TAU + 0.2) - wrap_pi(0.2)).abs() < 1e-5);
}

#[test]
fn carts_hand_cart_capacity_holds_a_big_ore_load() {
    let cfg = test_cfg();
    let inv = ore_inventory(cfg.hand_slots, cfg.hand_max_weight);
    let mut cart = Cart::with_inventory("hand_cart", CartKind::Hand, inv, Vec2::ZERO, 0.0, 0.0);
    // 10 kg per ore and 100 kg of room: 10 fit, the rest overflows.
    let leftover = cart.inventory.add("ore", 100);
    assert_eq!(cart.inventory.count("ore"), 10);
    assert_eq!(leftover, 90);
    assert_eq!(cart.inventory.slot_count(), cfg.hand_slots);
}

#[test]
fn carts_trailer_holds_more_than_the_hand_cart() {
    let cfg = test_cfg();
    let hand = Cart::new("hand_cart", CartKind::Hand, &cfg, Vec2::ZERO, 0.0, 0.0);
    let trailer = Cart::new("car_trailer", CartKind::Trailer, &cfg, Vec2::ZERO, 0.0, 0.0);
    assert!(trailer.inventory.slot_count() > hand.inventory.slot_count());
    assert!(trailer.inventory.max_weight() > hand.inventory.max_weight());
    assert_eq!(hand.storage_title(), "Hand cart");
    assert_eq!(trailer.storage_title(), "Car trailer");
}

#[test]
fn carts_save_round_trip_keeps_position_and_contents() {
    let cfg = test_cfg();
    let mut before = Carts::spawn(&cfg, Vec2::new(5.0, 5.0), 1.0);
    let hand = before.hand_mut().expect("a hand cart");
    hand.pos = Vec2::new(12.5, -3.5);
    hand.yaw = 1.25;
    hand.hitched_car = None;
    hand.inventory.add("wood", 7);
    let saved = to_save(&before);

    let mut after = Carts::spawn(&cfg, Vec2::new(5.0, 5.0), 1.0);
    assert!(after.trailer().is_some(), "the trailer spawns too");
    apply_save(&mut after, &saved);
    let hand = after.hand().expect("a hand cart");
    assert!((hand.pos - Vec2::new(12.5, -3.5)).length() < 0.001);
    assert!((hand.yaw - 1.25).abs() < 0.001);
    assert_eq!(hand.inventory.count("wood"), 7);
    assert_eq!(
        hand.inventory.slot_count(),
        cfg.hand_slots,
        "capacity survives the load"
    );
}

#[test]
fn carts_grabbed_flag_drives_the_walk_slowdown() {
    let cfg = test_cfg();
    let mut carts = Carts::spawn(&cfg, Vec2::ZERO, 0.0);
    assert!(!carts.hand_grabbed());
    carts.hand_mut().expect("a hand cart").grabbed = true;
    assert!(carts.hand_grabbed());
}

#[test]
fn carts_hand_grips_sit_at_the_pullers_sides() {
    let cfg = CartConfig::default();
    // Player at the origin facing yaw 0 (forward -z); the cart is caught up behind him.
    let start = Vec2::new(0.0, cfg.hand_pull_distance_m);
    let pose = pull_pose(start, 0.0, Vec2::ZERO, 0.0, &cfg, 0.1);
    let [left, right] = hand_grip_points(pose.pos, 0.0, pose.yaw, &cfg);
    let back = cfg.hand_pull_distance_m - cfg.hand_grip_forward_m;
    assert!((left - glam::Vec3::new(-cfg.hand_grip_half_width_m, cfg.hand_grip_height_m, back)).length() < 0.01);
    assert!((right - glam::Vec3::new(cfg.hand_grip_half_width_m, cfg.hand_grip_height_m, back)).length() < 0.01);
    // Walking 1 m forward drags the cart 1 m and keeps the grips at the player.
    let next = pull_pose(pose.pos, pose.yaw, Vec2::new(0.0, -1.0), 0.0, &cfg, 0.5);
    assert!((next.pos.y - (pose.pos.y - 1.0)).abs() < 0.01);
}
