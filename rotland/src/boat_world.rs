//! The boats on the lake: the rowing boats and the one motor boat. Where each one is, how it moves,
//! and where the renderer and maps find it. Rules live in `game_player::boats`; this is the game-loop glue.
//! The motor boat is a normal `Boat` in `boats` (id `MOTOR_BOAT_ID`) with its own `MotorState`.

pub mod motor_repair_ui;
pub mod motor_ride;
pub mod motor_rider;
pub mod motor_hud;
pub mod motor_spots;
pub mod noise_push;
pub mod seated_water;
pub mod river_glue;
#[cfg(test)]
mod motor_ride_real_tests;
#[cfg(test)]
mod motor_ride_tests;
#[cfg(test)]
mod goal_tests;

mod boat_state;
#[cfg(test)]
mod world_tests;

#[allow(unused_imports)]
pub use boat_state::{BoatDraw, BoatWorld};
