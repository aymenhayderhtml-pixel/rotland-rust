//! Unit tests for camp morale (V10 N3).

use super::*;

fn cfg() -> MoraleConfig {
    MoraleConfig::from_repo().expect("data/camp_morale.json loads")
}

fn one_member(cfg: &MoraleConfig, traits: &[&str]) -> CampMorale {
    let mut roster = CampMorale::default();
    roster.add_member(cfg, "m1", "medic", traits.iter().map(|s| s.to_string()).collect());
    roster
}

fn good_night() -> NightReport {
    NightReport { food_kinds: 3, comfort: true, beds: 1, hungry: false, raided: false, won: true, deaths: 0 }
}

#[test]
fn repo_config_loads_and_validates() {
    let c = cfg();
    assert!(c.trait_def("brave").is_some());
    c.validate().expect("valid");
}

#[test]
fn good_night_raises_and_bad_night_lowers_morale() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    roster.end_night(&c, &good_night(), || 0.99);
    let up = roster.member("m1").unwrap().morale;
    assert!(up > c.start);

    let bad = NightReport { food_kinds: 0, comfort: false, beds: 0, hungry: true, raided: true, won: false, deaths: 1 };
    roster.end_night(&c, &bad, || 0.99);
    assert!(roster.member("m1").unwrap().morale < up);
}

#[test]
fn morale_stays_in_range() {
    let c = cfg();
    let mut roster = one_member(&c, &["cheerful"]);
    for _ in 0..200 {
        roster.end_night(&c, &good_night(), || 0.99);
    }
    let m = roster.member("m1").unwrap();
    assert!(m.morale <= c.max && m.morale >= 0.0);
    assert!((m.morale - c.max).abs() < 0.01);
}

#[test]
fn beds_go_to_first_members() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    roster.add_member(&c, "m2", "medic", Vec::new());
    roster.end_night(&c, &NightReport { beds: 1, ..Default::default() }, || 0.99);
    assert!(roster.member("m1").unwrap().has_bed);
    assert!(!roster.member("m2").unwrap().has_bed);
}

#[test]
fn low_morale_slows_work_and_high_morale_speeds_it() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    let base = work_speed(roster.member("m1").unwrap(), &c);
    roster.members[0].morale = c.low_below - 1.0;
    let slow = work_speed(&roster.members[0], &c);
    roster.members[0].morale = c.high_above + 1.0;
    let fast = work_speed(&roster.members[0], &c);
    assert!(slow < base);
    assert!(fast > base);
}

#[test]
fn traits_change_work_and_guard() {
    let c = cfg();
    let plain = one_member(&c, &[]);
    let brave = one_member(&c, &["brave"]);
    let lazy = one_member(&c, &["lazy"]);
    let p = plain.member("m1").unwrap();
    assert!(guard_skill(brave.member("m1").unwrap(), &c) > guard_skill(p, &c));
    assert!(work_speed(lazy.member("m1").unwrap(), &c) < work_speed(p, &c));
}

#[test]
fn unhappy_member_may_leave_happy_never_does() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    roster.members[0].morale = c.leave_below - 1.0;
    let gone = roster.end_night(&c, &NightReport::default(), || 0.0);
    assert_eq!(gone, vec!["m1".to_string()]);

    let mut happy = one_member(&c, &[]);
    happy.members[0].morale = c.high_above;
    let stay = happy.end_night(&c, &NightReport::default(), || 0.0);
    assert!(stay.is_empty());
    assert_eq!(happy.members.len(), 1);
}

#[test]
fn downed_member_dies_only_when_not_helped_and_unlucky() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    assert!(!roster.resolve_downed(&c, "m1", true, 0.0));
    assert_eq!(roster.members.len(), 1);
    assert!(!roster.resolve_downed(&c, "m1", false, 0.99));
    assert!(roster.resolve_downed(&c, "m1", false, 0.0));
    assert!(roster.members.is_empty());
}

#[test]
fn pick_traits_gives_distinct_ids_in_range() {
    let c = cfg();
    let mut seed = 0.1_f32;
    let mut next = move || {
        seed = (seed * 7.3 + 0.37).fract();
        seed
    };
    for _ in 0..20 {
        let picked = pick_traits(&c, &mut next);
        assert!(picked.len() >= c.traits_min && picked.len() <= c.traits_max);
        let mut sorted = picked.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), picked.len());
    }
}

#[test]
fn dead_member_is_recorded_and_survives_save_load() {
    let c = cfg();
    let mut roster = one_member(&c, &[]);
    roster.down_member("m1", 1.0);
    let died = roster.tick_downed(&c, 1.0, || 0.0);
    assert_eq!(died, vec!["m1".to_string()]);
    assert!(roster.member("m1").is_none());
    assert!(roster.is_dead("m1"));

    let mut back = CampMorale::default();
    back.from_save(&roster.to_save(), &c);
    assert!(back.is_dead("m1"));
    assert!(back.member("m1").is_none());

    let mut old = CampMorale::default();
    old.from_save(&serde_json::json!({ "members": [] }), &c);
    assert!(old.dead.is_empty(), "old saves without the dead list still load");
}

#[test]
fn save_round_trip_and_damaged_value() {
    let c = cfg();
    let roster = one_member(&c, &["grumpy"]);
    let mut back = CampMorale::default();
    back.from_save(&roster.to_save(), &c);
    assert_eq!(back, roster);

    let mut bad = CampMorale::default();
    bad.from_save(&serde_json::json!("nope"), &c);
    assert!(bad.members.is_empty());
}

#[test]
fn summary_line_lists_traits_and_mood() {
    let c = cfg();
    let roster = one_member(&c, &["brave"]);
    let line = member_summary(roster.member("m1").unwrap(), &c);
    assert!(line.contains("Brave"));
    assert!(line.contains("morale 60"));
}
