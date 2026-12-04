//! Unit tests for the R59-05 pen wiring rules in `frame_pens.rs` (pure helpers only).

use game::horses::HorseMode;
use game::DogMode;
use glam::Vec3;

use super::{dog_pen_mode, horse_pen_mode, horse_walk_step, pen_walk_yaw};
use game::pens::pen_heal;

#[test]
fn pen_wiring_attack_with_dog_in_camp_sends_it_to_kennel() {
    assert_eq!(dog_pen_mode(true, true, DogMode::Follow), Some(DogMode::Kennel));
    assert_eq!(dog_pen_mode(true, true, DogMode::Stay), Some(DogMode::Kennel));
}

#[test]
fn pen_wiring_dog_outside_camp_is_unchanged_during_attack() {
    assert_eq!(dog_pen_mode(true, false, DogMode::Follow), None);
    assert_eq!(dog_pen_mode(true, false, DogMode::Home), None);
}

#[test]
fn pen_wiring_attack_end_sends_kennel_dog_back_to_follow() {
    assert_eq!(dog_pen_mode(false, true, DogMode::Kennel), Some(DogMode::Follow));
    assert_eq!(dog_pen_mode(false, false, DogMode::Kennel), Some(DogMode::Follow));
    assert_eq!(dog_pen_mode(false, true, DogMode::Follow), None);
    assert_eq!(dog_pen_mode(false, true, DogMode::Stay), None);
}

#[test]
fn pen_wiring_dog_already_in_kennel_is_not_reset() {
    assert_eq!(dog_pen_mode(true, true, DogMode::Kennel), None);
}

#[test]
fn pen_wiring_horse_in_camp_stands_still_during_attack() {
    assert_eq!(horse_pen_mode(true, true, false, false, HorseMode::Follow), Some(HorseMode::Stay));
    assert_eq!(horse_pen_mode(true, true, true, false, HorseMode::Follow), Some(HorseMode::Stay));
    assert_eq!(horse_pen_mode(true, true, true, false, HorseMode::Stay), None);
}

#[test]
fn pen_wiring_horse_outside_camp_is_unchanged() {
    assert_eq!(horse_pen_mode(true, false, false, false, HorseMode::Follow), None);
}

#[test]
fn pen_wiring_ridden_horse_is_never_changed() {
    assert_eq!(horse_pen_mode(true, true, false, true, HorseMode::Follow), None);
    assert_eq!(horse_pen_mode(false, true, true, true, HorseMode::Stay), None);
}

#[test]
fn pen_wiring_horse_in_stable_follows_again_after_attack() {
    assert_eq!(horse_pen_mode(false, true, true, false, HorseMode::Stay), Some(HorseMode::Follow));
    assert_eq!(horse_pen_mode(false, true, false, false, HorseMode::Stay), None);
}

#[test]
fn pen_wiring_walk_step_moves_at_speed_and_stops_on_target() {
    let from = Vec3::new(0.0, 1.0, 0.0);
    let to = Vec3::new(0.0, 2.0, -10.0);
    let one = horse_walk_step(from, to, 2.0, 1.0);
    assert!((one.z + 2.0).abs() < 1e-5, "moved 2 m in 1 s, got {one:?}");
    assert_eq!(one.y, 2.0, "height follows the target");
    let far = horse_walk_step(from, to, 100.0, 1.0);
    assert!((far.z + 10.0).abs() < 1e-5 && far.x.abs() < 1e-5, "stops on the target, got {far:?}");
    assert_eq!(horse_walk_step(to, to, 2.0, 1.0).z, to.z);
}

#[test]
fn pen_wiring_walk_yaw_faces_direction() {
    // Forward is (-sin yaw, -cos yaw): yaw 0 faces -Z, yaw -PI/2 faces +X (game convention).
    assert!(pen_walk_yaw(0.0, -1.0).abs() < 1e-5);
    assert!((pen_walk_yaw(1.0, 0.0) + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
}

#[test]
fn pen_wiring_heal_caps_at_max_and_skips_dead() {
    assert_eq!(pen_heal(10.0, 20.0, 4.0, 1.0), 14.0);
    assert_eq!(pen_heal(19.0, 20.0, 4.0, 1.0), 20.0);
    assert_eq!(pen_heal(0.0, 20.0, 4.0, 1.0), 0.0);
    assert_eq!(pen_heal(10.0, 20.0, 4.0, -1.0), 10.0);
}
