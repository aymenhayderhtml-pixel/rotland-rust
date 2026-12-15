//! Average FPS at the stop must not be under the floor.

use super::Ctx;
use crate::sweep::thresholds;

pub fn check(ctx: &Ctx) -> Vec<String> {
    match ctx.avg_fps {
        Some(avg) if thresholds::fps_below(avg, ctx.fps_floor) => {
            vec![format!("average {avg:.1} fps, floor {:.0}", ctx.fps_floor)]
        }
        _ => Vec::new(),
    }
}
