//! Riding the owner's saddled horse (R52-07a): mount and get off with E, ride with W / W + Shift /
//! W + C and A / D, the chase camera, the rider's seat, and the weapon lock. The rules are pure
//! (`game_world::horses::ride`); this module wires them into the frame.

pub mod breed;
mod camera;
pub mod controls;
pub mod drive;
mod frame;
mod motion;
pub mod mount;
pub mod picture;
pub mod rider;
pub mod solid_scene;
pub mod run;
pub mod weapon;
#[cfg(test)]
mod weapon_tests;
mod run_route;
mod run_stats;
mod route_plan;
#[cfg(test)]
mod look_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_care;
#[cfg(test)]
mod fix_tests;
#[cfg(test)]
mod tests_run;
#[cfg(test)]
mod tests_solid;
#[cfg(test)]
mod tests_wade;

pub use rider::rider_world;

pub use camera::chase_camera;
pub use frame::step_frame;
pub use mount::{RidePhase, request_dismount, request_mount};

use game::Riding;

/// True while the player is on the horse or climbing on or off it. Weapons are locked and the
/// player's own walking is not run (R52-07a).
pub fn is_busy(riding: &Riding, phase: RidePhase) -> bool {
    riding.horse_id().is_some() || phase.is_busy()
}
