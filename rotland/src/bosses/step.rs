//! Boss hook per frame (V10 RA): each place's boss appears while the player is there, its
//! abilities run, and on death it drops its unique item and unlocks its journal note.

use game::journal::JournalCategory;
use glam::Vec3;
use physics::PhysicsWorld;

use crate::app::state::{PlaySide, RenderState, WorldState};
use crate::bosses::{build, BossRuntime};
use crate::bunker::BunkerWorld;
use crate::combat::Combat;
use crate::downed_play::DownedPlay;
use crate::zombies::Zombies;

/// Metres ahead of the player where the mine boss is placed (rough; tune in play).
const MINE_SPAWN_AHEAD_M: f32 = 15.0;
/// The stadium boss appears while the player is this close to the stadium (metres).
const STADIUM_RANGE_M: f32 = 60.0; // new: DECISIONS 2026-12-11 (stadium boss spawn range)

/// Runs the boss runtime for one frame: spawn or despawn per place, abilities, then deaths.
#[allow(clippy::too_many_arguments)]
pub fn step(
    z: &mut Zombies,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
    combat: Option<&mut Combat>,
    downed: &mut DownedPlay,
    now: f64,
    player: Vec3,
    dt: f32,
) {
    if world.bosses.is_none() {
        world.bosses = build(&[]);
    }
    // Where each boss stands this frame; None means the player is not there, so it leaves.
    let spots = [
        ("mine", mine_spot(world, render, player)),
        ("hospital", hospital_spot(world, player)),
        ("bunker", bunker_spot(world, player)),
        ("stadium", stadium_spot(world, player)),
    ];
    let Some(rt) = world.bosses.as_mut() else {
        return;
    };
    for (place, spot) in spots {
        match spot {
            Some(at) => {
                rt.spawn(z, place, at);
            }
            None => rt.despawn_place(z, place),
        }
    }
    rt.tick_abilities(z, combat, downed, now, player, dt);
    for (bid, at) in rt.reconcile(z) {
        reward(play, rt, &bid, at);
    }
    // v3 W4-LORDS: horde lords come out as named bosses while the player is in their territory.
    crate::region_play::lords_play::step(z, world, play, player);
}

/// The mine boss stands 15 m ahead of the player on the mine floor while inside the mine.
fn mine_spot(world: &WorldState, render: &RenderState, player: Vec3) -> Option<Vec3> {
    let mine = render.mine.as_ref()?;
    if !mine.zombie_graph(player).0 {
        return None;
    }
    let spot = player + Vec3::X * MINE_SPAWN_AHEAD_M;
    let floor = mine.floor_under(&world.physics, spot)?;
    Some(Vec3::new(spot.x, floor, spot.z))
}

/// The matron stands in the middle of the morgue while the player is inside the hospital.
fn hospital_spot(world: &WorldState, player: Vec3) -> Option<Vec3> {
    let h = world.hospital.as_ref()?;
    if !h.zombie_graph(player).0 {
        return None;
    }
    crate::hospital::zombies::morgue_spot(h, &world.physics)
}

/// The juggernaut stands in the generator room while the player is inside the bunker.
fn bunker_spot(world: &WorldState, player: Vec3) -> Option<Vec3> {
    let b = world.bunker.as_ref()?;
    if !b.zombie_graph(player).0 {
        return None;
    }
    generator_spot(b, &world.physics)
}

/// The middle of the bunker's generator room, on its floor.
fn generator_spot(b: &BunkerWorld, physics: &PhysicsWorld) -> Option<Vec3> {
    let layout = b.layout();
    let i = layout.space_index("generator")?;
    let centre = layout.spaces()[i].centre();
    let at = b.local_to_world(centre);
    b.floor_under(physics, at).map(|y| Vec3::new(at.x, y, at.z))
}

/// The brute stands at the stadium's middle while the player is close to the stadium.
fn stadium_spot(world: &WorldState, player: Vec3) -> Option<Vec3> {
    let wg = world.world_gen.as_ref()?;
    let at = crate::stadium_horde_play::boss_spot(wg, &world.physics)?;
    (at.distance(player) <= STADIUM_RANGE_M).then_some(at)
}

/// A boss died: its unique item drops where it fell and its journal note unlocks.
fn reward(play: &mut PlaySide, rt: &BossRuntime, bid: &str, at: Vec3) {
    if bid.starts_with("lord:") {
        return; // v3 W4-LORDS: horde lords drop no unique item or journal note
    }
    let (Some(def), Some(pl)) = (rt.def(bid), play.play.as_mut()) else {
        return;
    };
    pl.world_items.add(def.unique_item.as_str(), 1, at + Vec3::Y * 0.5);
    if !pl.journal.unlock(JournalCategory::Notes, &def.journal_id) {
        log::info!("boss {bid}: journal note {} not unlocked", def.journal_id);
    }
}
