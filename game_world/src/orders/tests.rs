//! Tests of the order wheel, the follower order state machine and dog training.

use glam::{Vec2, Vec3};

use super::config::OrdersConfig;
use super::specialty::{DogProgress, DogSpecialty, tracker_marks};
use super::state::{
    MemberOrder, OrderWheel, SquadOrder, nearest_point, pick_attack_target, slot_for_aim,
};

fn cfg() -> OrdersConfig {
    OrdersConfig::default()
}

#[test]
fn every_order_has_its_own_slot() {
    for (i, order) in SquadOrder::ALL.iter().enumerate() {
        assert_eq!(order.slot(), i);
        assert_eq!(SquadOrder::from_slot(i), Some(*order));
        assert!(!order.label().is_empty());
    }
    assert_eq!(SquadOrder::from_slot(6), None);
    assert_eq!(SquadOrder::default(), SquadOrder::Follow);
}

#[test]
fn aim_selects_slots_clockwise_from_the_top() {
    let n = SquadOrder::ALL.len();
    assert_eq!(slot_for_aim(Vec2::new(0.0, -40.0), n), Some(0)); // up
    assert_eq!(slot_for_aim(Vec2::new(40.0, 0.0), n), Some(2)); // right (between 1 and 2)
    assert_eq!(slot_for_aim(Vec2::new(0.0, 40.0), n), Some(3)); // down
    assert_eq!(slot_for_aim(Vec2::new(-40.0, 0.0), n), Some(5)); // left (between 4 and 5)
    assert_eq!(slot_for_aim(Vec2::new(2.0, 2.0), n), None); // inside the deadzone
    assert_eq!(slot_for_aim(Vec2::new(f32::NAN, 0.0), n), None);
    assert_eq!(slot_for_aim(Vec2::new(0.0, -40.0), 0), None);
}

#[test]
fn wheel_opens_after_the_hold_and_picks_on_release() {
    let cfg = cfg();
    let mut wheel = OrderWheel::new();
    assert!(!wheel.is_open());

    // A short tap does nothing.
    assert_eq!(wheel.update(true, (0.0, 0.0), 0.1, &cfg), None);
    assert!(!wheel.is_open());
    assert_eq!(wheel.update(false, (0.0, 0.0), 0.1, &cfg), None);

    // Holding past the threshold opens it; aiming right picks the matching order.
    wheel.update(true, (0.0, 0.0), cfg.wheel_hold_seconds + 0.01, &cfg);
    assert!(wheel.is_open());
    wheel.update(true, (30.0, 0.0), 0.016, &cfg);
    assert_eq!(wheel.hovered_slot(), Some(2));
    assert_eq!(wheel.hovered_order(), Some(SquadOrder::AttackTarget));
    assert_eq!(wheel.update(false, (0.0, 0.0), 0.016, &cfg), Some(SquadOrder::AttackTarget));
    assert!(!wheel.is_open());
}

#[test]
fn wheel_without_aim_picks_nothing_and_number_keys_choose() {
    let cfg = cfg();
    let mut wheel = OrderWheel::new();
    wheel.update(true, (0.0, 0.0), 1.0, &cfg);
    assert!(wheel.is_open());
    assert_eq!(wheel.update(false, (0.0, 0.0), 0.016, &cfg), None);

    wheel.update(true, (0.0, 0.0), 1.0, &cfg);
    wheel.set_hover(Some(4));
    assert_eq!(wheel.hovered_order(), Some(SquadOrder::Retreat));
    wheel.set_hover(Some(99)); // out of range is ignored
    assert_eq!(wheel.hovered_slot(), Some(4));
    assert_eq!(wheel.update(false, (0.0, 0.0), 0.016, &cfg), Some(SquadOrder::Retreat));

    // set_hover does nothing while closed.
    wheel.set_hover(Some(1));
    assert_eq!(wheel.hovered_slot(), None);
}

#[test]
fn hold_order_keeps_the_member_spot() {
    let cfg = cfg();
    let member = Vec3::new(3.0, 0.0, 4.0);
    let mut m = MemberOrder::new();
    m.apply(SquadOrder::HoldPosition, member, Vec3::ZERO, Vec3::NEG_Z, None, None, &cfg);
    assert_eq!(m.order(), SquadOrder::HoldPosition);
    assert_eq!(m.anchor(), Some(member));
    assert_eq!(m.step(1.0, member, Vec3::ZERO, None, &cfg), None);
    assert_eq!(m.order(), SquadOrder::HoldPosition);
}

