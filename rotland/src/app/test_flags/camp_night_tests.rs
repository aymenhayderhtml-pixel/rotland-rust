//! Unit tests for `--camp-night=`, `--wall-hp=` and `CampNightRun` (R58-01).


use super::camp_night::{start_wall_frac, CampNightFlag, CampNightRun};

#[test]
fn camp_night_flag_parse_accepts_any_case_and_rejects_other() {
    assert_eq!(CampNightFlag::parse("warn"), Some(CampNightFlag::Warn));
    assert_eq!(CampNightFlag::parse("PROBE"), Some(CampNightFlag::Probe));
    assert_eq!(CampNightFlag::parse(" Siege "), Some(CampNightFlag::Siege));
    assert_eq!(CampNightFlag::parse("Breach"), Some(CampNightFlag::Breach));
    assert_eq!(CampNightFlag::parse("SIEGE_VIEW"), Some(CampNightFlag::SiegeView));
    assert_eq!(CampNightFlag::parse("night"), None);

    for flag in [
        CampNightFlag::Warn,
        CampNightFlag::Probe,
        CampNightFlag::Siege,
        CampNightFlag::Breach,
        CampNightFlag::SiegeView,
    ] {
        assert_eq!(CampNightFlag::parse(flag.key()), Some(flag));
    }
}

#[test]
fn camp_night_flag_start_wall_frac_and_new_rules() {
    assert_eq!(start_wall_frac(Some(CampNightFlag::Breach), None), Some(0.05));
    assert_eq!(start_wall_frac(Some(CampNightFlag::Breach), Some(0.4)), Some(0.4));
    assert_eq!(start_wall_frac(Some(CampNightFlag::Siege), None), None);
    assert_eq!(start_wall_frac(Some(CampNightFlag::Siege), Some(0.7)), Some(0.7));

    assert!(CampNightRun::new(CampNightFlag::Warn).is_none());
    assert!(CampNightRun::new(CampNightFlag::SiegeView).is_none());
    assert!(CampNightRun::new(CampNightFlag::Probe).is_some());
    assert!(CampNightRun::new(CampNightFlag::Siege).is_some());
    assert!(CampNightRun::new(CampNightFlag::Breach).is_some());
}

#[test]
fn camp_night_flag_siege_timeout_fails_with_no_attack() {
    let mut run = CampNightRun::new(CampNightFlag::Siege).unwrap();
    run.step(150.0, false, 0, 500.0, 500.0, true);
    assert!(run.is_done());
    let err = run.verdict().unwrap_err();
    assert!(err.contains("no attack"), "got {err}");
    let lines = run.report();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|l| l.starts_with("camp night:")));
    assert!(lines[1].starts_with("camp night: FAIL: no attack"));
}

#[test]
fn camp_night_flag_siege_passes_after_drop_and_repair() {
    let mut run = CampNightRun::new(CampNightFlag::Siege).unwrap();
    run.step(1.0, true, 12, 500.0, 500.0, true);
    assert!(!run.wants_repair());
    run.step(1.0, true, 22, 460.0, 500.0, true);
    assert!(!run.wants_repair(), "drop under 10% must not ask repair");
    run.step(1.0, true, 22, 440.0, 500.0, true);
    assert!(run.wants_repair());
    assert!(!run.is_done());

    run.note_repair(440.0, 565.0);
    assert!(!run.wants_repair());
    assert!(run.is_done());
    assert_eq!(run.verdict(), Ok(()));

    let lines = run.report();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|l| l.starts_with("camp night:")));
    assert_eq!(lines[1], "camp night: PASS");
}

#[test]
fn camp_night_flag_probe_passes_when_attack_ends_without_breach() {
    let mut run = CampNightRun::new(CampNightFlag::Probe).unwrap();
    run.step(1.0, false, 0, 500.0, 500.0, true);
    assert!(!run.is_done());
    run.step(1.0, true, 6, 495.0, 500.0, true);
    assert!(!run.is_done());
    run.step(1.0, false, 0, 495.0, 500.0, true);
    assert!(run.is_done());
    assert_eq!(run.verdict(), Ok(()));
}

#[test]
fn camp_night_flag_breach_needs_traders_closed() {
    let mut run = CampNightRun::new(CampNightFlag::Breach).unwrap();
    run.step(1.0, true, 10, 25.0, 500.0, true);
    run.step(1.0, true, 10, 0.0, 500.0, true);
    assert!(run.breached_seen);
    assert!(!run.is_done());
    assert!(run.verdict().is_err());

    run.step(1.0, true, 10, 0.0, 500.0, false);
    assert!(run.traders_closed_seen);
    assert!(run.is_done());
    assert_eq!(run.verdict(), Ok(()));
}
