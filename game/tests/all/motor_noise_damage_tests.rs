//! motor noise damage tests.

use crate::motor_boat_tests_common::*;

#[test]
fn motor_noise_only_when_engine_runs() {
    let cfg = MotorConfig::default();
    let pos = Vec3::new(1.0, 0.0, 2.0);
    assert!(motor_noise(&running(), 1.0, pos, &cfg).is_some());
    let wreck = MotorState::wreck();
    let no_fuel = MotorState { fuel: 0.0, ..running() };
    let broken = MotorState { health: 0.0, ..running() };
    assert!(motor_noise(&wreck, 1.0, pos, &cfg).is_none());
    assert!(motor_noise(&no_fuel, 1.0, pos, &cfg).is_none());
    assert!(motor_noise(&broken, 1.0, pos, &cfg).is_none());
}

#[test]
fn motor_noise_radius_grows_with_throttle() {
    let cfg = MotorConfig::default();
    let pos = Vec3::ZERO;
    let (p0, idle) = motor_noise(&running(), 0.0, pos, &cfg).expect("engine on");
    let (_, full) = motor_noise(&running(), 1.0, pos, &cfg).expect("engine on");
    assert_eq!(p0, pos);
    assert!((idle - cfg.noise_radius_idle_m).abs() < 1e-5);
    assert!((full - cfg.noise_radius_full_m).abs() < 1e-5);
    assert!(idle < full);
}

#[test]
fn motor_damage_zombies_scale_with_time() {
    let cfg = MotorConfig::default();
    let one = zombie_damage(0.5, &cfg);
    let two = zombie_damage(1.0, &cfg);
    assert!((one - cfg.zombie_damage_per_sec * 0.5).abs() < 1e-5);
    assert!((two - 2.0 * one).abs() < 1e-5);
}

#[test]
fn motor_damage_bump_needs_hard_speed() {
    let cfg = MotorConfig::default();
    assert_eq!(bump_damage(cfg.bump_speed_mps - 0.1, &cfg), 0.0);
    assert_eq!(bump_damage(cfg.bump_speed_mps, &cfg), cfg.bump_damage);
}

#[test]
fn motor_damage_never_below_zero_and_keeps_repaired() {
    let mut state = running();
    apply_damage(&mut state, 500.0);
    assert_eq!(state.health, 0.0);
    assert!(state.repaired);
    assert!(state.engine_broken());
}
