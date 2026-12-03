//! Tests for fighting from the saddle (R53-08). A riding pistol must be allowed; under the R52 rule
//! (`horse_busy` blocks every weapon) the pistol test fails.

use super::weapon::{saddle_refusal_for, upper_action};
use game::riding_weapon::RidingWeaponText;
use humanoid::ride_anim::RideUpperAction;

fn text() -> RidingWeaponText {
    RidingWeaponText::default()
}

#[test]
fn saddle_fight_not_riding_allows_everything() {
    assert_eq!(saddle_refusal_for(false, "gun", true, &text()), None);
    assert_eq!(saddle_refusal_for(false, "bow", false, &text()), None);
}

#[test]
fn saddle_fight_riding_allows_the_pistol() {
    assert_eq!(saddle_refusal_for(true, "gun", false, &text()), None);
}

#[test]
fn saddle_fight_riding_refuses_a_two_handed_gun_with_the_blocked_notice() {
    let t = text();
    assert_eq!(saddle_refusal_for(true, "gun", true, &t), Some(t.blocked_notice.clone()));
}

#[test]
fn saddle_fight_riding_allows_a_knife() {
    assert_eq!(saddle_refusal_for(true, "melee", false, &text()), None);
}

#[test]
fn saddle_fight_riding_refuses_a_spear_with_the_blocked_notice() {
    let t = text();
    assert_eq!(saddle_refusal_for(true, "melee", true, &t), Some(t.blocked_notice.clone()));
}

#[test]
fn saddle_fight_riding_refuses_a_bow_with_the_must_be_on_foot_notice() {
    let t = text();
    assert_eq!(saddle_refusal_for(true, "bow", false, &t), Some(t.must_be_on_foot_notice.clone()));
}

#[test]
fn saddle_fight_riding_refuses_a_grenade_with_the_must_be_on_foot_notice() {
    let t = text();
    assert_eq!(saddle_refusal_for(true, "throwable", false, &t), Some(t.must_be_on_foot_notice.clone()));
}

#[test]
fn saddle_fight_upper_action_gun_firing_is_aim_pistol() {
    assert_eq!(upper_action("gun", true, true), RideUpperAction::AimPistol);
}

#[test]
fn saddle_fight_upper_action_melee_swing_is_swing_one_hand() {
    assert_eq!(upper_action("melee", false, true), RideUpperAction::Swing1h);
}

#[test]
fn saddle_fight_upper_action_gun_not_aiming_is_none() {
    assert_eq!(upper_action("gun", true, false), RideUpperAction::None);
}

#[test]
fn saddle_fight_upper_action_bow_is_none() {
    assert_eq!(upper_action("bow", false, true), RideUpperAction::None);
}