#[test]
fn attack_order_tracks_the_target_then_gives_up() {
    let cfg = cfg();
    let mut m = MemberOrder::new();
    m.apply(SquadOrder::AttackTarget, Vec3::ZERO, Vec3::ZERO, Vec3::NEG_Z, Some((7, Vec3::new(5.0, 0.0, 5.0))), None, &cfg);
    assert_eq!(m.order(), SquadOrder::AttackTarget);
    assert_eq!(m.target_id(), Some(7));
    assert_eq!(m.anchor(), Some(Vec3::new(5.0, 0.0, 5.0)));

    // The target walks: the anchor follows.
    assert_eq!(m.step(0.1, Vec3::ZERO, Vec3::ZERO, Some((7, Vec3::new(8.0, 0.0, 2.0))), &cfg), None);
    assert_eq!(m.anchor(), Some(Vec3::new(8.0, 0.0, 2.0)));

    // Target gone: back to Follow.
    assert_eq!(m.step(0.1, Vec3::ZERO, Vec3::ZERO, None, &cfg), Some(SquadOrder::Follow));
    assert_eq!(m.order(), SquadOrder::Follow);
    assert_eq!(m.anchor(), None);
}

#[test]
fn attack_order_without_target_is_follow() {
    let cfg = cfg();
    let mut m = MemberOrder::new();
    m.apply(SquadOrder::AttackTarget, Vec3::ZERO, Vec3::ZERO, Vec3::NEG_Z, None, None, &cfg);
    assert_eq!(m.order(), SquadOrder::Follow);
    assert!(!m.is_active());
}

#[test]
fn scout_and_loot_orders_time_out() {
    let cfg = cfg();
    let mut scout = MemberOrder::new();
    scout.apply(SquadOrder::ScoutAhead, Vec3::ZERO, Vec3::new(1.0, 0.0, 2.0), Vec3::NEG_Z, None, None, &cfg);
    assert_eq!(scout.order(), SquadOrder::ScoutAhead);
    assert_eq!(scout.anchor(), Some(Vec3::new(1.0, 0.0, 2.0 - cfg.scout_ahead_m)));
    assert_eq!(scout.step(cfg.scout_seconds + 0.1, Vec3::ZERO, Vec3::ZERO, None, &cfg), Some(SquadOrder::Follow));

    let mut loot = MemberOrder::new();
    loot.apply(SquadOrder::LootNearby, Vec3::ZERO, Vec3::ZERO, Vec3::NEG_Z, None, Some(Vec3::new(4.0, 0.0, 0.0)), &cfg);
    assert_eq!(loot.order(), SquadOrder::LootNearby);
    assert_eq!(loot.anchor(), Some(Vec3::new(4.0, 0.0, 0.0)));
    assert_eq!(loot.step(cfg.loot_seconds + 0.1, Vec3::ZERO, Vec3::ZERO, None, &cfg), Some(SquadOrder::Follow));

    // No loot in reach: the order is dropped at once.
    let mut empty = MemberOrder::new();
    empty.apply(SquadOrder::LootNearby, Vec3::ZERO, Vec3::ZERO, Vec3::NEG_Z, None, None, &cfg);
    assert_eq!(empty.order(), SquadOrder::Follow);
}

#[test]
fn retreat_ends_when_the_member_reaches_the_player() {
    let cfg = cfg();
    let mut m = MemberOrder::new();
    m.apply(SquadOrder::Retreat, Vec3::new(30.0, 0.0, 0.0), Vec3::ZERO, Vec3::NEG_Z, None, None, &cfg);
    assert_eq!(m.order(), SquadOrder::Retreat);
    assert_eq!(m.anchor(), Some(Vec3::ZERO));

    // Player moves: the anchor follows.
    assert_eq!(m.step(0.1, Vec3::new(20.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), None, &cfg), None);
    assert_eq!(m.anchor(), Some(Vec3::new(2.0, 0.0, 0.0)));

    // Close enough: back to Follow.
    assert_eq!(m.step(0.1, Vec3::new(3.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0), None, &cfg), Some(SquadOrder::Follow));
}

#[test]
fn nearest_point_respects_the_radius() {
    let from = Vec3::ZERO;
    let points = [Vec3::new(5.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 1.0), Vec3::new(50.0, 0.0, 0.0)];
    assert_eq!(nearest_point(from, &points, 10.0), Some(Vec3::new(2.0, 0.0, 1.0)));
    assert_eq!(nearest_point(from, &points, 1.0), None);
    assert_eq!(nearest_point(from, &[], 10.0), None);
}

