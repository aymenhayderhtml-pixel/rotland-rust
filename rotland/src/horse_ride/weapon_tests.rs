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
fn mounted_swing_cfg_reads_reach_and_damage() {
    let cfg = super::weapon::mounted_cfg();
    assert!(cfg.reach_m > 0.0);
    assert!(cfg.damage_mul > 0.0);
}

#[test]
fn mounted_swing_skips_a_zombie_the_normal_swing_already_hit() {
    let reach = super::weapon::mounted_cfg().reach_m;
    let skipped = game_player::horse_gear::mounted_swing_takes([0.0, 0.0], [1.0, 0.0], reach, true);
    assert!(!skipped);
    let fresh = game_player::horse_gear::mounted_swing_takes([0.0, 0.0], [1.0, 0.0], reach, false);
    assert!(fresh);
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

#[test]
fn saddle_fight_held_pistol_not_aimed_or_fired_is_not_active() {
    use super::weapon::upper_active;
    assert!(!upper_active(true, false, false, false));
    // A melee swing never makes a held gun active
    assert!(!upper_active(true, false, false, true));
}

#[test]
fn saddle_fight_pistol_active_while_aimed_or_just_fired() {
    use super::weapon::upper_active;
    assert!(upper_active(true, true, false, false));
    assert!(upper_active(true, false, true, false));
}

#[test]
fn saddle_fight_knife_active_only_while_swinging() {
    use super::weapon::upper_active;
    assert!(!upper_active(false, false, false, false));
    assert!(!upper_active(false, true, true, false));
    assert!(upper_active(false, false, false, true));
}
