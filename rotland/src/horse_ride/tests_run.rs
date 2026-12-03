//! Tests of the scripted camp -> town run's route rules (R52-07c). Names contain `ride_play`.

use game::horses::ride::{Gait, RideConfig};
use game::horses::ride_run::RunConfig;
use glam::{Vec2, Vec3};

use super::run::{RideRun, RunPhase};
use super::run_route::{route_keys, steer};
use super::tests::sim_with_horse;

/// One frame of `dt` seconds with the run and no wet ground.
fn no_wet(_: Vec3) -> (bool, bool) {
    (false, false)
}

#[test]
fn ride_play_run_limits_come_from_the_json() {
    let cfg = RideConfig::from_repo().expect("data/horse_ride.json loads");
    assert_eq!(cfg.run.limit_s, 1200.0, "the owner's run limit is 1200 s");
    assert_eq!(cfg.run.stuck_s, 60.0, "fail after 60 s without the best distance improving");
    assert_eq!(cfg.run.avoid_deg, 60.0, "steer 60 deg aside");
    assert_eq!(cfg.run, RunConfig::default(), "the json and the code defaults agree");
}

#[test]
fn ride_play_run_gaits_gallop_at_80_walk_below_20_trot_otherwise() {
    // Full stamina starts a gallop; a gallop keeps going down to 20
    assert_eq!(route_keys(100.0, Gait::Idle, 20.0, 80.0), (true, false));
    assert_eq!(route_keys(50.0, Gait::Gallop, 20.0, 80.0), (true, false), "a gallop goes on while stamina lasts");
    assert_eq!(route_keys(50.0, Gait::Trot, 20.0, 80.0), (false, false), "trot between 20 and 80");
    assert_eq!(route_keys(79.9, Gait::Trot, 20.0, 80.0), (false, false), "not a gallop below 80 when not galloping");
    // Below 20 the horse walks to recover
    assert_eq!(route_keys(19.0, Gait::Gallop, 20.0, 80.0), (false, true), "walk below 20");
    assert_eq!(route_keys(0.0, Gait::Walk, 20.0, 80.0), (false, true));
}

#[test]
fn ride_play_run_steer_turns_towards_the_town_and_aside() {
    // Facing -Z (yaw 0), the town straight ahead: no turn
    let straight = steer(Vec3::ZERO, 0.0, Vec2::new(0.0, -100.0), 0.0, 0.05);
    assert!(!straight.turn_left && !straight.turn_right, "dead ahead: no turn");
    // A 60 deg offset to the left is a left turn (A), and the other side is D
    let left = steer(Vec3::ZERO, 0.0, Vec2::new(0.0, -100.0), 60f32.to_radians(), 0.05);
    assert!(left.turn_left && !left.turn_right, "a positive offset turns left");
    let right = steer(Vec3::ZERO, 0.0, Vec2::new(0.0, -100.0), -60f32.to_radians(), 0.05);
    assert!(right.turn_right && !right.turn_left, "a negative offset turns right");
}

#[test]
fn ride_play_run_stalled_horse_steers_60_deg_aside_then_back_with_longer_repeats() {
    let cfg = RideConfig::default();
    // A horse that does not move, facing the town: the run must steer aside on its own
    let sim = sim_with_horse(0.0, true);
    let mut run = RideRun::new(Vec2::new(0.0, -100.0));
    run.step(0.1, &sim, true, &cfg, &no_wet);
    assert_eq!(run.phase, RunPhase::Ride, "mounted: the run rides");
    // Record the turns as (left?, seconds) runs
    let mut runs: Vec<(bool, f32)> = Vec::new();
    let mut cur: Option<(bool, f32)> = None;
    for _ in 0..(12.0 / 0.1) as usize {
        let plan = run.step(0.1, &sim, true, &cfg, &no_wet);
        let side = if plan.turn_left {
            Some(true)
        } else if plan.turn_right {
            Some(false)
        } else {
            None
        };
        cur = match (side, cur) {
            (Some(s), Some((c, t))) if s == c => Some((c, t + 0.1)),
            (Some(s), prev) => {
                if let Some(p) = prev {
                    runs.push(p);
                }
                Some((s, 0.1))
            }
            (None, prev) => {
                if let Some(p) = prev {
                    runs.push(p);
                }
                None
            }
        };
    }
    if let Some(p) = cur {
        runs.push(p);
    }
    assert!(runs.len() >= 2, "two steer asides in 12 s: {runs:?}");
    assert!(runs[0].0, "the first steer aside is to the left");
    assert!(!runs[1].0, "the second is to the right (sides alternate)");
    assert!(runs[0].1 >= 1.9 && runs[0].1 <= 2.2, "the first lasts about 2 s: {runs:?}");
    assert!(runs[1].1 > runs[0].1, "a repeat is longer: {runs:?}");
}

#[test]
fn ride_play_run_fails_after_60_s_without_progress() {
    let cfg = RideConfig::default();
    let sim = sim_with_horse(0.0, true);
    let mut run = RideRun::new(Vec2::new(0.0, -100.0));
    run.step(0.1, &sim, true, &cfg, &no_wet);
    let mut frames = 0;
    while !run.is_done() && frames < 2000 {
        run.step(0.1, &sim, true, &cfg, &no_wet);
        frames += 1;
    }
    assert!(run.is_done(), "a horse that never moves ends the run");
    let why = run.fail.clone().unwrap_or_default();
    assert_eq!(why, "the horse made no progress for 60 s", "the failure names the rule");
    assert!(run.elapsed > 60.0 && run.elapsed < 62.0, "about 60 s: {}", run.elapsed);
}

#[test]
fn ride_play_run_mounts_then_gallops_at_full_stamina() {
    let cfg = RideConfig::default();
    let mut sim = sim_with_horse(0.0, true);
    let mut run = RideRun::new(Vec2::new(400.0, 0.0));
    let plan = run.step(0.1, &sim, false, &cfg, &no_wet);
    assert!(plan.press_e, "the first frame presses E to mount");
    assert_eq!(run.phase, RunPhase::Mount);
    run.step(0.1, &sim, true, &cfg, &no_wet);
    assert_eq!(run.phase, RunPhase::Ride, "mounted: the run rides");
    let plan = run.step(0.1, &sim, true, &cfg, &no_wet);
    assert!(plan.forward && plan.sprint && !plan.walk, "full stamina: W + Shift");
    assert!(plan.turn_right && !plan.turn_left, "the town is to the horse's right (+X), so D");
    sim.ride.stamina = 50.0;
    let plan = run.step(0.1, &sim, true, &cfg, &no_wet);
    assert!(plan.forward && !plan.sprint && !plan.walk, "50 stamina: trot");
}
