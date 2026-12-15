//! The checks run at each stop. Each one returns detail lines; `mod.rs` adds the stop and check names.

mod fps;
mod logs;
mod prompts;
pub mod stuck;
mod zombies;

use std::time::Duration;

use crate::app::state::{ActorsState, PlaySide};

pub struct Ctx<'a> {
    /// Average FPS over the stop's second half. None when no FPS reading came in.
    pub avg_fps: Option<f32>,
    pub fps_floor: f32,
    /// Time since the player arrived at the stop.
    pub since: Duration,
    pub actors: &'a ActorsState,
    pub play: &'a PlaySide,
}

/// Each check name with its detail lines (empty when the check passes).
pub fn run(ctx: &Ctx) -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("fps", fps::check(ctx)),
        ("log", logs::check(ctx)),
        ("zombie", zombies::check(ctx)),
        ("prompt", prompts::check(ctx)),
    ]
}
