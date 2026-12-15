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
        || actors.riding.horse_id().is_some()
        || actors.riding.raft_id().is_some();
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

/// What the fill spot does this frame (R57-08): show the E prompt, and fill when E was pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FillFrame {
    pub show: bool,
    pub fill: bool,
}

/// Dirty water is the last E action: only when `free` (no NPC, corpse or car prompt), no other
/// prompt is showing and E is not used yet (R57-08). `spot` is `fill_spot`.
pub(super) fn fill_frame(free: bool, other_prompt: bool, spot: bool, pressed: bool) -> FillFrame {
    let source = free && !other_prompt && spot;
    FillFrame { show: source, fill: source && pressed }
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

#[cfg(test)]
mod tests {
    use super::{fill_frame, FillFrame};

    #[test]
    fn loop_fix_fill_waits_for_other_prompts() {
        // A fill spot with nothing else showing: prompt and fill on E
        assert_eq!(fill_frame(true, false, true, true), FillFrame { show: true, fill: true });
        // A horse, NPC, car, corpse, dog or crate prompt is showing: no prompt, and E is not taken
        assert_eq!(fill_frame(true, true, true, true), FillFrame { show: false, fill: false });
        // An NPC, corpse or car is in front (not free): the press stays with it
        assert_eq!(fill_frame(false, false, true, true), FillFrame { show: false, fill: false });
        // Not a fill spot: nothing happens
        assert_eq!(fill_frame(true, false, false, true), FillFrame { show: false, fill: false });
    }
}
