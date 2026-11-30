//! R49-05 water rules: seated players are on dry land; zombies wade only knee-deep water.

use game_player::riding_water::{seated_water_result, swim_zone_for_seated};
use game_player::swimming::{evaluate_water, SwimmingConfig, WaterMovementResult};
use game_zombie::zombie::water_rule::{can_strike_from_water, water_step_allowed, ZombieWade};
use glam::{Vec2, Vec3};
use world::{LakeConfig, LakeLayout, LakeZone};

fn deep_base() -> WaterMovementResult {
    evaluate_water(
        Vec3::ZERO,
        LakeZone::Deep,
        0.0,
        100.0,
        false,
        &SwimmingConfig::default(),
        0.1,
    )
}

fn shallow_base() -> WaterMovementResult {
    evaluate_water(
        Vec3::ZERO,
        LakeZone::Shallow,
        0.0,
        100.0,
        false,
        &SwimmingConfig::default(),
        0.1,
    )
}

#[test]
fn water_rule_seated_in_deep_is_dry_land() {
    let r = seated_water_result(LakeZone::Deep, true, deep_base());
    assert_eq!(r.zone, LakeZone::Deep, "zone is kept for the caller");
    assert_eq!(r.speed_multiplier, 1.0);
    assert!(r.can_sprint);
    assert!(!r.can_jump, "a seated player does not jump");
    assert_eq!(r.stamina_drain, 0.0);
    assert_eq!(r.drowning_damage, 0.0);
    assert_eq!(r.float_y, None);
    assert!(!r.disarm_weapons);
}

#[test]
fn water_rule_seated_drowning_is_zero_even_with_no_stamina() {
    let no_stamina = evaluate_water(
        Vec3::ZERO,
        LakeZone::Deep,
        0.0,
        0.0,
        false,
        &SwimmingConfig::default(),
        1.0,
    );
    assert!(no_stamina.drowning_damage > 0.0, "precondition: drowns when not seated");
    let r = seated_water_result(LakeZone::Deep, true, no_stamina);
    assert_eq!(r.drowning_damage, 0.0);
}

#[test]
fn water_rule_not_seated_returns_input_unchanged() {
    let deep = deep_base();
    assert_eq!(seated_water_result(LakeZone::Deep, false, deep), deep);
    let shallow = shallow_base();
    assert_eq!(seated_water_result(LakeZone::Shallow, false, shallow), shallow);
}

#[test]
fn water_rule_seated_in_shallow_is_dry_land_too() {
    let r = seated_water_result(LakeZone::Shallow, true, shallow_base());
    assert_eq!(r.zone, LakeZone::Shallow);
    assert_eq!(r.speed_multiplier, 1.0);
    assert!(!r.disarm_weapons);
}

#[test]
fn water_rule_swim_zone_for_seated() {
    assert_eq!(swim_zone_for_seated(LakeZone::Deep, true), LakeZone::Land);
    assert_eq!(swim_zone_for_seated(LakeZone::Deep, false), LakeZone::Deep);
    assert_eq!(swim_zone_for_seated(LakeZone::Shallow, false), LakeZone::Shallow);
}

#[test]
fn water_rule_step_allowed_knee_depth() {
    let w = ZombieWade::default();
    assert!(water_step_allowed(0.0, &w));
    assert!(water_step_allowed(0.49, &w));
    assert!(water_step_allowed(0.5, &w));
    assert!(!water_step_allowed(0.51, &w));
    assert!(!water_step_allowed(8.0, &w));
}

#[test]
fn water_rule_strike_from_water() {
    let w = ZombieWade::default();
    assert!(can_strike_from_water(0.4, 1.0, &w), "knee water reaches a player 1 m away");
    assert!(!can_strike_from_water(0.4, 2.0, &w), "too far to reach");
    assert!(!can_strike_from_water(0.6, 0.5, &w), "deep water cannot strike");
    assert!(can_strike_from_water(0.0, 1.0, &w), "zombie on land reaches 1 m away");
}

#[test]
fn water_rule_default_matches_boats_json_values() {
    let w = ZombieWade::default();
    assert_eq!(w.max_depth_m, 0.5);
    assert_eq!(w.grab_reach_m, 1.5);
}

#[test]
fn water_rule_lake_depth_matches_scout_numbers() {
    let cfg = LakeConfig::load_from_file(paths::repo_path("data/lake.json"))
        .expect("load data/lake.json");
    let layout = LakeLayout::generate(42, Vec2::ZERO, Some(Vec2::new(1500.0, 0.0)), &cfg, |_| 10.0);
    let (lo, hi) = layout.water_bounds();

    // Scan the lake interior on a 0.5 m grid; keep the point whose shore distance is
    // closest to the wanted value (negative = inside the lake).
    let closest = |wanted: f32| -> Option<(Vec2, f32)> {
        let mut best: Option<(Vec2, f32, f32)> = None;
        let mut y = lo.y;
        while y <= hi.y {
            let mut x = lo.x;
            while x <= hi.x {
                let p = Vec2::new(x, y);
                // R50: the lake's outer shore only (the island has its own, steeper shelf).
                let d = layout.outer_shore_distance(p);
                if d < 0.0 {
                    let err = (d - wanted).abs();
                    if best.is_none_or(|b| err < b.2) {
                        best = Some((p, layout.depth_at(p), err));
                    }
                }
                x += 0.5;
            }
            y += 0.5;
        }
        best.map(|(p, depth, _)| (p, depth))
    };

    let (p12, depth12) = closest(-12.0).expect("lake has water 12 m from shore");
    println!("water_rule: depth 12 m out = {depth12:.3} m at {p12:?}");
    assert!(depth12 < 0.15, "12 m out should be under 0.15 m deep, got {depth12}");

    let (p70, depth70) = closest(-70.0).expect("lake has water 70 m from shore");
    println!("water_rule: depth 70 m out = {depth70:.3} m at {p70:?}");
    assert!(depth70 > 1.0, "70 m out should be over 1.0 m deep, got {depth70}");
}
