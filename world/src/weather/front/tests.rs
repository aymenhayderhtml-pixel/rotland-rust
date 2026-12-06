use super::*;
use crate::weather::WeatherKind;

const CFG: &str = r#"{
  "period_days": 3.0,
  "calm_first_days": 2.0,
  "build_share": 0.3,
  "clear_share": 0.3,
  "peak_min": 0.6,
  "table": [
    {"front": "calm", "weight": 0.4},
    {"front": "rain", "weight": 0.3},
    {"front": "storm", "weight": 0.15},
    {"front": "snow", "weight": 0.15}
  ],
  "cold_biomes": ["snow", "mountains"],
  "desert_biomes": ["desert"]
}"#;

fn cfg() -> FrontConfig {
    FrontConfig::from_json(CFG).expect("test config parses")
}

#[test]
fn same_seed_gives_the_same_days() {
    let c = cfg();
    for step in 0..400 {
        let day = step as f32 * 0.25;
        assert_eq!(sample(&c, 42, day), sample(&c, 42, day));
    }
    let a: Vec<_> = (0..60).map(|d| sample(&c, 42, d as f32 * 3.0 + 2.5)).collect();
    let b: Vec<_> = (0..60).map(|d| sample(&c, 43, d as f32 * 3.0 + 2.5)).collect();
    assert_ne!(a, b, "another seed gives other fronts");
}

#[test]
fn the_first_days_are_calm() {
    let c = cfg();
    for step in 0..48 {
        let s = sample(&c, 7, step as f32 * 0.04);
        assert_eq!(s.front, FrontKind::Calm);
        assert_eq!(s.strength, 0.0);
    }
}

#[test]
fn a_front_builds_peaks_and_clears() {
    let c = cfg();
    // Find a non-calm front after the calm days.
    let index = (2..50u64)
        .find(|i| sample(&c, 42, *i as f32 * 3.0 + 1.0).front != FrontKind::Calm)
        .expect("a non-calm front exists");
    let start = index as f32 * 3.0;
    let at = |p: f32| sample(&c, 42, start + p * 3.0).strength;
    // Build-up: rising from near zero.
    assert!(at(0.0) < 0.01);
    assert!(at(0.1) < at(0.2) && at(0.2) < at(0.29));
    // Peak plateau.
    let peak = at(0.5);
    assert!(peak > 0.5 && peak <= 1.0, "peak {peak}");
    assert!((at(0.45) - peak).abs() < 1e-6 && (at(0.6) - peak).abs() < 1e-6);
    // Clearing: falling to zero by the end of the front.
    assert!(at(0.75) > at(0.9) && at(0.9) > at(0.99));
    assert!(at(0.999) < 0.01);
}

#[test]
fn front_strength_is_continuous_across_fronts() {
    let c = cfg();
    let mut prev = sample(&c, 9, 2.0).strength;
    for step in 1..800 {
        let s = sample(&c, 9, 2.0 + step as f32 * 0.01).strength;
        assert!((s - prev).abs() < 0.05, "jump at step {step}: {prev} -> {s}");
        prev = s;
    }
}

#[test]
fn every_front_kind_turns_up_and_deserts_have_no_rain() {
    let c = cfg();
    let fronts: Vec<FrontKind> = (2..400u64)
        .map(|i| sample(&c, 5, i as f32 * 3.0 + 1.5).front)
        .collect();
    for kind in [FrontKind::Calm, FrontKind::Rain, FrontKind::Storm, FrontKind::Snow] {
        assert!(fronts.contains(&kind), "{kind:?} never came");
    }
    for day in 0..300 {
        let s = sample(&c, 5, 2.0 + day as f32 * 0.9);
        let (kind, _) = weather_for(&c, &s, "desert");
        assert!(!matches!(kind, WeatherKind::Rain | WeatherKind::Snow | WeatherKind::Storm));
    }
}

#[test]
fn snow_is_snow_only_in_cold_biomes() {
    let c = cfg();
    let snow_front = (0..2000u64)
        .map(|i| sample(&c, 11, 2.0 + i as f32 * 0.37))
        .find(|s| s.front == FrontKind::Snow && s.strength > 0.5)
        .expect("a snow front");
    assert_eq!(weather_for(&c, &snow_front, "snow").0, WeatherKind::Snow);
    assert_eq!(weather_for(&c, &snow_front, "plains").0, WeatherKind::Rain);
}

#[test]
fn calm_is_clear_at_full_intensity() {
    let c = cfg();
    let s = sample(&c, 1, 0.5);
    assert_eq!(weather_for(&c, &s, "plains"), (WeatherKind::Clear, 1.0));
}

#[test]
fn bad_numbers_are_refused() {
    assert!(FrontConfig::from_json(&CFG.replace("\"period_days\": 3.0", "\"period_days\": 0.0")).is_err());
    assert!(FrontConfig::from_json(&CFG.replace("\"build_share\": 0.3", "\"build_share\": 0.8")).is_err());
    assert!(FrontConfig::from_json(&CFG.replace("\"weight\": 0.4", "\"weight\": -1.0")).is_err());
}

#[test]
fn the_shipped_file_loads() {
    FrontConfig::load().expect("data/weather_fronts.json loads");
}
