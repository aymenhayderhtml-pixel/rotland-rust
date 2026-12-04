//! Unit tests for `PenRun`, the pure judge for `--pen-run=horse|dog` (R59-04).

use super::pen_run::{PenRun, RUN_LIMIT_S};
use super::squad_flags::PenAnimal;

const DT: f32 = 0.5;

/// One frame of the run: attack and inside-pen flags, bitten flag, and the animal's HP (max 100).
fn frame(run: &mut PenRun, attack: bool, inside: bool, bitten: bool, hp: f32) {
    run.step(DT, attack, inside, bitten, hp, 100.0);
}

#[test]
fn squad_flag_pen_run_passes_full_cycle() {
    let mut run = PenRun::new(PenAnimal::Horse);
    frame(&mut run, true, false, false, 20.0);
    frame(&mut run, true, true, false, 30.0);
    frame(&mut run, true, true, false, 60.0);
    frame(&mut run, false, false, false, 60.0);
    assert!(run.is_done());
    assert_eq!(run.verdict(), Ok(()));
    let lines = run.report();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("pen run: animal=horse"));
    assert!(lines[0].contains("hp=20->60"));
    assert_eq!(lines[1], "pen run: PASS");
}

#[test]
fn squad_flag_pen_run_fails_when_bitten_inside() {
    let mut run = PenRun::new(PenAnimal::Dog);
    frame(&mut run, true, true, true, 20.0);
    frame(&mut run, true, true, false, 60.0);
    frame(&mut run, false, false, false, 60.0);
    let why = run.verdict().expect_err("bitten must fail");
    assert!(why.contains("bitten inside the pen"), "{why}");
    assert!(run.report()[1].starts_with("pen run: FAIL"));
}

#[test]
fn squad_flag_pen_run_fails_without_attack() {
    let mut run = PenRun::new(PenAnimal::Horse);
    let steps = (RUN_LIMIT_S / DT) as usize + 2;
    for _ in 0..steps {
        frame(&mut run, false, false, false, 100.0);
    }
    assert!(run.is_done());
    let why = run.verdict().expect_err("no attack must fail");
    assert!(why.contains("no attack"), "{why}");
}

#[test]
fn squad_flag_pen_run_no_heal_fails() {
    let mut run = PenRun::new(PenAnimal::Horse);
    frame(&mut run, true, true, false, 20.0);
    frame(&mut run, true, true, false, 20.0);
    frame(&mut run, false, false, false, 20.0);
    let why = run.verdict().expect_err("no heal must fail");
    assert!(why.contains("did not heal"), "{why}");
}

#[test]
fn squad_flag_pen_run_report_two_lines() {
    let mut run = PenRun::new(PenAnimal::Dog);
    frame(&mut run, true, true, false, 10.0);
    let lines = run.report();
    assert_eq!(lines.len(), 2);
    assert!(lines.iter().all(|l| l.starts_with("pen run:")));
}
