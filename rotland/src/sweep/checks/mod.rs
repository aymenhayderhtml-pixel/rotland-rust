//! The checks run at each stop. Each one returns detail lines; `mod.rs` adds the stop and check names.

mod fps;
mod logs;
mod models;
mod props;
mod prompts;
mod stand_spot;
pub mod stuck;
mod zombies;

use std::time::Duration;

use crate::app::state::{ActorsState, PlaySide, WorldState};
use crate::props::PropLibrary;

pub struct Ctx<'a> {
    /// Average FPS over the stop's second half. None when no FPS reading came in.
    pub avg_fps: Option<f32>,
    pub fps_floor: f32,
    /// Time since the player arrived at the stop.
    pub since: Duration,
    pub actors: &'a ActorsState,
    pub play: &'a PlaySide,
    pub world: &'a WorldState,
    /// Model names by slot, for the props check.
    pub library: &'a PropLibrary,
}

/// Each check name with its detail lines (empty when the check passes).
pub fn run(ctx: &Ctx) -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("fps", fps::check(ctx)),
        ("log", logs::check(ctx)),
        ("zombie", zombies::check(ctx)),
        ("prompt", prompts::check(ctx)),
        ("props", props::check(ctx)),
        ("stand", stand_spot::check(ctx)),
        ("model", models::check(ctx)),
    ]
}
