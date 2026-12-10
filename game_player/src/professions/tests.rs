//! Tests for the profession point math, the kit/boost plan and the save value.

use super::*;

const PROFESSIONS: &str = r#"{
    "startingPoints": 2,
    "maxTraits": 3,
    "professions": [
        {
            "id": "medic",
            "name": "Medic",
            "blurb": "Keeps people alive.",
            "skillXp": { "medicine": 300 },
            "kit": [ { "id": "bandage", "count": 4 }, { "id": "medkit" } ],
            "dollars": 50
        },
        {
            "id": "mechanic",
            "name": "Mechanic",
            "skillXp": { "mechanics": 300 },
            "kit": [ { "id": "pipe_wrench" } ]
        }
    ]
}"#;

const TRAITS: &str = r#"{
    "traits": [
        { "id": "strong", "name": "Strong", "cost": 2, "effects": { "maxHealthMul": 1.1 } },
        { "id": "lucky", "name": "Lucky", "cost": 1, "effects": { "lootMul": 1.1 } },
        { "id": "weak", "name": "Weak", "cost": -2, "effects": { "moveSpeedMul": 0.9, "maxHealthMul": 0.9 } },
        { "id": "clumsy", "name": "Clumsy", "cost": -1, "effects": { "moveSpeedMul": 0.95 } }
    ]
}"#;

fn data() -> (ProfessionsData, TraitsData) {
    (
        ProfessionsData::from_json(PROFESSIONS).expect("professions"),
        TraitsData::from_json(TRAITS).expect("traits"),
    )
}

#[test]
fn good_traits_cost_points_and_bad_ones_give_them() {
    let (data, traits) = data();
    let mut setup = NewGameSetup::fresh(&data);
    assert_eq!(setup.points_left(&data, &traits), 2);

    assert!(setup.toggle_trait("strong", &data, &traits));
    assert_eq!(setup.points_left(&data, &traits), 0);
    // No points left: another good trait is blocked.
    assert!(!setup.can_toggle("lucky", &data, &traits));
    assert!(!setup.toggle_trait("lucky", &data, &traits));

    // A bad trait gives points back, so the good one fits now.
    assert!(setup.toggle_trait("weak", &data, &traits));
    assert_eq!(setup.points_left(&data, &traits), 2);
    assert!(setup.toggle_trait("lucky", &data, &traits));
    assert_eq!(setup.points_left(&data, &traits), 1);

    // Dropping a trait refunds it.
    assert!(setup.toggle_trait("strong", &data, &traits));
    assert!(!setup.has_trait("strong"));
    assert_eq!(setup.points_left(&data, &traits), 3);
}

#[test]
fn at_most_max_traits() {
    let (data, traits) = data();
    let mut setup = NewGameSetup::fresh(&data);
    assert!(setup.toggle_trait("weak", &data, &traits));
    assert!(setup.toggle_trait("clumsy", &data, &traits));
    assert!(setup.toggle_trait("strong", &data, &traits));
    assert_eq!(setup.traits.len(), data.max_traits);
    assert!(!setup.can_toggle("lucky", &data, &traits));
}

#[test]
fn validate_rejects_bad_setups() {
    let (data, traits) = data();
    let mut setup = NewGameSetup::fresh(&data);
    assert!(setup.validate(&data, &traits).is_ok());

    setup.profession = "nobody".to_string();
    assert!(setup.validate(&data, &traits).is_err());

    let mut setup = NewGameSetup::fresh(&data);
    setup.traits = vec!["strong".into(), "strong".into()];
    assert!(setup.validate(&data, &traits).is_err());

    let mut setup = NewGameSetup::fresh(&data);
    setup.traits = vec!["strong".into(), "lucky".into()];
    // 2 + 1 = 3 points but only 2 to spend.
    assert!(setup.validate(&data, &traits).is_err());
}

#[test]
fn kit_boost_and_effects_apply() {
    let (data, traits) = data();
    let mut setup = NewGameSetup::fresh(&data);
    assert_eq!(setup.profession, "medic");
    setup.traits = vec!["weak".into(), "clumsy".into()];
    let plan = start_plan(&data, &traits, &setup).expect("plan");
    assert_eq!(
        plan.kit,
        vec![("bandage".to_string(), 4), ("medkit".to_string(), 1)]
    );
    assert_eq!(plan.dollars, 50);
    assert_eq!(plan.skill_xp, vec![("medicine".to_string(), 300.0)]);
    // 0.9 * 0.95 and 0.9 * 1.0
    assert!((plan.effects.move_speed_mul - 0.855).abs() < 1e-5);
    assert!((plan.effects.max_health_mul - 0.9).abs() < 1e-5);
    assert!((plan.effects.loot_mul - 1.0).abs() < 1e-5);
}

#[test]
fn setup_and_state_save_roundtrip() {
    let (data, traits) = data();
    let mut setup = NewGameSetup::fresh(&data);
    setup.traits = vec!["weak".into()];
    setup.sandbox.season = "winter".to_string();
    setup.sandbox.day_length_min = 2.0;
    let saved = setup.to_save();
    assert_eq!(NewGameSetup::from_save(&saved), setup);
    assert!(setup.validate(&data, &traits).is_ok());

    let state = ProfessionState::from_setup(setup.clone());
    let saved_state = state.to_save();
    let mut back = ProfessionState::new();
    back.from_save(&saved_state);
    assert_eq!(back.setup(), Some(&setup));

    // Broken data does not panic and keeps the world playable.
    let mut broken = ProfessionState::new();
    broken.from_save(&serde_json::json!("not a setup"));
    assert_eq!(broken, ProfessionState::new());
}
