use super::run::{RunPhase, TameRun};

#[test]
fn horse_tame_run_verdict_passes_only_inside_all_the_rules() {
    let mut run = TameRun::new(1, 1, 5);
    run.phase = RunPhase::Done;
    run.tame_secs = Some(75.0);
    run.food_left = 2;
    run.twin_gone = true;
    run.follow_m = 20.0;
    assert_eq!(run.verdict(), Ok(()));
    assert_eq!(run.report()[1], "horse tame: PASS");

    run.tame_secs = Some(55.0);
    assert!(run.verdict().unwrap_err().contains("need 60-120 s"));
    run.tame_secs = Some(75.0);
    run.food_left = 1;
    assert!(run.verdict().unwrap_err().contains("need exactly 3"));
    run.food_left = 2;
    run.twin_gone = false;
    assert!(run.verdict().is_err());
    run.twin_gone = true;
    run.follow_m = 5.0;
    assert!(run.verdict().unwrap_err().contains("need 15 m"));
    assert!(run.report()[1].starts_with("horse tame: FAIL: "));
}
