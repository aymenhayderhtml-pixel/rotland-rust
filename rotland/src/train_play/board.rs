//! Boarding, the stop picker and getting off (R101).

use engine::Input;
use game::train::TrainPhase;
use glam::{Vec2, Vec3};
use winit::keyboard::KeyCode;
use world::WorldGenerator;

use crate::app::state::{ActorsState, PlaySide, WorldState};

use super::{TRAIN_ID, TrainWorld};

/// The numbered stop list shown after pressing E at a station.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainPicker {
    pub station: usize,
    /// Station indices the player may pick (every other stop).
    pub options: Vec<usize>,
}

const DIGITS: [KeyCode; 6] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
];

/// Boarding and exiting one frame.
pub fn step(
    input: &Input,
    interact: KeyCode,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
    wgen: &WorldGenerator,
) {
    if train.picker.is_some() {
        pick(input, actors, play, train, wgen);
        return;
    }
    let Some(p) = actors.player_ctrl.as_ref() else {
        return;
    };
    let xz = Vec2::new(p.position.x, p.position.z);
    if actors.riding.train_id().is_some() {
        if input.pressed(interact) && matches!(train.state.phase, TrainPhase::Dwell { .. }) {
            leave(world, actors, play, train, wgen);
        }
        return;
    }
    hint(xz, play, train, wgen);
    // QF: on or next to the handcar, E belongs to the handcar, not the train picker.
    if !input.pressed(interact) || on_handcar(actors, xz, wgen) {
        return;
    }
    let Some((idx, _)) = wgen.rail().station_near(xz, train.cfg.board_radius_m) else {
        return;
    };
    if !matches!(train.state.phase, TrainPhase::Dwell { station, .. } if station == idx) {
        toast(play, "The train is not at this station.");
        return;
    }
    let options = (0..wgen.rail().stations().len()).filter(|&i| i != idx).collect();
    train.picker = Some(TrainPicker { station: idx, options });
}

/// A number key picks a stop, Escape cancels.
fn pick(
    input: &Input,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
    wgen: &WorldGenerator,
) {
    if input.pressed(KeyCode::Escape) {
        train.picker = None;
        return;
    }
    let Some(picker) = train.picker.as_ref() else {
        return;
    };
    let picked = picker
        .options
        .iter()
        .enumerate()
        .take(DIGITS.len())
        .find(|(i, _)| input.pressed(DIGITS[*i]))
        .map(|(_, &dest)| dest);
    let Some(dest) = picked else {
        return;
    };
    let station = picker.station;
    if train.state.board(station, dest, wgen.rail()) {
        actors.riding = game::Riding::Train(TRAIN_ID.to_string());
        let name = wgen.rail().stations()[dest].name.clone();
        toast(play, format!("Riding to {name}."));
    }
    train.picker = None;
}

/// Gets off at the station the train waits at, onto the platform.
fn leave(
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    train: &mut TrainWorld,
    wgen: &WorldGenerator,
) {
    let TrainPhase::Dwell { station, .. } = train.state.phase else {
        return;
    };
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
    toast(play, format!("Off at {}.", st.name));
}

/// Shows the boarding hint once when the player walks near a station.
fn hint(xz: Vec2, play: &mut PlaySide, train: &mut TrainWorld, wgen: &WorldGenerator) {
    let near = wgen.rail().station_near(xz, train.cfg.board_radius_m).map(|(i, _)| i);
    if near == train.near_station {
        return;
    }
    train.near_station = near;
    if let Some(idx) = near {
        let text = if matches!(train.state.phase, TrainPhase::Dwell { station, .. } if station == idx) {
            "Press E to board the train."
        } else {
            "The train is on its way."
        };
        toast(play, text);
    }
}

/// A short message in the existing HUD toast line.
pub fn toast(play: &mut PlaySide, text: impl Into<String>) {
    if let Some(state) = play.play.as_mut() {
        state.show_toast(text.into());
    }
}

/// True when the player rides the handcar or stands within its boarding reach (QF).
fn on_handcar(actors: &ActorsState, xz: Vec2, wgen: &WorldGenerator) -> bool {
    let Some(hc) = actors.handcar.as_ref() else {
        return false;
    };
    if hc.state.rider {
        return true;
    }
    let car = wgen.rail().point_at(hc.state.s).pos;
    xz.distance(car) <= hc.cfg.board_radius_m
}
