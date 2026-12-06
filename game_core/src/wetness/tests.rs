use super::*;
use world::weather::WeatherKind;

fn cfg() -> WetnessConfig {
    WetnessConfig::load().expect("data/wetness.json loads")
}

#[test]
fn rain_raises_wetness_and_sun_dries_it() {
    let c = cfg();
    let mut w = Wetness::dry();
    for _ in 0..100 {
        w.step(1.0, 1.0, true, &c);
    }
    let wet = w.value();
    assert!(wet > 0.5, "100 s of rain should soak the ground, got {wet}");
    for _ in 0..100 {
        w.step(1.0, 0.0, true, &c);
    }
    assert!(w.value() < wet, "sun dries the ground");
    let dry_sun = w.value();
    let mut night = w;
    night.set(wet);
    for _ in 0..100 {
        night.step(1.0, 0.0, false, &c);
    }
    assert!(night.value() > dry_sun, "night dries slower than sun");
}

#[test]
fn wetness_stays_between_zero_and_one() {
    let c = cfg();
    let mut w = Wetness::dry();
    for _ in 0..5000 {
        w.step(1.0, 1.5, true, &c);
    }
    assert!(w.value() <= 1.0);
    w.set(f32::NAN);
    assert_eq!(w.value(), 0.0);
    w.set(3.0);
    assert_eq!(w.value(), 1.0);
    w.step(f32::NAN, 1.0, true, &c);
    assert_eq!(w.value(), 1.0, "a bad time step changes nothing");
}

#[test]
fn snow_and_sandstorms_do_not_wet_the_ground() {
    let c = cfg();
    assert_eq!(rain_strength(&c, WeatherKind::Snow, 1.0), 0.0);
    assert_eq!(rain_strength(&c, WeatherKind::Sandstorm, 1.0), 0.0);
    assert_eq!(rain_strength(&c, WeatherKind::Clear, 1.0), 0.0);
    assert!(rain_strength(&c, WeatherKind::Storm, 1.0) > rain_strength(&c, WeatherKind::Rain, 1.0));
}

#[test]
fn the_wet_look_is_darker_when_wetter() {
    let c = cfg();
    let mut w = Wetness::dry();
    assert_eq!(w.darken(&c), 0.0);
    w.set(1.0);
    assert!((w.darken(&c) - c.wet_look_darken).abs() < 1e-6);
}

#[test]
fn no_puddles_when_dry() {
    let c = cfg();
    assert!(puddle_spots(&c.puddles, (0.0, 0.0), 0.0, 3).is_empty());
    assert!(puddle_spots(&c.puddles, (0.0, 0.0), c.puddles.min_wetness - 0.01, 3).is_empty());
}

#[test]
fn wet_flat_ground_gets_puddles() {
    let c = cfg();
    let spots = puddle_spots(&c.puddles, (0.0, 0.0), 1.0, 42);
    assert!(!spots.is_empty(), "a soaked flat camp still gets puddles (R88 fix)");
}

#[test]
fn puddles_are_capped_sorted_and_sized() {
    let c = cfg();
    let spots = puddle_spots(&c.puddles, (0.0, 0.0), 1.0, 42);
    assert!(spots.len() <= c.puddles.max);
    let dists: Vec<f32> = spots.iter().map(|p| (p.x * p.x + p.z * p.z).sqrt()).collect();
    assert!(dists.windows(2).all(|w| w[0] <= w[1] + 1e-3));
    for p in &spots {
        assert!(p.radius >= 0.0 && p.radius <= c.puddles.radius_max_m + 1e-4);
    }
    assert_eq!(spots, puddle_spots(&c.puddles, (0.0, 0.0), 1.0, 42), "same seed, same puddles");
}

#[test]
fn puddles_shrink_as_the_ground_dries() {
    let c = cfg();
    let wet = puddle_spots(&c.puddles, (0.0, 0.0), 1.0, 42);
    let drier = puddle_spots(&c.puddles, (0.0, 0.0), 0.5, 42);
    assert!(drier.len() <= wet.len(), "fewer puddles when drier");
    assert!(fill(0.2, c.puddles.min_wetness) == 0.0);
    assert!(fill(1.0, c.puddles.min_wetness) == 1.0);
    assert!(fill(0.5, 0.3) < fill(0.9, 0.3));
}

#[test]
fn bad_numbers_are_refused() {
    let text = std::fs::read_to_string(paths::repo_path("data/wetness.json")).unwrap();
    assert!(WetnessConfig::from_json(&text).is_ok());
    let bad = text.replace("\"rain_rate_per_s\": 0.02", "\"rain_rate_per_s\": -1.0");
    assert!(WetnessConfig::from_json(&bad).is_err());
}
