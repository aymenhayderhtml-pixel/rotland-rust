//! `checks`: runs the sweeper checks now (the same ones a sweep runs at each stop) and lists problems.

use std::time::Duration;

use super::commands::Ctx;
use crate::sweep::checks;

/// Runs every sweeper check on the current state. `OK checks: 0 problems` when all pass.
pub fn checks(ctx: &mut Ctx) -> String {
    let check_ctx = checks::Ctx {
        avg_fps: Some(ctx.render.fps),
        fps_floor: 20.0,
        since: Duration::ZERO,
        actors: &*ctx.actors,
        play: &*ctx.play,
        world: &*ctx.world,
        library: &ctx.render.library,
    };
    let results = checks::run(&check_ctx);
    let names: Vec<&str> = results.iter().map(|(name, _)| *name).collect();
    let lines: Vec<String> = results
        .iter()
        .flat_map(|(name, details)| details.iter().map(move |d| format!("{name}: {d}")))
        .collect();
    if lines.is_empty() {
        return format!("OK checks: 0 problems ({})", names.join(", "));
    }
    format!("OK checks: {} problem(s)\n{}", lines.len(), lines.join("\n"))
}
