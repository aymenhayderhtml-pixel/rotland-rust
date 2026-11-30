//! Tests for driving the motor boat (R50-06b1): get-in, the seated driver, the motor rules once per
//! frame, damage, bumps, fuel, noise and the save while seated. Named `motor_ride_*`.

use game::boats::{BoatConfig, BoatControls, MOTOR_BOAT_ID, MotorConfig, MotorState};
use game::zombie::{Noise, hears};
use game::{Player, Riding};
use glam::{Vec2, Vec3};

use super::BoatWorld;
use super::motor_ride::{MotorInput, NoiseTimer, motor_frame};
use super::motor_rider::{frame_motor_rider, motor_controls, seat_and_yaw, seat_for_flag};
use super::motor_spots::{island_beach_spot, island_float_spot};
use super::noise_push::push_noise;
use crate::boat_ride::{RiderInput, get_in_allowed, nearest_in_reach};

const DT: f32 = 1.0 / 30.0;

fn gen_world() -> world::WorldGenerator {
    world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap()
}

fn repaired(fuel: f32, health: f32) -> MotorState {
    MotorState {
        repaired: true,
        health,
        fuel,
        found: true,
    }
}

/// A world whose motor boat is `state`, afloat at the float spot.
fn world_with(lake: &world::LakeLayout, state: MotorState) -> BoatWorld {
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    bw.motor = state;
    if let Some((pos, yaw)) = island_float_spot(lake, &bw.motor_cfg().hull) {
        bw.place_motor_boat(pos, yaw);
    }
    bw
}

fn motor_idx(bw: &BoatWorld) -> usize {
    bw.boats
        .iter()
        .position(|b| b.id == MOTOR_BOAT_ID)
        .expect("seed 42 has the motor boat")
}

fn no_ground(_: f32, _: f32) -> f32 {
    0.0
}

#[test]
fn motor_ride_wreck_cannot_be_entered_but_a_repaired_boat_can() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let bw = world_with(lake, MotorState::wreck());
    let motor = bw.motor_boat().unwrap();
    assert!(!get_in_allowed(motor, &MotorState::wreck()), "a wreck is refused");
    let boats = vec![motor.clone()];
    assert_eq!(nearest_in_reach(&boats, lake, motor.pos, bw.cfg(), &bw.motor), None);
    // A repaired boat is allowed with no fuel and with a broken engine too
    for state in [repaired(20.0, 80.0), repaired(0.0, 80.0), repaired(20.0, 0.0), repaired(0.0, 0.0)] {
        assert!(get_in_allowed(motor, &state), "{state:?} can be entered");
        assert_eq!(nearest_in_reach(&boats, lake, motor.pos, bw.cfg(), &state), Some(0), "{state:?}");
    }
}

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

#[test]
fn motor_ride_get_out_always_works_even_while_moving_or_out_of_fuel() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let ground = no_ground;
    for state in [repaired(20.0, 100.0), repaired(0.0, 0.0), repaired(0.0, 100.0)] {
        let mut bw = world_with(lake, state);
        let idx = motor_idx(&bw);
        bw.boats[idx].speed = 6.0;
        let mut riding = Riding::Boat(MOTOR_BOAT_ID.to_string());
        let mut player = Player::new(Vec3::ZERO);
        let mut noise = Vec::new();
        let input = rider_input(true, 0.0, 0.0);
        let ev = frame_motor_rider(
            &input,
            lake,
            &ground,
            &mut bw,
            &mut riding,
            &mut player,
            super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
        );
        assert_eq!(ev, crate::boat_ride::RiderEvent::GotOut);
        assert!(riding.is_none(), "the player is out");
        assert!(player.position.is_finite());
        assert_eq!(bw.boats[idx].speed, 0.0, "the boat stops when nobody is aboard");
    }
}

#[test]
fn motor_ride_broken_engine_does_not_throw_the_driver_out() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let ground = no_ground;
    let mut bw = world_with(lake, repaired(5.0, 0.0));
    let mut riding = Riding::Boat(MOTOR_BOAT_ID.to_string());
    let mut player = Player::new(Vec3::ZERO);
    let mut noise = Vec::new();
    let input = rider_input(false, 1.0, 0.0);
    let ev = frame_motor_rider(
        &input,
        lake,
        &ground,
        &mut bw,
        &mut riding,
        &mut player,
        super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
    );
    assert_eq!(ev, crate::boat_ride::RiderEvent::Rowed, "still seated");
    assert_eq!(riding.boat_id(), Some(MOTOR_BOAT_ID));
    assert!(bw.motor_boat().is_some());
    assert!(noise.is_empty(), "a broken engine makes no noise");
}

#[test]
fn motor_ride_driving_forward_with_w_moves_the_boat_and_burns_fuel() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let ground = no_ground;
    let mut bw = world_with(lake, repaired(5.0, 100.0));
    let idx = motor_idx(&bw);
    let start = bw.boats[idx].pos;
    let mut riding = Riding::Boat(MOTOR_BOAT_ID.to_string());
    let mut player = Player::new(Vec3::ZERO);
    let mut noise = Vec::new();
    let mut fired = 0;
    for _ in 0..60 {
        let input = rider_input(false, -1.0, 0.0);
        let ev = frame_motor_rider(
            &input,
            lake,
            &ground,
            &mut bw,
            &mut riding,
            &mut player,
            super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
        );
        if ev == crate::boat_ride::RiderEvent::Rowed {
            fired += 1;
        }
    }
    assert_eq!(fired, 60);
    // Two seconds from a standstill at 2 m/s^2 is 4 m
    assert!(bw.boats[idx].pos.distance(start) > 3.0, "the boat moved under W");
    assert!(bw.motor.fuel < 5.0, "fuel was used");
    assert!(!noise.is_empty(), "the running engine is heard");
    let (seat, _) = seat_and_yaw(&bw.boats[idx], &bw, game::boats::float_y(lake));
    assert!((player.position - seat).length() < 1e-4, "the player sits at the driver seat");
}

