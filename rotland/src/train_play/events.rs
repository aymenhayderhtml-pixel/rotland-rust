//! What the train's events do in the world: spawn blockers and boarders, clear the track, alight.

use std::f32::consts::TAU;

use engine::Input;
use game::train::{BlockKind, TrainEvent, TrainPhase};
use glam::{Vec2, Vec3};
use winit::keyboard::KeyCode;
use world::WorldGenerator;

use crate::app::state::{ActorsState, PlaySide, WorldState};

use super::board::toast;
use super::TrainWorld;

/// Applies one timetable event.
pub fn apply(
    event: TrainEvent,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
    wgen: &WorldGenerator,
) {
    match event {
        TrainEvent::Blocked { kind, at_s } => match kind {
            BlockKind::Wreck => {
                train.wreck_s = Some(at_s);
                toast(play, "A wreck blocks the track. Press E to clear it.");
            }
            BlockKind::Zombies => {
                let tp = wgen.rail().point_at(at_s);
                let centre = tp.pos + tp.tangent * 5.0;
                train.block_zombies = spawn_zombies(world, actors, centre, train.cfg.block_zombies, 4.0);
                toast(play, "Zombies block the track. Clear them.");
            }
        },
        TrainEvent::Climb { count } => {
            // QF: an armored car keeps the zombies off the riders.
            if actors.handcar.as_ref().is_some_and(|h| h.ups.blocks_zombie_boarding()) {
                toast(play, "The armored car keeps the zombies off.");
                return;
            }
            let tp = wgen.rail().point_at(super::seat_track_distance(train));
            let right = Vec2::new(-tp.tangent.y, tp.tangent.x);
            let centre = tp.pos + right * 2.0;
            train.climb_zombies = spawn_zombies(world, actors, centre, count, 1.5);
            toast(play, "Zombies are climbing on!");
        }
        TrainEvent::RideEnded(station) => {
            alight(world, actors, play, train, wgen, station);
        }
        TrainEvent::Arrived(_) | TrainEvent::Departed(_) => {}
    }
}

/// Clears a block once its zombies are dead (or E at the wreck), and gets the train moving.
pub fn check_cleared(
    input: &Input,
    interact: KeyCode,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
) {
    if train.state.phase != TrainPhase::Blocked {
        return;
    }
    if let Some(wreck_s) = train.wreck_s {
        let near = actors.player_ctrl.as_ref().is_some_and(|p| {
            let tp = world.world_gen.as_ref().map(|g| g.rail().point_at(wreck_s));
            tp.is_some_and(|tp| Vec2::new(p.position.x, p.position.z).distance(tp.pos) <= train.cfg.block_clear_radius_m)
        });
        if near && input.pressed(interact) {
            train.wreck_s = None;
            train.state.clear_block();
            toast(play, "Wreck cleared. The train moves on.");
        }
        return;
    }
    if !train.block_zombies.is_empty() && !train.block_zombies.iter().any(|id| zombie_alive(actors, *id)) {
        train.block_zombies.clear();
        train.state.clear_block();
        toast(play, "Track clear. The train moves on.");
    }
}

fn zombie_alive(actors: &ActorsState, id: u64) -> bool {
    actors
        .zombies
        .as_ref()
        .and_then(|z| z.list.iter().find(|q| q.id == id))
        .is_some_and(|q| !q.health.is_dead())
}

/// Spawns `count` walkers in a ring around `centre`. Returns their ids.
fn spawn_zombies(
    world: &WorldState,
    actors: &mut ActorsState,
    centre: Vec2,
    count: usize,
    spread: f32,
) -> Vec<u64> {
    let Some(z) = actors.zombies.as_mut() else {
        return Vec::new();
    };
    let mut ids = Vec::with_capacity(count);
    for i in 0..count {
        let a = TAU * i as f32 / count.max(1) as f32;
        let p = centre + Vec2::new(a.cos(), a.sin()) * spread;
        let y = world.height(p.x, p.y);
        if let Some(id) = z.spawn_kind("walker", Vec3::new(p.x, y, p.y)) {
            ids.push(id);
        }
    }
    ids
}

/// Steps the player off at a station platform.
pub fn alight(
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
    wgen: &WorldGenerator,
    station: usize,
) {
    let Some(st) = wgen.rail().stations().get(station) else {
        return;
    };
    let at = st.pos + st.inward * 5.0;
    let y = world.height(at.x, at.y) + 0.1;
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = Vec3::new(at.x, y, at.y);
        p.velocity = Vec3::ZERO;
    }
    actors.riding = game::Riding::None;
    train.state.disembark();
    toast(play, format!("You reach {}.", st.name));
}
