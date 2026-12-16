//! Carts (V10 W5 V4): a hand cart pulled on foot and a car trailer hitched to a car.
//! Numbers come from `data/carts.json`; both carts are saved under `carts` with their
//! position and contents.

mod config;
mod follow;
mod save;
mod state;
#[cfg(test)]
mod tests;

pub use config::CartConfig;
pub use follow::{hand_grip_points, hitch_pose, lerp_angle, pull_pose, wrap_pi, yaw_forward, yaw_of};
pub use save::{CARTS_SAVE_ID, apply_save, to_save};
pub use state::{Cart, CartKind, Carts};
