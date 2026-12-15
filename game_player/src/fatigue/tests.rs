use super::*;

#[test]
fn awake_time_raises_fatigue() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    assert!(!f.tick(&cfg, 0.0, 2.0, false));
    assert!((f.value() - 8.0).abs() < 1e-4);
}

#[test]
fn sprinting_adds_extra() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    f.tick(&cfg, 10.0, 0.0, true);
    assert!((f.value() - 0.2).abs() < 1e-4);
}

#[test]
fn full_fatigue_passes_out_and_clears() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    assert!(f.tick(&cfg, 0.0, 30.0, false));
    assert_eq!(f.value(), 0.0);
    assert_eq!(f.take_pass_out(), Some(2.0));
    assert_eq!(f.take_pass_out(), None);
}

#[test]
fn melee_work_raises_fatigue() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    for _ in 0..4 {
        assert!(!f.add_work(&cfg, cfg.per_melee_swing));
    }
    assert!((f.value() - 2.0).abs() < 1e-4);
}

#[test]
fn mine_work_raises_more_than_a_swing() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    f.add_work(&cfg, cfg.per_mine_hit);
    assert!((f.value() - 1.0).abs() < 1e-4);
    assert!(cfg.per_mine_hit > cfg.per_melee_swing);
}

#[test]
fn work_at_full_passes_out_and_clears() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    f.from_save(Some(&serde_json::json!({ "value": 99.5 })));
    assert!(f.add_work(&cfg, cfg.per_mine_hit));
    assert_eq!(f.value(), 0.0);
    assert_eq!(f.take_pass_out(), Some(2.0));
}

#[test]
fn negative_work_does_nothing() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    f.from_save(Some(&serde_json::json!({ "value": 10.0 })));
    assert!(!f.add_work(&cfg, -5.0));
    assert!((f.value() - 10.0).abs() < 1e-4);
}

#[test]
fn regen_slows_above_threshold() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    assert_eq!(f.regen_multiplier(&cfg), 1.0);
    f.from_save(Some(&serde_json::json!({ "value": 100.0 })));
    assert!((f.regen_multiplier(&cfg) - 0.5).abs() < 1e-4);
    assert!((f.edge_strength(&cfg) - 1.0).abs() < 1e-4);
}

#[test]
fn rest_in_bed_clears_ground_halves() {
    let cfg = FatigueConfig::default();
    let mut f = FatigueState::new();
    f.from_save(Some(&serde_json::json!({ "value": 80.0 })));
    f.rest(&cfg, false);
    assert!((f.value() - 40.0).abs() < 1e-4);
    f.rest(&cfg, true);
    assert_eq!(f.value(), 0.0);
}
