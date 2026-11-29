//! Play-test helper: Ctrl+Shift+M reveals the whole map (owner ask 2026-11-29).
//! Covers the camp area (lake, Ashford, outer towns) and New Halden; ~23k chunks, ~2 s once. The reveal is kept in the save.

use crate::app::{ActorsState, PlaySide, WorldState};
use glam::Vec2;

// new: DECISIONS 2026-11-29 (lake, Ashford and the outer towns, e.g. ridgeback ~4 km, all lie within 4.2 km of the origin)
const CAMP_AREA_HALF_M: f32 = 4200.0;
// new: DECISIONS 2026-11-29 (edge of fields around New Halden on the map)
const CITY_MARGIN_M: f32 = 400.0;

pub fn reveal_whole_map(world: &WorldState, actors: &ActorsState, play: &mut PlaySide) {
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let player = Vec2::new(actors.player.x, actors.player.z);
    let mut min = Vec2::splat(-CAMP_AREA_HALF_M).min(player);
    let mut max = Vec2::splat(CAMP_AREA_HALF_M).max(player);
    if let Some(site) = world.world_gen.as_ref().and_then(|g| g.metro_layout()).map(|m| &m.site) {
        let half = Vec2::splat(site.half_size + CITY_MARGIN_M);
        min = min.min(site.center - half);
        max = max.max(site.center + half);
    }
    let changed = play_state.map.explore.reveal_rect(min, max);
    log::info!("map reveal: {changed} chunks ({min:?} .. {max:?})");
}
