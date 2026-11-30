//! Motor boat engine noise through the real `hears` (R50-06b1). Named `motor_ride_*`.

use game::boats::{MotorConfig, MotorState, motor_noise};
use game::zombie::{Noise, hears};
use glam::Vec3;

fn running() -> MotorState {
    MotorState {
        repaired: true,
        health: 100.0,
        fuel: 5.0,
        found: true,
    }
}

/// Noise `(position, radius)` heard by a zombie `d` metres away along x.
fn heard_at(noise: (Vec3, f32), d: f32) -> bool {
    let n = Noise {
        position: noise.0,
        radius: noise.1,
    };
    hears(Vec3::new(d, 0.0, 0.0), &n, 1.0)
}

#[test]
fn motor_ride_full_throttle_noise_is_heard_inside_and_not_outside() {
    let cfg = MotorConfig::default();
    let n = motor_noise(&running(), 1.0, Vec3::ZERO, &cfg).expect("engine running");
    assert_eq!(n.1, cfg.noise_radius_full_m);
    assert!(heard_at(n, n.1 - 1.0), "a zombie 1 m inside the full radius hears it");
    assert!(!heard_at(n, n.1 + 1.0), "a zombie 1 m outside the full radius does not");
}

#[test]
fn motor_ride_idle_noise_is_heard_inside_and_not_outside_its_smaller_radius() {
    let cfg = MotorConfig::default();
    let n = motor_noise(&running(), 0.0, Vec3::ZERO, &cfg).expect("engine idles");
    assert_eq!(n.1, cfg.noise_radius_idle_m);
    assert!(n.1 < cfg.noise_radius_full_m, "idle is quieter than full throttle");
    assert!(heard_at(n, n.1 - 1.0), "inside the idle radius: heard");
    assert!(!heard_at(n, n.1 + 1.0), "outside the idle radius: not heard");
}

#[test]
fn motor_ride_engine_off_makes_no_noise() {
    let cfg = MotorConfig::default();
    let no_fuel = MotorState { fuel: 0.0, ..running() };
    let broken = MotorState { health: 0.0, ..running() };
    assert_eq!(motor_noise(&MotorState::wreck(), 1.0, Vec3::ZERO, &cfg), None, "wreck");
    assert_eq!(motor_noise(&no_fuel, 1.0, Vec3::ZERO, &cfg), None, "no fuel");
    assert_eq!(motor_noise(&broken, 1.0, Vec3::ZERO, &cfg), None, "broken engine");
}
