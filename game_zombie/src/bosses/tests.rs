//! Tests for boss phases, damage rules and ability timing.

use super::*;

fn load() -> BossConfig {
    BossConfig::load_default().expect("data/bosses.json loads")
}

#[test]
fn config_has_one_boss_per_place() {
    let cfg = load();
    for place in ["stadium", "mine", "hospital", "bunker"] {
        assert!(cfg.for_place(place).is_some(), "no boss for {place}");
    }
    assert_eq!(cfg.bosses.len(), 4);
}

#[test]
fn config_rejects_bad_phase_order() {
    let text = r#"{"bosses":[{"id":"x","place":"p","name":"X","base_kind":"brute","scale":2.0,
        "tint":[1,1,1],"max_health":10,"unique_item":"i","journal_id":"j",
        "phases":[{"below_frac":1.0},{"below_frac":0.3},{"below_frac":0.6}]}]}"#;
    assert!(BossConfig::from_json(text).is_err());
}

#[test]
fn phase_switches_at_thresholds() {
    let cfg = load();
    let def = cfg.by_id("stadium_brute").unwrap();
    assert_eq!(phase_index_for(def, 1.0), 0);
    assert_eq!(phase_index_for(def, 0.7), 0);
    assert_eq!(phase_index_for(def, 0.6), 1);
    assert_eq!(phase_index_for(def, 0.3), 1);
    assert_eq!(phase_index_for(def, 0.25), 2);
    assert_eq!(phase_index_for(def, 0.0), 2);
}

#[test]
fn phases_only_move_forward() {
    let cfg = load();
    let def = cfg.by_id("stadium_brute").unwrap();
    let mut b = BossState::new(def);
    // 50% damage: health 0.5 is below the 0.6 line, so phase 1
    b.apply_hit(def, 900.0 * 0.5, false, false);
    assert_eq!(b.phase_index(), 1);
    // health 0.2 is below the 0.25 line, so phase 2
    b.apply_hit(def, 900.0 * 0.3, false, false);
    assert_eq!(b.phase_index(), 2);
    // a later state never goes back to an earlier phase
    b.apply_hit(def, 1.0, false, false);
    assert_eq!(b.phase_index(), 2);
}

#[test]
fn juggernaut_ignores_plain_front_hits_mostly() {
    let cfg = load();
    let def = cfg.by_id("bunker_juggernaut").unwrap();
    let mut b = BossState::new(def);
    let front = b.apply_hit(def, 100.0, false, false);
    let back = b.apply_hit(def, 100.0, true, false);
    let ap = b.apply_hit(def, 100.0, false, true);
    assert!((front.dealt - 10.0).abs() < 1e-3, "front {}", front.dealt);
    assert!((back.dealt - 200.0).abs() < 1e-3, "back {}", back.dealt);
    assert!((ap.dealt - 100.0).abs() < 1e-3, "ap {}", ap.dealt);
}

#[test]
fn armor_piercing_beats_plate_from_any_side() {
    let cfg = load();
    let def = cfg.by_id("bunker_juggernaut").unwrap();
    assert_eq!(hit_multiplier(&def.armor, false, true), def.armor.ap_mult);
    assert_eq!(hit_multiplier(&def.armor, true, true), def.armor.ap_mult);
}

#[test]
fn killing_blow_sets_dead_and_later_hits_do_nothing() {
    let cfg = load();
    let def = cfg.by_id("hospital_matron").unwrap();
    let mut b = BossState::new(def);
    let first = b.apply_hit(def, def.max_health, false, false);
    assert!(first.killed);
    assert!(b.is_dead());
    let again = b.apply_hit(def, 50.0, false, false);
    assert_eq!(again, HitOutcome { dealt: 0.0, killed: false });
    assert!(b.tick(def, 1.0, 10.0).is_empty());
}

#[test]
fn charge_needs_range_and_cooldown() {
    let cfg = load();
    let def = cfg.by_id("stadium_brute").unwrap();
    let mut b = BossState::new(def);
    // Too close for a charge: no charge, and stomp is not in phase 0.
    assert!(b.tick(def, 0.1, 2.0).is_empty());
    let acts = b.tick(def, 0.1, 12.0);
    assert!(matches!(acts.as_slice(), [BossAction::Charge { .. }]));
    // Cooldown blocks a second charge straight away.
    assert!(b.tick(def, 0.1, 12.0).is_empty());
}

#[test]
fn matron_screams_on_cooldown_and_heals_in_phase_one() {
    let cfg = load();
    let def = cfg.by_id("hospital_matron").unwrap();
    let mut b = BossState::new(def);
    let first = b.tick(def, 0.1, 30.0);
    assert!(first.iter().any(|a| matches!(a, BossAction::CallZombies { .. })));
    let again = b.tick(def, 0.1, 30.0);
    assert!(!again.iter().any(|a| matches!(a, BossAction::CallZombies { .. })));
    b.apply_hit(def, def.max_health * 0.5, false, false);
    let healing = b.tick(def, 0.5, 30.0);
    assert!(healing.iter().any(|a| matches!(a, BossAction::Heal { .. })));
}

#[test]
fn crawler_king_burrows_only_when_far() {
    let cfg = load();
    let def = cfg.by_id("mine_crawler_king").unwrap();
    let mut far = BossState::new(def);
    assert!(far.tick(def, 0.1, 50.0).iter().any(|a| matches!(a, BossAction::Burrow { .. })));
    let mut near = BossState::new(def);
    assert!(!near.tick(def, 0.1, 3.0).iter().any(|a| matches!(a, BossAction::Burrow { .. })));
}
