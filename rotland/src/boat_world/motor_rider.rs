//! The seated driver of the motor boat (R50-06b1): reads the keys, drives the boat once per frame,
//! seats the player at the driver's point, and gets the player out on request (always allowed).

use game::boats::{
    Boat, BoatControls, BoatKind, MOTOR_BOAT_ID, MotorState, float_y, get_out_spot,
};
use game::{Player, Riding};
use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::boat_ride::{RiderEvent, RiderInput, exit_position, rower_yaw};
use crate::boat_world::BoatWorld;
use crate::boat_world::motor_ride::{MotorInput, motor_frame};
use crate::boat_world::motor_spots::island_float_spot;
use crate::boat_world::noise_push::push_noise;

/// Where the frame's outside things go: the zombies' positions (world xz) and the list of noise
/// events the zombies hear on their next update (the same list the cars use).
pub struct MotorEnv<'a> {
    pub zombies: &'a [glam::Vec2],
    pub noise_out: &'a mut Vec<game::zombie::Noise>,
}

/// Throttle from the keys: W drives forward, S back, A/D turn. Aiming or swinging cuts the throttle
/// to idle (the engine keeps running; the turn still works).
pub fn motor_controls(move_x: f32, move_y: f32, busy: bool) -> BoatControls {
    BoatControls {
        row: if busy { 0.0 } else { -move_y },
        turn: move_x,
    }
}

/// Where the seated driver sits and which way they face. The motor boat's driver faces the bow; a
/// rowing boat's rower faces the stern. Both sit at the seat point of their own boat type.
pub fn seat_and_yaw(boat: &Boat, bw: &BoatWorld, water_y: f32) -> (Vec3, f32) {
    match BoatKind::of(&boat.id) {
        BoatKind::Motor => (motor_seat(boat, bw.motor_cfg().seat_offset_m, water_y), boat.yaw),
        BoatKind::Rowing => (rowing_seat(boat, bw, water_y), rower_yaw(boat)),
    }
}

/// The rowing boat's seat point (the same rule as `boat_ride::seat_position`).
fn rowing_seat(boat: &Boat, bw: &BoatWorld, water_y: f32) -> Vec3 {
    crate::boat_ride::seat_position(boat, bw.cfg(), water_y)
}

/// The motor driver's seat: `offset` is (right, up from the water line, forward), as `seat_position`.
fn motor_seat(boat: &Boat, offset: [f32; 3], water_y: f32) -> Vec3 {
    let fwd = boat.forward();
    let right = Vec2::new(-fwd.y, fwd.x);
    let xz = boat.pos + right * offset[0] + fwd * offset[2];
    Vec3::new(xz.x, water_y + offset[1], xz.y)
}

/// Chase camera (eye, target) behind the motor boat, a little further and higher than the rowing one.
pub fn chase_camera(boat: &Boat, bw: &BoatWorld, water_y: f32) -> (Vec3, Vec3) {
    let mut cfg = *bw.cfg();
    let motor = bw.motor_cfg();
    cfg.chase_cam_distance_m = motor.chase_cam_distance_m;
    cfg.chase_cam_height_m = motor.chase_cam_height_m;
    game::boats::chase_camera(boat, &cfg, water_y)
}

/// Test flags `--boat=motor` (full tank) and `--boat=motorout` (no fuel): the boat is repaired and
/// afloat by the island, and the player sits in its driver seat.
pub fn seat_for_flag(
    lake: &LakeLayout,
    bw: &mut BoatWorld,
    riding: &mut Riding,
    player: &mut Player,
    full_tank: bool,
) {
    let litres = if full_tank { bw.motor_cfg.tank_litres } else { 0.0 };
    bw.motor = MotorState {
        repaired: true,
        health: bw.motor_cfg.max_health,
        fuel: litres,
        found: true,
    };
    if let Some((pos, yaw)) = island_float_spot(lake, &bw.motor_cfg.hull) {
        bw.place_motor_boat(pos, yaw);
    }
    let Some(boat) = bw.motor_boat().cloned() else {
        return;
    };
    let (seat, yaw) = seat_and_yaw(&boat, bw, float_y(lake));
    player.position = seat;
    player.yaw = yaw;
    player.velocity = Vec3::ZERO;
    *riding = Riding::Boat(MOTOR_BOAT_ID.to_string());
}

/// The zombies that may hit the motor boat: only the living ones (a dead zombie does no damage). Each
/// zombie is `(position, is_dead)`; the result is their world xz. The game's zombie list goes through here.
pub fn living_zombie_xz(zombies: impl Iterator<Item = (Vec3, bool)>) -> Vec<Vec2> {
    zombies
        .filter(|(_, dead)| !dead)
        .map(|(p, _)| Vec2::new(p.x, p.z))
        .collect()
}

/// One frame of the seated motor driver. The boat is only moved here, so nobody aboard = no motion,
/// no fuel and no noise. Getting out stops the boat and always works.
pub fn frame_motor_rider(
    input: &RiderInput,
    lake: &LakeLayout,
    ground: &dyn Fn(f32, f32) -> f32,
    bw: &mut BoatWorld,
    riding: &mut Riding,
    player: &mut Player,
    env: MotorEnv,
) -> RiderEvent {
    let Some(idx) = bw
        .boats
        .iter()
        .position(|b| BoatKind::of(&b.id) == BoatKind::Motor)
    else {
        *riding = Riding::None;
        return RiderEvent::NotRiding;
    };
    if input.interact {
        bw.boats[idx].speed = 0.0;
        let spot = get_out_spot(&bw.boats[idx], lake, bw.cfg());
        player.position = exit_position(spot, lake, ground);
        player.velocity = Vec3::ZERO;
        *riding = Riding::None;
        return RiderEvent::GotOut;
    }
    let motor_input = MotorInput {
        controls: motor_controls(input.move_x, input.move_y, input.busy),
        dt: input.dt,
        zombies: env.zombies,
    };
    let frame = motor_frame(
        &mut bw.boats[idx],
        &mut bw.motor,
        &mut bw.motor_noise_timer,
        motor_input,
        lake,
        &bw.motor_cfg,
    );
    if let Some(noise) = frame.noise {
        push_noise(env.noise_out, &[noise]);
    }
    if frame.out_of_fuel_notice {
        log::info!("motor boat: out of fuel (paddle to shore)");
    }
    if frame.zombie_hits > 0.0 || frame.bump > 0.0 {
        log::debug!("motor boat: hit by zombies {:.2} or a bump {:.2}", frame.zombie_hits, frame.bump);
    }
    let boat = &bw.boats[idx];
    let (seat, yaw) = seat_and_yaw(boat, bw, float_y(lake));
    player.position = seat;
    player.yaw = yaw;
    player.velocity = Vec3::ZERO;
    RiderEvent::Rowed
}
