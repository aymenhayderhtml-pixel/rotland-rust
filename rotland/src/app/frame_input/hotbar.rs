//! Hotbar hand changes and the attack flag for the frame.

use engine::Input;
use game::Actions;
use winit::event::MouseButton;

use super::equipment;
use super::super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use super::InputOutcome;
use crate::play;

/// Applies a hotbar hand change, then builds the frame's outcome with the attack flag.
pub(super) fn finish(
    input: &Input,
    actions: Actions,
    dead: bool,
    dev_typing: bool,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) -> InputOutcome {
    if !dev_typing
        && !play.build_mode.active
        && !ui.screen_open()
        && let Some(change) = play.play.as_mut().and_then(|p| p.hotbar_keys(input, &ui.keys.slots))
        && (!actors.downed.is_down() || matches!(change, play::HandChange::UseAdrenaline))
    {
        equipment::apply_hand(change, render, play, actors, world);
    }
    let attack = !dead
        && !actors.downed.is_down()
        && !play.build_mode.active
        && !ui.screen_open()
        && (session.autoattack || (ui.cursor_captured && input.mouse_pressed(MouseButton::Left)));

    InputOutcome::Active {
        actions,
        attack,
        dead,
    }
}
