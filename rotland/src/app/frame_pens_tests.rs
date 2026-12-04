//! Unit tests for the R59-05 pen wiring rules in `frame_pens.rs` (pure helpers only).

use game::horses::HorseMode;
use game::DogMode;
use glam::Vec3;

use super::{dog_pen_step, horse_pen_step, horse_walk_step, pen_walk_yaw};
use game::pens::pen_heal;

#[test]
fn pen_wiring_attack_with_dog_in_camp_sends_it_to_kennel() {
    assert_eq!(dog_pen_step(true, true, DogMode::Follow, None), (Some(DogMode::Kennel), Some(DogMode::Follow)));
    assert_eq!(dog_pen_step(true, true, DogMode::Stay, None), (Some(DogMode::Kennel), Some(DogMode::Stay)));
}

#[test]
fn pen_wiring_dog_outside_camp_is_unchanged_during_attack() {
    assert_eq!(dog_pen_step(true, false, DogMode::Follow, None), (None, None));
    assert_eq!(dog_pen_step(true, false, DogMode::Home, None), (None, None));
}

#[test]
fn pen_wiring_dog_already_in_kennel_is_not_reset() {
    assert_eq!(dog_pen_step(true, true, DogMode::Kennel, None), (None, Some(DogMode::Follow)));
}

#[test]
fn pen_restore_dog_with_no_memory_in_kennel_goes_to_follow() {
    // Loaded from a save in Kennel mode, no attack: the old behaviour stays.
    assert_eq!(dog_pen_step(false, true, DogMode::Kennel, None), (Some(DogMode::Follow), None));
    assert_eq!(dog_pen_step(false, false, DogMode::Kennel, None), (Some(DogMode::Follow), None));
    assert_eq!(dog_pen_step(false, true, DogMode::Follow, None), (None, None));
}

#[test]
fn pen_restore_dog_returns_to_its_old_mode() {
    assert_eq!(dog_pen_step(false, true, DogMode::Kennel, Some(DogMode::Home)), (Some(DogMode::Home), None));
    assert_eq!(dog_pen_step(false, true, DogMode::Kennel, Some(DogMode::Stay)), (Some(DogMode::Stay), None));
    assert_eq!(dog_pen_step(false, true, DogMode::Kennel, Some(DogMode::Follow)), (Some(DogMode::Follow), None));
}

#[test]
fn pen_restore_dog_order_changed_during_attack_is_kept() {
    // The owner set Stay during the attack: the end of the attack must not override it.
    assert_eq!(dog_pen_step(false, true, DogMode::Stay, Some(DogMode::Follow)), (None, None));
    assert_eq!(dog_pen_step(true, true, DogMode::Stay, Some(DogMode::Follow)), (None, Some(DogMode::Follow)));
}

#[test]
fn pen_restore_dog_is_sent_once_not_every_frame() {
    let (set, memory) = dog_pen_step(true, true, DogMode::Follow, None);
    assert_eq!(set, Some(DogMode::Kennel));
    // Next frame the dog is in Kennel and the memory is set: nothing to do.
    assert_eq!(dog_pen_step(true, true, DogMode::Kennel, memory), (None, memory));
}

#[test]
fn pen_wiring_horse_in_camp_stands_still_during_attack() {
    assert_eq!(horse_pen_step(true, true, HorseMode::Follow, false, None), (Some(HorseMode::Stay), Some(HorseMode::Follow)));
    assert_eq!(horse_pen_step(true, true, HorseMode::Stay, false, None), (None, Some(HorseMode::Stay)));
}

#[test]
fn pen_wiring_horse_outside_camp_is_unchanged() {
    assert_eq!(horse_pen_step(true, false, HorseMode::Follow, false, None), (None, None));
}

#[test]
fn pen_wiring_ridden_horse_is_never_changed() {
    assert_eq!(horse_pen_step(true, true, HorseMode::Follow, true, None), (None, None));
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, true, Some(HorseMode::Follow)), (None, Some(HorseMode::Follow)));
}

#[test]
fn pen_restore_horse_on_stay_by_day_is_not_changed() {
    // Bug fixed (R59-10): a horse the owner set to Stay in the stable stays on Stay.
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, false, None), (None, None));
    assert_eq!(horse_pen_step(false, true, HorseMode::Follow, false, None), (None, None));
}

#[test]
fn pen_restore_horse_returns_to_its_old_mode() {
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, false, Some(HorseMode::Follow)), (Some(HorseMode::Follow), None));
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, false, Some(HorseMode::Stay)), (Some(HorseMode::Stay), None));
}

#[test]
fn pen_restore_horse_order_changed_during_attack_is_kept() {
    assert_eq!(horse_pen_step(false, true, HorseMode::Follow, false, Some(HorseMode::Follow)), (None, None));
    assert_eq!(horse_pen_step(true, true, HorseMode::Follow, false, Some(HorseMode::Follow)), (None, Some(HorseMode::Follow)));
}

#[test]
fn pen_restore_ridden_horse_keeps_its_memory_until_unridden() {
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, true, Some(HorseMode::Follow)), (None, Some(HorseMode::Follow)));
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, false, Some(HorseMode::Follow)), (Some(HorseMode::Follow), None));
}

#[test]
fn pen_restore_horse_loaded_mid_attack_is_sent_then_returns() {
    // Loaded in camp during an attack with no memory: it is sent to Stay and remembers its loaded mode.
    assert_eq!(horse_pen_step(true, true, HorseMode::Follow, false, None), (Some(HorseMode::Stay), Some(HorseMode::Follow)));
    assert_eq!(horse_pen_step(false, true, HorseMode::Stay, false, Some(HorseMode::Follow)), (Some(HorseMode::Follow), None));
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
