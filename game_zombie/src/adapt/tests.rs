use super::*;

fn cfg() -> AdaptConfig {
    AdaptConfig::default()
}

fn weight(weights: &[(Variant, f32)], v: Variant) -> f32 {
    weights.iter().find(|(k, _)| *k == v).map(|(_, w)| *w).unwrap_or(0.0)
}

#[test]
fn fade_cuts_pressure_by_percent() {
    let mut state = AdaptState::default();
    for _ in 0..10 {
        state.record_kill("town", KillMethod::Gun);
    }
    state.day_passed(&cfg());
    assert!((state.pressure["town"][KillMethod::Gun as usize] - 9.0).abs() < 1e-4);
    let zero = AdaptConfig { fade_per_day: 1.0, ..Default::default() };
    state.day_passed(&zero);
    assert!(state.pressure.is_empty());
}

#[test]
fn weights_follow_pressure() {
    let mut state = AdaptState::default();
    for _ in 0..10 {
        state.record_kill("town", KillMethod::Gun);
    }
    let w = state.variant_weights("town", &cfg());
    assert!(weight(&w, Variant::Armoured) > 0.8);
    assert!(weight(&w, Variant::Charred) < 1e-6);
    assert!(weight(&w, Variant::Keen) < 1e-6);
    let sum: f32 = w.iter().map(|(_, x)| x).sum();
    assert!((sum - 1.0).abs() < 1e-4);

    let mut fire = AdaptState::default();
    for _ in 0..10 {
        fire.record_kill("town", KillMethod::Fire);
    }
    fire.record_kill("town", KillMethod::Explosive);
    let wf = fire.variant_weights("town", &cfg());
    assert!(weight(&wf, Variant::Charred) > 0.8);

    let mut sneaky = AdaptState::default();
    for _ in 0..10 {
        sneaky.record_kill("town", KillMethod::Stealth);
    }
    sneaky.record_kill("town", KillMethod::Melee);
    let ws = sneaky.variant_weights("town", &cfg());
    assert!(weight(&ws, Variant::Keen) > 0.8);
}

#[test]
fn weights_need_min_pressure_and_keep_normal_floor() {
    let mut state = AdaptState::default();
    for _ in 0..3 {
        state.record_kill("town", KillMethod::Gun);
    }
    let w = state.variant_weights("town", &cfg());
    assert_eq!(weight(&w, Variant::Normal), 1.0);
    assert_eq!(weight(&w, Variant::Armoured), 0.0);

    let mut state = AdaptState::default();
    for _ in 0..100 {
        state.record_kill("town", KillMethod::Fire);
    }
    let w = state.variant_weights("town", &cfg());
    assert!((weight(&w, Variant::Normal) - cfg().normal_floor).abs() < 1e-4);
    assert!(weight(&w, Variant::Normal) >= cfg().normal_floor - 1e-4);
}

#[test]
fn damage_mult_table() {
    let c = cfg();
    assert!((AdaptState::damage_mult(Variant::Charred, KillMethod::Fire, &c) - 0.4).abs() < 1e-6);
    assert!((AdaptState::damage_mult(Variant::Charred, KillMethod::Explosive, &c) - 0.4).abs() < 1e-6);
    assert!((AdaptState::damage_mult(Variant::Armoured, KillMethod::Gun, &c) - 0.5).abs() < 1e-6);
    assert_eq!(AdaptState::damage_mult(Variant::Keen, KillMethod::Gun, &c), 1.0);
    assert_eq!(AdaptState::damage_mult(Variant::Charred, KillMethod::Gun, &c), 1.0);
    assert_eq!(AdaptState::damage_mult(Variant::Normal, KillMethod::Fire, &c), 1.0);
    assert!((AdaptState::notice_mult(Variant::Keen, &c) - 1.6).abs() < 1e-6);
    assert_eq!(AdaptState::notice_mult(Variant::Normal, &c), 1.0);
}

#[test]
fn save_round_trip() {
    let mut state = AdaptState::default();
    state.record_kill("town", KillMethod::Fire);
    state.record_kill("", KillMethod::Stealth);
    let saved = state.to_save();
    let back = AdaptState::from_save(&saved);
    assert_eq!(state, back);
    assert_eq!(AdaptState::from_save(&Value::Null), AdaptState::default());
}

#[test]
fn config_loads_and_defaults_missing_fields() {
    let c = AdaptConfig::from_json("{}").unwrap();
    assert_eq!(c, AdaptConfig::default());
    let repo = AdaptConfig::from_repo().unwrap();
    assert_eq!(repo, AdaptConfig::default());
}
