//! Filling dirty water with E at shallow river water or the lake shore (R56-02).
//! The campfire boils it into a water bottle (existing recipe).

use game::swimming::{dirty_water_source_here, river_zone_at, try_gather_dirty_water};
use glam::Vec2;
use world::LakeZone;

use super::state::{ActorsState, WorldState};
use crate::play::PlayState;

/// The E prompt shown at a fill spot.
pub(super) const FILL_PROMPT: &str = "[E] Fill dirty water";

/// True when the player stands where dirty water can be filled: not driving, and in shallow
/// river water, in shallow lake water, or with lake water in reach (fishing shore test).
pub(super) fn fill_spot(
    world: &WorldState,
    actors: &ActorsState,
    swim_cfg: &game::SwimmingConfig,
    fish_reach: f32,
) -> bool {
    let Some(p) = actors.player_ctrl.as_ref() else {
        return false;
    };
    let driving = actors.riding.car_id().is_some()
        || actors.riding.boat_id().is_some()
        || actors.riding.horse_id().is_some();
    if driving {
        return false;
    }
    let Some(wg) = world.world_gen.as_deref() else {
        return false;
    };
    let lake = wg.lake();
    let lake_zone = lake.map_or(LakeZone::Land, |l| l.zone_at(Vec2::new(p.position.x, p.position.z)));
    let zone = if lake_zone != LakeZone::Land {
        lake_zone
    } else {
        let river_y = wg.rivers().water_at(p.position.x, p.position.z);
        let ground_y = wg.height(p.position.x, p.position.z);
        river_zone_at(p.position.y, ground_y, river_y, swim_cfg)
    };
    let lake_ok = lake.is_some_and(|l| game::can_fish_at(p.position, p.yaw, l, fish_reach));
    dirty_water_source_here(zone, lake_ok)
}

/// Ticks the fill cooldown and, when `source` (a fill spot) and E was pressed, puts one dirty
/// water in the bag. Returns the toast text, if any. Call every frame.
pub(super) fn fill_dirty_water(
    play_state: &mut PlayState,
    cooldown: &mut f32,
    cooldown_sec: f32,
    source: bool,
    pressed: bool,
    dt: f32,
) -> Option<String> {
    *cooldown = (*cooldown - dt).max(0.0);
    if !(source && pressed) {
        return None;
    }
    // `source` already means shallow water or the shore; the gather rule only needs the Shallow zone.
    if !try_gather_dirty_water(LakeZone::Shallow, cooldown, cooldown_sec) {
        return None;
    }
    let leftover = play_state.inventory.add_with_registry("dirty_water", 1, &play_state.items);
    play_state.hotbar.on_inventory_changed(&play_state.inventory);
    Some(if leftover > 0 { "Bag full".to_string() } else { "Filled dirty water".to_string() })
}
