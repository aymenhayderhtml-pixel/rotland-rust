//! The seated driver: getting out, a broken engine, driving, aiming, the seat, the hull draw and
//! the chase camera.

use glam::{Vec2, Vec3};
use game::{Player, Riding};

use super::*;
use super::super::motor_rider::{frame_motor_rider, motor_controls, seat_and_yaw};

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
            super::super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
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
        super::super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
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
            super::super::motor_rider::MotorEnv { zombies: &[], noise_out: &mut noise },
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
    let (eye, _) = super::super::motor_rider::chase_camera(boat, &bw, water);
    let cfg = bw.motor_cfg();
    assert!((eye.y - (water + cfg.chase_cam_height_m)).abs() < 1e-5, "camera height");
    let fwd2 = boat.forward();
    let back = Vec2::new(eye.x - boat.pos.x, eye.z - boat.pos.y);
    assert!((back.dot(fwd2) + cfg.chase_cam_distance_m).abs() < 1e-3, "camera distance behind");
}
