//! Procedural finger grip layer for held weapons.
//!
//! Reads per-weapon-class thumb and finger curl amounts from `data/grips.json`,
//! fades smoothly on weapon changes and left-hand grip transitions, and rotates
//! the 8 finger/thumb joints in place without per-frame allocations.

const DEFAULT_FADE_RATE: f32 = 12.0; // data: grips.json fadeRate
const DEFAULT_MAX_FINGERS_DEG: f32 = 75.0; // data: grips.json maxFingersCurlDeg
const DEFAULT_MAX_THUMB_DEG: f32 = 50.0; // data: grips.json maxThumbCurlDeg
const THUMB_OPPOSE_RATIO: f32 = 0.4; // new: DECISIONS 2026-11-24
const CURL_EPSILON: f32 = 0.001;

mod apply;
mod class;
mod controller;
mod joints;
mod table;
#[cfg(test)]
mod tests;

pub use class::GripClass;
pub use controller::GripController;
pub use joints::GripJoints;
pub use table::{GripPose, GripTable};
