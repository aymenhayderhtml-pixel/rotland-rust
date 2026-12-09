//! Tests for the stealth rules (V10 C1).

use super::*;

fn cfg() -> StealthConfig {
    StealthConfig::default()
}

fn input(hour: f32, crouching: bool, speed: f32, flashlight: bool) -> VisibilityInput {
    VisibilityInput {
        hour,
        underground: false,
        crouching,
        speed_mps: speed,
        flashlight,
    }
}

#[test]
fn night_hides_the_player_more_than_noon() {
    let c = cfg();
    let day = visibility(&c, &input(12.0, false, 0.0, false));
    let night = visibility(&c, &input(0.0, false, 0.0, false));
    assert!(day > night, "day {day} should be above night {night}");
    // Standing still also hides a little, even at noon: the still-speed factor applies.
    let expected = c.day_light_mult * c.still_speed_mult;
    assert!((day - expected).abs() < 1e-6, "noon standing still is {day}, expected {expected}");
}

#[test]
fn underground_is_as_dark_as_midnight() {
    let midnight = visibility(&cfg(), &input(0.0, false, 0.0, false));
    let mut in_mine = input(12.0, false, 0.0, false);
    in_mine.underground = true;
    let mine = visibility(&cfg(), &in_mine);
    assert!((mine - midnight).abs() < 1e-6, "mine {mine} vs midnight {midnight}");
}

#[test]
fn crouching_and_standing_still_lower_visibility() {
    let c = cfg();
    let standing = visibility(&c, &input(0.0, false, 0.0, false));
    let crouched = visibility(&c, &input(0.0, true, 0.0, false));
    let moving = visibility(&c, &input(0.0, false, 5.0, false));
    assert!(crouched < standing, "crouched {crouched} < standing {standing}");
    assert!(standing < moving, "still {standing} < moving {moving}");
}

#[test]
fn flashlight_raises_dark_crouched_visibility() {
    let c = cfg();
    let dark = visibility(&c, &input(0.0, true, 0.0, false));
    let lit = visibility(&c, &input(0.0, true, 0.0, true));
    assert!(lit > dark, "lit {lit} should beat dark {dark}");
    assert!((lit - c.flashlight_min).abs() < 1e-6);
}

#[test]
fn visibility_stays_in_range() {
    let c = cfg();
    for hour in [0.0, 6.0, 12.0, 18.0, 23.9] {
        for crouch in [false, true] {
            for speed in [0.0, 2.0, 100.0] {
                for torch in [false, true] {
                    let v = visibility(&c, &input(hour, crouch, speed, torch));
                    assert!((c.min_visibility..=1.0).contains(&v), "v = {v}");
                }
            }
        }
    }
}

#[test]
fn visibility_is_a_fraction_of_the_notice_range() {
    // A half-visible player is noticed at half the sight range: the zombie senses use it directly.
    let c = cfg();
    let noon_crouched = visibility(&c, &input(12.0, true, 0.0, false));
    assert!(noon_crouched < 1.0);
    assert!((noon_crouched - c.crouch_mult * c.still_speed_mult).abs() < 1e-6);
}

#[test]
fn sprinting_is_louder_than_walking_and_crouching_is_quieter() {
    let c = cfg();
    assert_eq!(noise_radius(&c, 0.0, false), 0.0);
    let walk = noise_radius(&c, 2.0, false);
    let sprint = noise_radius(&c, 6.0, false);
    let crouch_walk = noise_radius(&c, 2.0, true);
    assert!(walk > 0.0 && sprint > walk, "walk {walk}, sprint {sprint}");
    assert!(crouch_walk < walk, "crouched {crouch_walk} < walk {walk}");
}

#[test]
fn repo_data_loads_and_validates() {
    let cfg = StealthConfig::from_repo().expect("data/stealth.json must load");
    cfg.validate().expect("data/stealth.json must be valid");
}

#[test]
fn bad_config_is_rejected() {
    let mut bad = cfg();
    bad.full_speed_mps = bad.still_speed_mps - 1.0;
    assert!(bad.validate().is_err());
    let mut bad = cfg();
    bad.min_visibility = 2.0;
    assert!(bad.validate().is_err());
}
