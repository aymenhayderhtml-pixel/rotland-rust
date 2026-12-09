//! Unit tests for the medical conditions, cures and their data file.

use super::*;

fn repo_cfg() -> MedicalConfig {
    MedicalConfig::from_repo().expect("data/medical.json must load")
}

#[test]
fn bleeding_drains_health_and_a_bandage_cures_it() {
    let mut cfg = repo_cfg();
    cfg.bleeding.bite_chance = 1.0;
    let mut med = MedicalState::new(7);

    let events = med.on_zombie_hit(10.0, &cfg);
    assert!(events.contains(&MedicalEvent::Started(ConditionKind::Bleeding)));
    assert!(med.bleeding() > 0.0);

    let tick = med.update(1.0, &cfg);
    assert!(tick.hp_drain > 0.0);

    let cured = med.apply_cure("bandage", &cfg);
    assert!(cured.treated.contains(&ConditionKind::Bleeding));
    assert_eq!(med.bleeding(), 0.0);
    assert_eq!(med.update(1.0, &cfg).hp_drain, 0.0);
}

#[test]
fn fracture_slows_you_down_until_splinted() {
    let mut cfg = repo_cfg();
    cfg.fracture.fall_chance = 1.0;
    let mut med = MedicalState::new(3);

    let events = med.on_fall(cfg.fracture.full_impact_speed, &cfg);
    assert!(events.contains(&MedicalEvent::Started(ConditionKind::Fracture)));
    assert!(med.move_speed_multiplier(&cfg) < 1.0);

    // Painkillers hide the limp while they last.
    let relief = med.apply_cure("painkillers", &cfg);
    assert!(relief.pain_relief);
    assert_eq!(med.move_speed_multiplier(&cfg), 1.0);
    med.update(1000.0, &cfg);
    assert!(med.move_speed_multiplier(&cfg) < 1.0);

    let cured = med.apply_cure("splint", &cfg);
    assert!(cured.treated.contains(&ConditionKind::Fracture));
    assert_eq!(med.move_speed_multiplier(&cfg), 1.0);
}

#[test]
fn a_slow_fall_never_breaks_a_bone() {
    let mut cfg = repo_cfg();
    cfg.fracture.fall_chance = 1.0;
    let mut med = MedicalState::new(3);
    let events = med.on_fall(cfg.fracture.min_impact_speed * 0.5, &cfg);
    assert!(events.is_empty());
    assert_eq!(med.fracture(), 0.0);
}

#[test]
fn infection_grows_and_drops_max_health_until_antibiotics() {
    let mut cfg = repo_cfg();
    cfg.infection.bite_chance = 1.0;
    let mut med = MedicalState::new(11);

    med.on_zombie_hit(20.0, &cfg);
    assert!(med.infection() > 0.0);
    let before = med.max_health_multiplier(&cfg);
    med.update(30.0, &cfg);
    assert!(med.max_health_multiplier(&cfg) < before);

    let cured = med.apply_cure("antibiotics", &cfg);
    assert!(cured.treated.contains(&ConditionKind::Infection));
    assert_eq!(med.max_health_multiplier(&cfg), 1.0);
}

#[test]
fn raw_food_poisons_and_vomiting_drains_needs() {
    let mut cfg = repo_cfg();
    cfg.food_poisoning.raw_chance = 1.0;
    cfg.food_poisoning.raw_items = vec!["raw_meat".to_string()];
    let mut med = MedicalState::new(5);

    let events = med.on_food("raw_meat", &cfg);
    assert_eq!(
        events,
        vec![MedicalEvent::Started(ConditionKind::FoodPoisoning)]
    );
    assert!(med.food_poisoning_secs() > 0.0);

    let tick = med.update(cfg.food_poisoning.vomit_interval_sec, &cfg);
    assert_eq!(
        tick.vomit,
        Some((
            cfg.food_poisoning.vomit_hunger,
            cfg.food_poisoning.vomit_thirst
        ))
    );

    let cured = med.apply_cure("charcoal_tabs", &cfg);
    assert!(cured.treated.contains(&ConditionKind::FoodPoisoning));
    assert_eq!(med.update(1.0, &cfg).vomit, None);
}

#[test]
fn safe_food_does_not_poison() {
    let cfg = repo_cfg();
    let mut med = MedicalState::new(5);
    assert!(med.on_food("canned_beans", &cfg).is_empty());
    assert_eq!(med.food_poisoning_secs(), 0.0);
}

#[test]
fn cures_only_help_when_the_condition_is_active() {
    let cfg = repo_cfg();
    let med = MedicalState::new(1);
    assert!(!med.cure_would_help("bandage", &cfg));
    assert!(!med.cure_would_help("not_an_item", &cfg));
}

#[test]
fn save_roundtrip_keeps_conditions() {
    let mut cfg = repo_cfg();
    cfg.bleeding.bite_chance = 1.0;
    let mut med = MedicalState::new(99);
    med.on_zombie_hit(10.0, &cfg);
    med.update(5.0, &cfg);

    let json = serde_json::to_value(&med).expect("medical state to json");
    let back: MedicalState = serde_json::from_value(json).expect("medical state from json");
    assert_eq!(med, back);
}