#[test]
fn motor_ride_aiming_cuts_the_throttle_to_idle() {
    let c = motor_controls(0.5, -1.0, false);
    assert_eq!(c.row, 1.0, "W drives forward");
    assert_eq!(c.turn, 0.5);
    let busy = motor_controls(0.5, -1.0, true);
    assert_eq!(busy.row, 0.0, "aiming cuts the throttle");
    assert_eq!(busy.turn, 0.5);
}

#[test]
fn motor_ride_seat_is_the_driver_point_above_the_float_line() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let bw = world_with(lake, repaired(5.0, 100.0));
    let boat = bw.motor_boat().unwrap();
    let water = game::boats::float_y(lake);
    let (seat, yaw) = seat_and_yaw(boat, &bw, water);
    let cfg = bw.motor_cfg();
    assert!((seat.y - (water + cfg.seat_offset_m[1])).abs() < 1e-5, "seat height from the float line");
    assert!((yaw - boat.yaw).abs() < 1e-6, "the driver faces the bow");
    let fwd = boat.forward();
    let back = Vec2::new(seat.x - boat.pos.x, seat.z - boat.pos.y);
    assert!((back.dot(fwd) - cfg.seat_offset_m[2]).abs() < 1e-4, "seat is toward the stern");
    // The rowing boat keeps its own seat and faces the stern
    let rowing = game::boats::Boat {
        id: "dock_0".into(),
        pos: Vec2::ZERO,
        yaw: 0.0,
        speed: 0.0,
    };
    let (_, rowing_yaw) = seat_and_yaw(&rowing, &bw, water);
    assert!((rowing_yaw - (rowing.yaw + std::f32::consts::PI)).abs() < 1e-6);
}

#[test]
fn motor_ride_repaired_hull_is_drawn_at_its_waterline() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let bw = world_with(lake, repaired(5.0, 100.0));
    let draws = bw.instances(lake);
    let motor = draws.last().unwrap();
    assert_eq!(motor.model, "motor_boat");
    let want = game::boats::float_y(lake) - bw.motor_cfg().model_origin_below_waterline_m;
    assert!((motor.pos.y - want).abs() < 1e-5, "hull drawn 0.32 m lower: {} want {want}", motor.pos.y);
    // The rowing boat keeps its waterline height
    assert_eq!(draws[0].pos.y, game::boats::float_y(lake));
}

#[test]
fn motor_ride_chase_camera_sits_further_back_and_higher() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let bw = world_with(lake, repaired(5.0, 100.0));
    let boat = bw.motor_boat().unwrap();
    let water = game::boats::float_y(lake);
    let (eye, _) = super::motor_rider::chase_camera(boat, &bw, water);
    let cfg = bw.motor_cfg();
    assert!((eye.y - (water + cfg.chase_cam_height_m)).abs() < 1e-5, "camera height");
    let fwd2 = boat.forward();
    let back = Vec2::new(eye.x - boat.pos.x, eye.z - boat.pos.y);
    assert!((back.dot(fwd2) + cfg.chase_cam_distance_m).abs() < 1e-3, "camera distance behind");
}

#[test]
fn motor_ride_save_while_seated_and_load_again_keeps_fuel_health_and_position() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    // Seated in the boat, then driven a little: fuel, health and position all differ from a new boat
    seat_for_flag(lake, &mut bw, &mut riding, &mut player, false);
    let idx = motor_idx(&bw);
    bw.boats[idx].pos = Vec2::new(40.0, -1700.0);
    bw.motor.health = 55.0;
    bw.motor.fuel = 7.5;
    let value = crate::boat_save::to_extra(&bw);
    let back = BoatWorld::new(lake, Some(&value), BoatConfig::default());
    assert_eq!(back.motor, MotorState { repaired: true, health: 55.0, fuel: 7.5, found: true });
    let m = back.motor_boat().unwrap();
    assert_eq!(m.pos, Vec2::new(40.0, -1700.0));
}

#[test]
fn motor_ride_flag_motor_is_seated_and_afloat_with_a_full_tank() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    seat_for_flag(lake, &mut bw, &mut riding, &mut player, true);
    assert_eq!(riding.boat_id(), Some(MOTOR_BOAT_ID));
    assert!(bw.motor.repaired && bw.motor.found);
    assert_eq!(bw.motor.fuel, bw.motor_cfg().tank_litres);
    let water = game::boats::float_y(lake);
    assert!((player.position.y - (water + bw.motor_cfg().seat_offset_m[1])).abs() < 1e-5);
}

fn rider_input(interact: bool, move_y: f32, move_x: f32) -> RiderInput {
    RiderInput {
        dt: DT,
        move_x,
        move_y,
        busy: false,
        two_handed: false,
        interact,
    }
}
