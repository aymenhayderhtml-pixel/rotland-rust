//! Verdict and run-state tests for the `--horse=scare` run (R51-07).

use super::*;

fn good() -> ScareMetrics {
    ScareMetrics {
        horses: 4,
        reared: 1,
        fled: 4,
        living_unfled: 0,
        calm_after_stop_s: Some(3.0),
        fleeing_at_end: 0,
        longest_m: 30.0,
        max_step_m: 0.2,
        max_step_excess: -0.5,
        min_spacing_m: 3.0,
        blocked_hits: 0,
        stopped: true,
        fail: None,
    }
}

fn seen(id: u64, x: f32, fleeing: bool) -> Seen {
    Seen { id, pos: Vec3::new(x, 0.0, 0.0), fleeing, rearing: false, dead: false, blocked: false }
}

#[test]
fn horse_scare_verdict_passes_only_when_every_rule_holds() {
    assert_eq!(verdict(&good()), Ok(()));
}

#[test]
fn horse_scare_verdict_fails_on_each_rule() {
    let cases: Vec<(ScareMetrics, &str)> = vec![
        (ScareMetrics { horses: 0, ..good() }, "no wild horses"),
        (ScareMetrics { stopped: false, ..good() }, "never ran"),
        (ScareMetrics { living_unfled: 1, ..good() }, "never fled"),
        (ScareMetrics { fleeing_at_end: 2, ..good() }, "still fleeing at the end"),
        (ScareMetrics { calm_after_stop_s: Some(10.5), ..good() }, "after the player stopped"),
        (ScareMetrics { longest_m: 101.0, ..good() }, "went 101.0 m"),
        (ScareMetrics { max_step_m: 0.9, max_step_excess: 0.1, ..good() }, "in one frame"),
        (ScareMetrics { min_spacing_m: 2.3, ..good() }, "2.30 m apart"),
        (ScareMetrics { blocked_hits: 3, ..good() }, "water or a building"),
        (ScareMetrics { fail: Some("player downed".into()), ..good() }, "player downed"),
    ];
    for (m, want) in cases {
        let err = verdict(&m).expect_err("must fail");
        assert!(err.contains(want), "'{err}' should mention '{want}'");
    }
}

#[test]
fn horse_scare_calm_exactly_at_the_limit_passes() {
    let m = ScareMetrics { calm_after_stop_s: Some(CALM_LIMIT_S), ..good() };
    assert_eq!(verdict(&m), Ok(()));
}

#[test]
fn horse_scare_one_horse_has_no_spacing_rule() {
    let m = ScareMetrics { horses: 1, min_spacing_m: f32::INFINITY, ..good() };
    assert_eq!(verdict(&m), Ok(()));
}

#[test]
fn horse_scare_sprint_stops_when_the_herd_runs_then_watches_then_ends() {
    let start = vec![seen(1, 0.0, false), seen(2, 4.0, false)];
    let mut run = ScareRun::new(&start, Vec3::new(-25.0, 0.0, 0.0));
    let p = run.plan(Vec3::new(-25.0, 0.0, 0.0), 0.1, false);
    assert!(p.forward && p.sprint, "the player sprints at the herd first");
    let p = run.plan(Vec3::new(-20.0, 0.0, 0.0), 0.1, true);
    assert!(!p.forward && !p.sprint, "the player stops when a horse runs");
    assert_eq!(run.phase, ScarePhase::Watch);
    run.plan(Vec3::new(-20.0, 0.0, 0.0), WATCH_AFTER_STOP_S, false);
    assert_eq!(run.phase, ScarePhase::Done);
}

#[test]
fn horse_scare_sprint_gives_up_after_the_longest_sprint() {
    let start = vec![seen(1, 0.0, false)];
    let mut run = ScareRun::new(&start, Vec3::new(-25.0, 0.0, 0.0));
    for _ in 0..200 {
        run.plan(Vec3::new(-25.0, 0.0, 0.0), 0.1, false);
    }
    assert_eq!(run.phase, ScarePhase::Watch);
    assert!(run.metrics.stopped);
}

#[test]
fn horse_scare_sample_tracks_flee_calm_and_steps() {
    let start = vec![seen(1, 0.0, false), seen(2, 4.0, false)];
    let mut run = ScareRun::new(&start, Vec3::new(-25.0, 0.0, 0.0));
    run.plan(Vec3::new(-25.0, 0.0, 0.0), 0.1, false);
    run.sample(&[seen(1, 0.0, true), seen(2, 4.0, true)], 0.1);
    run.plan(Vec3::new(-20.0, 0.0, 0.0), 0.1, true);
    run.sample(&[seen(1, 0.5, true), seen(2, 4.5, true)], 0.1);
    run.sample(&[seen(1, 1.0, false), seen(2, 5.0, false)], 0.1);
    let m = &run.metrics;
    assert_eq!(m.horses, 2);
    assert_eq!(m.fled, 2);
    assert_eq!(m.living_unfled, 0);
    assert_eq!(m.fleeing_at_end, 0);
    assert!((m.max_step_m - 0.5).abs() < 1e-5);
    assert!((m.min_spacing_m - 4.0).abs() < 1e-5);
    assert!((m.longest_m - 1.0).abs() < 1e-5);
    assert_eq!(m.calm_after_stop_s, Some(0.0), "the last flee frame was at the stop");
}

#[test]
fn horse_scare_a_horse_never_seen_counts_as_unfled() {
    let start = vec![seen(1, 0.0, false), seen(2, 4.0, false)];
    let mut run = ScareRun::new(&start, Vec3::new(-25.0, 0.0, 0.0));
    run.plan(Vec3::new(-25.0, 0.0, 0.0), 0.1, false);
    run.sample(&[seen(1, 0.0, true)], 0.1);
    assert_eq!(run.metrics.living_unfled, 1);
}

#[test]
fn horse_scare_step_over_nine_metres_a_second_is_a_fault() {
    let start = vec![seen(1, 0.0, false)];
    let mut run = ScareRun::new(&start, Vec3::new(-25.0, 0.0, 0.0));
    run.plan(Vec3::new(-25.0, 0.0, 0.0), 0.1, false);
    run.sample(&[seen(1, 0.0, true)], 0.1);
    run.sample(&[seen(1, 1.2, true)], 0.1);
    assert!(run.metrics.max_step_excess > 0.0, "1.2 m in 0.1 s is over 9.9 m/s");
    assert!(verdict(&run.metrics).is_err());
}
