//! Hull damage, bumps and fuel: zombie hits, the wade rule, a broken engine, a hard bump and an
//! empty tank.

use game::boats::{BoatControls, MotorConfig};

use super::*;
use super::super::motor_ride::{MotorInput, NoiseTimer, motor_frame};
use super::super::motor_spots::island_beach_spot;

#[test]
fn motor_ride_zombie_on_the_land_next_to_the_hull_damages_it_and_a_far_one_does_not() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let (land, _) = island_beach_spot(lake).unwrap();
    let mut boat = game::boats::Boat {
        id: MOTOR_BOAT_ID.to_string(),
        pos: land,
        yaw: 0.0,
        speed: 0.0,
    };
    // Off the bow: 1 m and 4 m past the hull's end
    let ahead = boat.forward();
    let near = land + ahead * (cfg.hull.hull_half_length_m + 1.0);
    let far = land + ahead * (cfg.hull.hull_half_length_m + 4.0);
    let mut state = repaired(5.0, 100.0);
    let mut timer = NoiseTimer::default();
    let input = MotorInput {
        controls: BoatControls::default(),
        dt: DT,
        zombies: &[far],
    };
    let frame = motor_frame(&mut boat, &mut state, &mut timer, input, lake, &cfg);
    assert_eq!(frame.zombie_hits, 0.0, "a zombie 4 m off does nothing");
    let input = MotorInput {
        controls: BoatControls::default(),
        dt: DT,
        zombies: &[near],
    };
    let frame = motor_frame(&mut boat, &mut state, &mut timer, input, lake, &cfg);
    let want = cfg.zombie_damage_per_sec * DT;
    assert!((frame.zombie_hits - want).abs() < 1e-5, "one zombie in reach: {}", frame.zombie_hits);
    assert!((state.health - (100.0 - want)).abs() < 1e-4, "health {}", state.health);
}

#[test]
fn motor_ride_zombie_reach_follows_the_wade_rule_for_water_depth() {
    // A zombie in the water at the float spot only hits when it can stand there (knee-deep at most)
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let bw = world_with(lake, repaired(5.0, 100.0));
    let mut boat = bw.motor_boat().unwrap().clone();
    let z = boat.pos + boat.forward() * (cfg.hull.hull_half_length_m + 1.0);
    let can_stand = lake.depth_at(z) <= cfg.hull.zombie_wade.max_depth_m;
    let mut state = repaired(5.0, 100.0);
    let mut timer = NoiseTimer::default();
    let input = MotorInput {
        controls: BoatControls::default(),
        dt: DT,
        zombies: &[z],
    };
    let frame = motor_frame(&mut boat, &mut state, &mut timer, input, lake, &cfg);
    assert_eq!(frame.zombie_hits > 0.0, can_stand, "depth {}", lake.depth_at(z));
}

#[test]
fn motor_ride_health_at_zero_breaks_the_engine_and_keeps_the_boat() {
    let mut state = repaired(5.0, 1.0);
    game::boats::apply_damage(&mut state, 50.0);
    assert_eq!(state.health, 0.0);
    assert!(state.repaired, "the boat is still repaired");
    assert!(state.engine_broken(), "the engine is broken");
    // Paddling: no fuel use
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let mut bw = world_with(lake, state.clone());
    let idx = motor_idx(&bw);
    let mut timer = NoiseTimer::default();
    let mut st = state.clone();
    let input = MotorInput {
        controls: BoatControls { row: 1.0, turn: 0.0 },
        dt: DT,
        zombies: &[],
    };
    let frame = motor_frame(&mut bw.boats[idx], &mut st, &mut timer, input, lake, &cfg);
    assert!(!frame.step.engine_on);
    assert_eq!(st.fuel, 5.0, "paddling uses no fuel");
    assert!(frame.noise.is_none());
}

#[test]
fn motor_ride_hard_bump_damages_and_a_soft_bump_does_not() {
    let cfg = MotorConfig::default();
    assert_eq!(game::boats::bump_damage(cfg.bump_speed_mps, &cfg), cfg.bump_damage, "hard bump");
    assert_eq!(game::boats::bump_damage(cfg.bump_speed_mps - 0.1, &cfg), 0.0, "soft bump");
    // Driving at full speed into the shore: one bump, one lot of damage
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    // Face the island (away from the float spot's bow) and drive
    bw.boats[idx].yaw += std::f32::consts::PI;
    bw.boats[idx].speed = cfg.top_speed_mps;
    let mut state = bw.motor.clone();
    let mut timer = NoiseTimer::default();
    let mut bumps = Vec::new();
    for _ in 0..600 {
        let input = MotorInput {
            controls: BoatControls { row: 1.0, turn: 0.0 },
            dt: DT,
            zombies: &[],
        };
        let frame = motor_frame(&mut bw.boats[idx], &mut state, &mut timer, input, lake, &cfg);
        if frame.bump > 0.0 {
            bumps.push(frame.bump);
            break;
        }
    }
    assert_eq!(bumps, vec![cfg.bump_damage], "one hard bump into the shore");
    assert!((state.health - (100.0 - cfg.bump_damage)).abs() < 1e-4, "health {}", state.health);
}

#[test]
fn motor_ride_out_of_fuel_notice_is_raised_once_and_the_boat_coasts_to_stop() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let cfg = MotorConfig::default();
    let mut bw = world_with(lake, repaired(0.01, 100.0));
    let idx = motor_idx(&bw);
    let mut state = bw.motor.clone();
    let mut timer = NoiseTimer::default();
    let mut notices = 0;
    for _ in 0..200 {
        let input = MotorInput {
            controls: BoatControls::default(),
            dt: 0.25,
            zombies: &[],
        };
        if motor_frame(&mut bw.boats[idx], &mut state, &mut timer, input, lake, &cfg)
            .out_of_fuel_notice
        {
            notices += 1;
        }
    }
    assert_eq!(notices, 1, "the notice is raised once");
    assert_eq!(state.fuel, 0.0);
}
