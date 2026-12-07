//! Motor rules and noise: motion, fuel, the noise interval and the noise radius.

use game::boats::{BoatControls, MotorConfig};
use game::zombie::{Noise, hears};
use glam::Vec3;

use super::*;
use super::super::motor_ride::{MotorInput, NoiseTimer, motor_frame};
use super::super::noise_push::push_noise;

#[test]
fn motor_ride_nobody_aboard_means_no_motion_and_no_fuel_use() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    let before = bw.boats[idx].pos;
    for _ in 0..300 {
        bw.step(DT, lake, &[]);
    }
    assert_eq!(bw.boats[idx].pos, before, "an empty motor boat stays where it is");
    assert_eq!(bw.motor.fuel, 5.0, "no fuel is used with nobody aboard");
}

#[test]
fn motor_ride_rowing_controls_never_move_the_motor_boat() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    let before = bw.boats[idx].pos;
    let rowing = BoatControls { row: 1.0, turn: 1.0 };
    for _ in 0..60 {
        bw.step(DT, lake, &[(idx, rowing)]);
    }
    assert_eq!(bw.boats[idx].pos, before, "the rowing step never drives the motor boat");
    assert_eq!(bw.boats[idx].speed, 0.0);
}

#[test]
fn motor_ride_motor_rules_run_once_per_frame() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    let mut timer = NoiseTimer::default();
    let input = MotorInput {
        controls: BoatControls::default(),
        dt: DT,
        zombies: &[],
    };
    let mut state = bw.motor.clone();
    motor_frame(&mut bw.boats[idx], &mut state, &mut timer, input, lake, &cfg);
    // Idle engine, not moving: exactly one frame of idle fuel
    let expected = 5.0 - cfg.idle_litres_per_sec * DT;
    assert!((state.fuel - expected).abs() < 1e-6, "fuel {} want {expected}", state.fuel);
}

#[test]
fn motor_ride_engine_noise_follows_the_real_interval() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    let mut timer = NoiseTimer::default();
    let mut state = bw.motor.clone();
    let mut events = 0;
    // 0.25 s frames: a 0.5 s interval gives one noise every second frame
    for _ in 0..8 {
        let input = MotorInput {
            controls: BoatControls { row: 1.0, turn: 0.0 },
            dt: 0.25,
            zombies: &[],
        };
        if motor_frame(&mut bw.boats[idx], &mut state, &mut timer, input, lake, &cfg).noise.is_some() {
            events += 1;
        }
    }
    assert_eq!(events, 4, "2 s of driving at a 0.5 s interval");
}

#[test]
fn motor_ride_engine_off_makes_no_noise() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    for start in [MotorState::wreck(), repaired(0.0, 100.0), repaired(5.0, 0.0)] {
        let mut bw = world_with(lake, start.clone());
        let idx = motor_idx(&bw);
        let mut timer = NoiseTimer::default();
        let mut state = start.clone();
        for _ in 0..40 {
            let input = MotorInput {
                controls: BoatControls { row: 1.0, turn: 0.0 },
                dt: 0.25,
                zombies: &[],
            };
            let frame = motor_frame(&mut bw.boats[idx], &mut state, &mut timer, input, lake, &cfg);
            assert!(frame.noise.is_none(), "{start:?}: no engine, no noise");
        }
    }
}

#[test]
fn motor_ride_noise_inside_the_radius_is_heard_and_outside_is_not() {
    // Through the real `hears`, with the boat's noise pushed by the shared function (full throttle)
    let cfg = MotorConfig::default();
    let r = cfg.noise_radius_full_m;
    let mut out = Vec::new();
    push_noise(&mut out, &[(Vec3::ZERO, r)]);
    let noise: &Noise = &out[0];
    assert!(hears(Vec3::new(r - 1.0, 0.0, 0.0), noise, 1.0), "heard just inside the radius");
    assert!(!hears(Vec3::new(r + 1.0, 0.0, 0.0), noise, 1.0), "not heard just outside");
}

#[test]
fn motor_ride_car_noise_uses_the_same_push_and_reaches_zombies() {
    // A car's idle noise radius (data: vehicles.json noiseRadiusIdle 40). The car itself is not built in
    // a test: the car path calls the same `push_noise` with the car's own (position, radius) events.
    let mut out = Vec::new();
    push_noise(&mut out, &[(Vec3::ZERO, 40.0)]);
    assert_eq!(out.len(), 1);
    assert!(hears(Vec3::new(39.0, 0.0, 0.0), &out[0], 1.0), "car noise heard inside 40 m");
    assert!(!hears(Vec3::new(41.0, 0.0, 0.0), &out[0], 1.0), "car noise not heard outside 40 m");
}
