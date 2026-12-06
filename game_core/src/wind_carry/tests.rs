use super::*;
use glam::Vec2;

fn cfg() -> WindCarryConfig {
    WindCarryConfig::load().expect("data/wind_carry.json loads")
}

#[test]
fn a_light_breeze_carries_nothing() {
    let c = cfg();
    let calm = Vec2::new(1.0, 0.0); // the dry-weather default (1 m/s)
    assert_eq!(c.noise_factor(calm, Vec2::ZERO, Vec2::new(20.0, 0.0)), 1.0);
    assert_eq!(c.scent_drift(calm), Vec2::ZERO);
    assert_eq!(c.noise_factor(Vec2::ZERO, Vec2::ZERO, Vec2::X), 1.0);
}

#[test]
fn sound_carries_farther_downwind_than_upwind() {
    let c = cfg();
    let wind = Vec2::new(8.0, 0.0); // blowing towards +x
    let src = Vec2::ZERO;
    let down = c.noise_factor(wind, src, Vec2::new(30.0, 0.0));
    let up = c.noise_factor(wind, src, Vec2::new(-30.0, 0.0));
    assert!(down > 1.0, "downwind reaches farther: {down}");
    assert!(up < 1.0, "upwind reaches less: {up}");
    assert!(down > up);
}

#[test]
fn crosswind_and_zero_distance_leave_sound_alone() {
    let c = cfg();
    let wind = Vec2::new(8.0, 0.0);
    assert!((c.noise_factor(wind, Vec2::ZERO, Vec2::new(0.0, 20.0)) - 1.0).abs() < 1e-5);
    assert_eq!(c.noise_factor(wind, Vec2::ZERO, Vec2::ZERO), 1.0);
}

#[test]
fn stronger_wind_carries_more() {
    let c = cfg();
    let listener = Vec2::new(20.0, 0.0);
    let weak = c.noise_factor(Vec2::new(2.5, 0.0), Vec2::ZERO, listener);
    let strong = c.noise_factor(Vec2::new(10.0, 0.0), Vec2::ZERO, listener);
    assert!(strong > weak && weak >= 1.0);
}

#[test]
fn scent_drifts_downwind_and_is_capped() {
    let c = cfg();
    let drift = c.scent_drift(Vec2::new(0.0, 6.0));
    assert!(drift.y > 0.0 && drift.x.abs() < 1e-5, "pushed along the wind: {drift}");
    let gale = c.scent_drift(Vec2::new(100.0, 0.0));
    assert!(gale.length() <= c.scent_drift_max_m + 1e-4, "capped: {gale}");
}

#[test]
fn bad_numbers_are_refused() {
    let text = std::fs::read_to_string(paths::repo_path("data/wind_carry.json")).unwrap();
    assert!(WindCarryConfig::from_json(&text).is_ok());
    let bad = text.replace("\"full_wind_mps\": 4.0", "\"full_wind_mps\": 1.0");
    assert!(WindCarryConfig::from_json(&bad).is_err());
}
