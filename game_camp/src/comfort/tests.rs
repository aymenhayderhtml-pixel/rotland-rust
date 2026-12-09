//! Unit tests for the comfort score, rest timer, Rested buff and saving.

use serde_json::json;

use super::*;

const TEST_JSON: &str = r##"{
  "radiusM": 10.0,
  "maxScore": 15,
  "restSeconds": 20.0,
  "restSpeedMps": 0.4,
  "buff": { "minutes": 5.0, "staminaRegenMult": 1.5, "xpMult": 1.25 },
  "categories": [
    { "id": "fire", "label": "Fire", "points": 4, "maxCount": 1, "fireLit": true },
    { "id": "shelter", "label": "Shelter", "points": 3, "maxCount": 1, "propIds": ["tent*"], "indoors": true },
    { "id": "bed", "label": "Bed", "points": 3, "maxCount": 1, "propIds": ["kenney_furn_bed*", "build_bed"] },
    { "id": "chair", "label": "Chair", "points": 2, "maxCount": 2, "propIds": ["kenney_furn_chair"] },
    { "id": "rug", "label": "Rug", "points": 1, "maxCount": 1, "propIds": ["kenney_furn_rug*"] }
  ]
}"##;

fn config() -> ComfortConfig {
    ComfortConfig::from_json(TEST_JSON).expect("test comfort config loads")
}

#[test]
fn config_parses_categories_and_model_matching() {
    let cfg = config();
    assert_eq!(cfg.radius_m, 10.0);
    assert_eq!(cfg.max_score, 15);
    assert_eq!(cfg.category("bed").unwrap().label, "Bed");
    assert!(cfg.matches_any("kenney_furn_bedDouble"));
    assert!(cfg.matches_any("tent_small"));
    assert!(!cfg.matches_any("tree_pine_01"));
}

#[test]
fn bad_config_is_rejected() {
    for broken in [
        TEST_JSON.replace("\"radiusM\": 10.0", "\"radiusM\": 0.0"),
        TEST_JSON.replace("\"maxScore\": 15", "\"maxScore\": 0"),
        TEST_JSON.replace("\"restSeconds\": 20.0", "\"restSeconds\": 0.0"),
        TEST_JSON.replace("\"xpMult\": 1.25", "\"xpMult\": 0.5"),
        TEST_JSON.replace("\"propIds\": [\"kenney_furn_rug*\"]", "\"models\": []"),
        TEST_JSON.replace("\"categories\": [", "\"categories\": [], \"_old\": ["),
    ] {
        assert!(ComfortConfig::from_json(&broken).is_err(), "should reject: {broken}");
    }
}

#[test]
fn score_adds_categories_with_caps_and_clamps() {
    let cfg = config();
    let models = [
        "kenney_furn_bedDouble",
        "kenney_furn_chair",
        "kenney_furn_chair",
        "kenney_furn_chair", // third chair is over maxCount 2
        "kenney_furn_rugRound",
        "unknown_prop",
    ];
    let input = ComfortInput { nearby_models: &models, indoors: true, fire_lit: true };
    // fire 4 + shelter 3 + bed 3 + chair 2*2 (capped) + rug 1 = 15
    assert_eq!(score(&input, &cfg), 15);

    let quiet = ComfortInput { nearby_models: &models, indoors: false, fire_lit: false };
    assert_eq!(score(&quiet, &cfg), 3 + 4 + 1); // bed + two chairs + rug

    let tiny = ComfortConfig::from_json(&TEST_JSON.replace("\"maxScore\": 15", "\"maxScore\": 8")).unwrap();
    assert_eq!(score(&input, &tiny), 8, "score is clamped to maxScore");
}

#[test]
fn score_with_nothing_near_is_zero() {
    let cfg = config();
    let input = ComfortInput::default();
    assert_eq!(score(&input, &cfg), 0);
}

#[test]
fn resting_twenty_seconds_starts_the_buff() {
    let cfg = config();
    let mut state = ComfortState::default();
    let tick = state.tick(19.0, true, true, 9, &cfg);
    assert!(!tick.buff_started);
    assert!(state.rest_fraction(&cfg) > 0.9 && state.rest_fraction(&cfg) < 1.0);
    assert!(!state.is_rested());
    assert_eq!(state.stamina_regen_mult(&cfg), 1.0);

    let tick = state.tick(1.0, true, true, 9, &cfg);
    assert!(tick.buff_started);
    assert!(state.is_rested());
    assert!((state.buff_seconds() - 300.0).abs() < 0.01);
    assert_eq!(state.stamina_regen_mult(&cfg), 1.5);
    assert_eq!(state.xp_mult(&cfg), 1.25);
    assert!((state.scale_xp(100.0, &cfg) - 125.0).abs() < 0.01);
}

#[test]
fn rest_needs_a_camp_and_a_comfortable_still_spot() {
    let cfg = config();
    let mut state = ComfortState::default();
    state.tick(10.0, true, true, 9, &cfg);
    assert!(state.rest_fraction(&cfg) > 0.0);

    // Walking resets the rest timer.
    state.tick(0.5, true, false, 9, &cfg);
    assert_eq!(state.rest_fraction(&cfg), 0.0);

    // So does leaving the camp, and the score drops to 0.
    state.tick(10.0, true, true, 9, &cfg);
    let tick = state.tick(0.5, false, true, 9, &cfg);
    assert_eq!(tick.score, 0);
    assert_eq!(state.rest_fraction(&cfg), 0.0);

    // A score of 0 never rests.
    state.tick(30.0, true, true, 0, &cfg);
    assert!(!state.is_rested());
}

#[test]
fn buff_runs_down_everywhere_and_multipliers_end() {
    let cfg = config();
    let mut state = ComfortState::default();
    state.tick(20.0, true, true, 9, &cfg);
    assert!(state.is_rested());

    // Leaving the camp keeps the buff running down.
    state.tick(100.0, false, false, 0, &cfg);
    assert!(state.is_rested());
    assert!(state.buff_seconds() < 201.0);

    state.tick(300.0, false, false, 0, &cfg);
    assert!(!state.is_rested());
    assert_eq!(state.xp_mult(&cfg), 1.0);
}

#[test]
fn save_round_trip_and_damaged_save() {
    let cfg = config();
    let mut state = ComfortState::default();
    state.tick(20.0, true, true, 9, &cfg);
    let saved = state.to_save();

    let mut back = ComfortState::default();
    back.from_save(&saved);
    assert_eq!(back, state);

    back.from_save(&json!({ "buffSeconds": 1.0e12, "restSeconds": -4.0 }));
    assert!(back.buff_seconds() <= 86_400.0);
    assert!(back.rest_fraction(&cfg).is_finite());

    back.from_save(&json!("garbage"));
    assert_eq!(back, ComfortState::default());
}

#[test]
fn shipped_comfort_data_loads() {
    let cfg = ComfortConfig::from_repo().expect("data/comfort.json loads");
    assert_eq!(cfg.max_score, 15);
    assert!(cfg.radius_m > 0.0);
    for id in ["fire", "shelter", "bed", "table", "chair", "rug", "light", "decor"] {
        assert!(cfg.category(id).is_some(), "missing category {id}");
    }
}
