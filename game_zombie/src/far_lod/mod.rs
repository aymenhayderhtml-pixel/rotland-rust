//! R81 pure far-zombie kinematic LOD: hysteresis switching, staggered throttling,
//! terrain snapping, and cheap grid-based obstacle checks.

pub mod config;
pub mod lod;
#[cfg(test)]
mod tests;

pub use config::FarZombieConfig;
pub use lod::{
    advance_schedule, kinematic_step, should_step_tick, throttle_stride, update_far_flag,
    walk_direction_kinematic, FarMoveOutput, FarStepDecision,
};
