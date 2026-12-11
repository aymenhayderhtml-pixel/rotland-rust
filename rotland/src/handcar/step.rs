//! One frame of the handcar: E boards or gets off, W/S pump, the train gap, and the rider's place.

use engine::Input;
use glam::{Vec2, Vec3};
use winit::keyboard::KeyCode;
use world::rail::RailLine;

use crate::app::state::{ActorsState, PlaySide, WorldState};

use super::HandcarWorld;

/// Eye-to-deck height for the rider, metres above the track bed.
// new: DECISIONS 2026-12-10 (rider stands on the handcar deck)
const SEAT_UP_M: f32 = 1.0;

/// One frame of the handcar. Runs after the train, so the train's distance is current.
pub fn step_frame(
    dt: f32,
    input: &Input,
    interact: KeyCode,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    let Some(wgen) = world.world_gen.clone() else {
        return;
    };
    let line = wgen.rail();
    if line.is_empty() {
        return;
    }
    let Some(mut hc) = actors.handcar.take() else {
        return;
    };
    run(dt, input, interact, world, actors, play, &mut hc, line);
    actors.handcar = Some(hc);
}

#[allow(clippy::too_many_arguments)]
fn run(
    dt: f32,
    input: &Input,
    interact: KeyCode,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    hc: &mut HandcarWorld,
    line: &RailLine,
) {
    if let Some((_, left)) = hc.note.as_mut() {
        *left -= dt;
    }
    if hc.note.as_ref().is_some_and(|(_, left)| *left <= 0.0) {
        hc.note = None;
    }
    let Some(p) = actors.player_ctrl.as_ref() else {
        return;
    };
    let player_xz = Vec2::new(p.position.x, p.position.z);
    let car_xz = line.point_at(hc.state.s).pos;
    let near = player_xz.distance(car_xz) <= hc.cfg.board_radius_m;

    if input.pressed(interact) && (hc.state.rider || near) {
        hc.state.rider = !hc.state.rider;
    }
    super::upgrade::buy_at_station(input, hc, player_xz, line, play.play.as_mut().map(|p| &mut p.inventory));

    // W pumps forward, S pumps back. Only the rider can pump.
    let (presses, dir) = match (hc.state.rider, input.pressed(KeyCode::KeyW), input.pressed(KeyCode::KeyS)) {
        (true, true, _) => (1, 1.0),
        (true, false, true) => (1, -1.0),
        _ => (0, 0.0),
    };
    let train_s = actors.train.as_ref().map(|t| t.state.distance);
    hc.state.step(dt, presses, dir, line, &hc.cfg, train_s);

    if hc.state.rider {
        let tp = line.point_at(hc.state.s);
        let y = world.height(tp.pos.x, tp.pos.y) + SEAT_UP_M;
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = Vec3::new(tp.pos.x, y, tp.pos.y);
            p.velocity = Vec3::ZERO;
            p.yaw = tp.yaw;
        }
    }
}
