//! Small tests for the live adaptation wiring (the rules themselves are tested in `game::adapt`).

use super::*;

fn region() -> RegionPlay {
    RegionPlay::default()
}

#[test]
fn kill_method_uses_the_damage_tag() {
    assert_eq!(kill_method("fire", false), KillMethod::Fire);
    assert_eq!(kill_method("explosion", false), KillMethod::Explosive);
    assert_eq!(kill_method("bullet", false), KillMethod::Gun);
    assert_eq!(kill_method("projectile", false), KillMethod::Gun);
    assert_eq!(kill_method("melee", false), KillMethod::Melee);
    assert_eq!(kill_method("melee", true), KillMethod::Stealth);
}

#[test]
fn fire_kills_first_teach_the_dead_to_resist_fire() {
    let region = region();
    let mut adapt = RotAdaptPlay::default();
    // Enough pressure in the wilds (no territory) to pass the minimum.
    for _ in 0..20 {
        adapt.state.record_kill("", KillMethod::Fire);
    }
    let toast = adapt.record_kill(&region, "", KillMethod::Fire);
    assert_eq!(
        toast.as_deref(),
        Some("The dead near the wilds are learning to resist fire")
    );
    // Told once per territory and variant.
    assert!(adapt.record_kill(&region, "", KillMethod::Fire).is_none());
}

#[test]
fn spawn_variant_follows_the_pressure() {
    let region = region();
    let mut adapt = RotAdaptPlay::default();
    assert_eq!(adapt.spawn_variant(&region, Vec3::ZERO, 0.9), Variant::Normal);
    for _ in 0..40 {
        adapt.state.record_kill("", KillMethod::Fire);
    }
    // Normal keeps its floor, everything after it is the counter to fire.
    assert_eq!(adapt.spawn_variant(&region, Vec3::ZERO, 0.0), Variant::Normal);
    assert_eq!(adapt.spawn_variant(&region, Vec3::ZERO, 0.9), Variant::Charred);
}

#[test]
fn traits_come_from_the_config() {
    let adapt = RotAdaptPlay::default();
    let Some(cfg) = adapt.cfg.as_ref() else {
        return; // data file missing: nothing to check
    };
    let charred = adapt.traits(Variant::Charred);
    assert!((charred.resist[KillMethod::Fire as usize] - cfg.charred_fire_mult).abs() < 1e-6);
    let keen = adapt.traits(Variant::Keen);
    assert!((keen.notice_mult - cfg.keen_notice_mult).abs() < 1e-6);
    assert_eq!(adapt.traits(Variant::Normal).resist, [1.0; 5]);
}

#[test]
fn save_round_trip_keeps_pressure() {
    let mut adapt = RotAdaptPlay::default();
    adapt.state.record_kill("place_a", KillMethod::Gun);
    let saved = adapt.save_value();
    let mut loaded = RotAdaptPlay::default();
    loaded.restore(Some(&saved));
    assert_eq!(loaded.state, adapt.state);
}
