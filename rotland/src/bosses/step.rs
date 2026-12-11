//! Boss hook per frame. The mine boss appears while the player is inside the mine, leaves when
//! they go out, and on death drops its unique item and unlocks its journal note.

use game::journal::JournalCategory;
use glam::Vec3;

use crate::app::state::{PlaySide, RenderState, WorldState};
use crate::bosses::{build, BossRuntime};
use crate::zombies::Zombies;

/// The place whose boss is wired so far.
const MINE_PLACE: &str = "mine";
/// Metres ahead of the player where the mine boss is placed (rough; tune in play).
const MINE_SPAWN_AHEAD_M: f32 = 15.0;

/// Runs the boss runtime for one frame: spawn or despawn, then the deaths.
pub fn step(
    z: &mut Zombies,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
    player: Vec3,
) {
    if world.bosses.is_none() {
        world.bosses = build(&[]);
    }
    let Some(rt) = world.bosses.as_mut() else {
        return;
    };
    match render.mine.as_ref() {
        Some(mine) if mine.zombie_graph(player).0 => {
            let spot = player + Vec3::X * MINE_SPAWN_AHEAD_M;
            if let Some(floor_y) = mine.floor_under(&world.physics, spot) {
                rt.spawn(z, MINE_PLACE, Vec3::new(spot.x, floor_y, spot.z));
            }
        }
        _ => rt.despawn_place(z, MINE_PLACE),
    }
    for (bid, at) in rt.reconcile(z) {
        reward(play, rt, &bid, at);
    }
}

/// A boss died: its unique item drops where it fell and its journal note unlocks.
fn reward(play: &mut PlaySide, rt: &BossRuntime, bid: &str, at: Vec3) {
    let (Some(def), Some(pl)) = (rt.def(bid), play.play.as_mut()) else {
        return;
    };
    pl.world_items.add(def.unique_item.as_str(), 1, at + Vec3::Y * 0.5);
    if !pl.journal.unlock(JournalCategory::Notes, &def.journal_id) {
        log::info!("boss {bid}: journal note {} not unlocked", def.journal_id);
    }
}
