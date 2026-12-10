//! Unit tests for water safety, the gas mask, its filter and the data file.

use super::*;

fn repo_cfg() -> HygieneConfig {
    HygieneConfig::from_repo().expect("data/hygiene.json must load")
}

#[test]
fn dirty_water_is_clean_near_fire_or_with_a_filter() {
    assert_eq!(drink_outcome(DIRTY_WATER_ITEM, false, false), DrinkOutcome::Risky);
    assert_eq!(drink_outcome(DIRTY_WATER_ITEM, true, false), DrinkOutcome::Boil);
    assert_eq!(drink_outcome(DIRTY_WATER_ITEM, false, true), DrinkOutcome::Filtered);
    // Clean water keeps the normal drink rules.
    assert_eq!(drink_outcome("water_bottle", false, false), DrinkOutcome::NotWater);
    assert_eq!(drink_outcome(BOILED_WATER_ITEM, false, false), DrinkOutcome::NotWater);
}

#[test]
fn mask_filter_drains_while_worn_and_blocks_toxic_air() {
    let cfg = repo_cfg();
    let mut h = HygieneState::new();
    // No mask: the badlands air hurts.
    assert!(h.tick(1.0, true, &cfg).toxic_damage > 0.0);
    // Mask on: no damage, and the filter drains.
    h.toggle_mask();
    let before = h.filter_frac();
    let tick = h.tick(1.0, true, &cfg);
    assert_eq!(tick.toxic_damage, 0.0);
    assert!(h.filter_frac() < before);
}

#[test]
fn filter_only_drains_while_the_mask_is_worn() {
    let cfg = repo_cfg();
    let mut h = HygieneState::new();
    let _ = h.tick(10.0, false, &cfg);
    assert_eq!(h.filter_frac(), 1.0);
}

#[test]
fn an_empty_filter_stops_protecting() {
    let cfg = repo_cfg();
    let mut h = HygieneState::new();
    h.toggle_mask();
    // Drain it dry (a long time, outside the badlands).
    let _ = h.tick(100_000.0, false, &cfg);
    assert_eq!(h.filter_frac(), 0.0);
    assert!(h.tick(1.0, true, &cfg).toxic_damage > 0.0);
    // A new filter protects again.
    assert!(h.refill_filter());
    assert_eq!(h.tick(1.0, true, &cfg).toxic_damage, 0.0);
}

#[test]
fn save_round_trip_keeps_the_mask_and_filter() {
    let mut h = HygieneState::new();
    h.toggle_mask();
    let _ = h.tick(120.0, false, &repo_cfg());
    let mut back = HygieneState::new();
    back.from_save(&h.to_save());
    assert_eq!(back.mask_worn(), h.mask_worn());
    assert!((back.filter_frac() - h.filter_frac()).abs() < 1e-6);
}

#[test]
fn repo_config_has_sane_numbers() {
    let cfg = repo_cfg();
    assert!((0.0..=1.0).contains(&cfg.dirty_water_sick_chance));
    assert!(cfg.filter_drain_per_sec > 0.0);
    assert!(cfg.badlands_damage_per_sec > 0.0);
    assert!((0.0..=1.0).contains(&cfg.mask_protection));
    assert_ne!(cfg.gas_mask_item, cfg.mask_filter_item);
}