#[test]
fn attack_target_is_the_best_zombie_in_front() {
    let player = Vec3::ZERO;
    let fwd = Vec3::NEG_Z;
    let zombies = [
        (1, Vec3::new(0.0, 0.0, -20.0), false), // in front, far
        (2, Vec3::new(0.0, 0.0, -5.0), false),  // in front, near: best
        (3, Vec3::new(0.0, 0.0, 5.0), false),   // behind
        (4, Vec3::new(0.0, 0.0, -3.0), true),   // dead
        (5, Vec3::new(0.0, 0.0, -60.0), false), // too far
    ];
    assert_eq!(pick_attack_target(player, fwd, &zombies, 30.0), Some((2, Vec3::new(0.0, 0.0, -5.0))));
    assert_eq!(pick_attack_target(player, fwd, &zombies, 0.0), None);
    assert_eq!(pick_attack_target(player, fwd, &[], 30.0), None);
}

#[test]
fn dog_levels_and_gains_a_specialty_at_five() {
    let cfg = cfg();
    let mut p = DogProgress::new();
    assert_eq!(p.level(), 1);
    assert_eq!(p.specialty(), DogSpecialty::None);
    assert_eq!(p.add_xp(0, 3, &cfg), None);

    // 4 levels: no specialty yet.
    let xp_for_four = cfg.dog_xp_per_level * 3;
    assert_eq!(p.add_xp(xp_for_four, 3, &cfg), None);
    assert_eq!(p.level(), 4);
    assert_eq!(p.specialty(), DogSpecialty::None);

    // Level 5 unlocks one of the three, the same for the same seed.
    let got = p.add_xp(cfg.dog_xp_per_level, 3, &cfg);
    assert_eq!(p.level(), 5);
    assert_eq!(got, Some(DogSpecialty::ALL[3 % 3]));
    assert_eq!(p.specialty(), DogSpecialty::ALL[3 % 3]);
    assert_eq!(p.add_xp(cfg.dog_xp_per_level, 3, &cfg), None); // only once

    let mut other = DogProgress::new();
    other.add_xp(cfg.dog_xp_per_level * 4, 4, &cfg);
    assert_eq!(other.specialty(), DogSpecialty::ALL[4 % 3]);
}

#[test]
fn dog_specialty_effects_come_from_the_data() {
    let cfg = cfg();
    assert_eq!(DogSpecialty::None.tracker_radius_m(&cfg), None);
    assert_eq!(DogSpecialty::Tracker.tracker_radius_m(&cfg), Some(cfg.dog_tracker_radius_m));
    assert_eq!(DogSpecialty::Guard.guard_bite_range_bonus_m(&cfg), cfg.dog_guard_range_bonus_m);
    assert_eq!(DogSpecialty::Guard.guard_bite_cooldown_factor(&cfg), cfg.dog_guard_cooldown_factor);
    assert_eq!(DogSpecialty::Guard.pack_weight_bonus(&cfg), 0.0);
    assert_eq!(DogSpecialty::Packhound.pack_weight_bonus(&cfg), cfg.dog_pack_weight_bonus);

    for s in DogSpecialty::ALL {
        assert_eq!(DogSpecialty::from_str_loose(s.label()), s);
        assert!(!s.label().is_empty());
    }
    assert_eq!(DogSpecialty::from_str_loose("nope"), DogSpecialty::None);
}

#[test]
fn dog_progress_round_trips_the_save_shape() {
    let cfg = cfg();
    let mut p = DogProgress::new();
    p.add_xp(cfg.dog_xp_per_level * 4, 0, &cfg);
    let json = p.to_json();
    let back = DogProgress::from_json(Some(&json));
    assert_eq!(p, back);
    assert_eq!(DogProgress::from_json(None), DogProgress::new());
    assert_eq!(DogProgress::from_json(Some(&serde_json::json!({"xp": 3}))).level(), 1);
}

#[test]
fn tracker_marks_only_live_zombies_in_range_nearest_first() {
    let player = Vec3::ZERO;
    let zombies = [
        (1, Vec3::new(30.0, 0.0, 0.0), false),
        (2, Vec3::new(5.0, 0.0, 0.0), false),
        (3, Vec3::new(2.0, 0.0, 0.0), true),
        (4, Vec3::new(100.0, 0.0, 0.0), false),
    ];
    let marks = tracker_marks(player, &zombies, 40.0, 8);
    assert_eq!(marks, vec![(2, Vec3::new(5.0, 0.0, 0.0)), (1, Vec3::new(30.0, 0.0, 0.0))]);
    assert_eq!(tracker_marks(player, &zombies, 40.0, 1).len(), 1);
    assert!(tracker_marks(player, &zombies, 1.0, 8).is_empty());
}

#[test]
fn orders_json_loads_and_matches_the_defaults() {
    let cfg = OrdersConfig::from_repo().expect("data/orders.json must load");
    assert_eq!(cfg, OrdersConfig::default());
    assert!(cfg.validate().is_ok());
    assert!(OrdersConfig::from_json("{\"wheelHoldSeconds\": 99}").is_err());
}
