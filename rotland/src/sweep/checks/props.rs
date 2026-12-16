//! Props near the stop must stand on the ground: origin not floating above or buried below the terrain.

use glam::Vec2;

use super::Ctx;
use crate::sweep::thresholds;

/// Only props this close to the stop are checked.
const NEAR_M: f32 = 40.0;
const MAX_LINES: usize = 5;
/// Furniture from `data/house_interiors.json` stands on a raised house floor, so it is not checked.
/// shortcut: skips all indoor furniture, not only the floor; upgrade by comparing with the floor height.
const INDOOR_PREFIXES: [&str; 2] = ["int_", "kenney_furn_"];

pub fn check(ctx: &Ctx) -> Vec<String> {
    let (Some(player), Some(streamer)) = (ctx.actors.player_ctrl.as_ref(), ctx.world.streamer.as_ref()) else {
        return Vec::new();
    };
    let me = player.position;
    // Props in subway stations and tunnels sit under the street on purpose.
    let stations = ctx.world.world_gen.as_ref().map(|g| g.subway_stations()).unwrap_or_default();
    let tunnels = world::metro::tunnel::subway_tunnels(&stations);
    let mut found = Vec::new();
    for chunk in streamer.chunks.values() {
        for p in &chunk.placed {
            let at = p.matrix.w_axis.truncate();
            let model = ctx.library.model_name(p.model).unwrap_or("?");
            if Vec2::new(at.x - me.x, at.z - me.z).length() > NEAR_M || INDOOR_PREFIXES.iter().any(|x| model.starts_with(x)) {
                continue;
            }
            // Ceiling pieces sit just above the station box: also test 1.5 m lower.
            let under = |q: glam::Vec3| crate::light_underground::underground_in_subway(&stations, &tunnels, q);
            if under(at) || under(at - glam::Vec3::Y * 1.5) {
                continue;
            }
            let ground = ctx.world.height(at.x, at.z);
            if let Some(problem) = thresholds::prop_offset_problem(at.y - ground) {
                found.push(format!("prop {model} {problem} at {:.1},{:.1} ({:+.2} m)", at.x, at.z, at.y - ground));
            }
        }
    }
    let extra = found.len().saturating_sub(MAX_LINES);
    found.truncate(MAX_LINES);
    if extra > 0 {
        found.push(format!("and {extra} more props off the ground"));
    }
    found
}
