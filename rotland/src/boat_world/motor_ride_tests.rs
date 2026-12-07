//! Tests for driving the motor boat (R50-06b1): get-in, the seated driver, the motor rules once per
//! frame, damage, bumps, fuel, noise and the save while seated. Named `motor_ride_*`.
//!
//! Split by topic: `enter` (get-in), `motion` (motor rules and noise), `damage` (hull hits, bumps,
//! fuel), `riding` (the seated driver, seat, camera, drawing) and `save` (save and flag). The shared
//! helpers live here.

use game::boats::{BoatConfig, MOTOR_BOAT_ID, MotorState};

use super::BoatWorld;
use super::motor_spots::island_float_spot;
use crate::boat_ride::RiderInput;

mod damage;
mod enter;
mod motion;
mod riding;
mod save;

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
