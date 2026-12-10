//! Hold E at a radio tower to climb it (or climb down from the top platform).

use engine::Input;
use glam::Vec3;

use crate::app::state::{ActorsState, PlaySide, UiState};

/// Steps the tower climb prompt and the E hold. Wired at the end of `frame_world`.
pub fn climb_block(
    input: &Input,
    dt: f32,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
) {
    if ui.screen_open() {
        play.towers.reset_hold();
        return;
    }
    let Some(player_pos) = actors.player_ctrl.as_ref().map(|p| p.position) else {
        play.towers.reset_hold();
        return;
    };
    let Some(target) = play.towers.target(player_pos) else {
        play.towers.reset_hold();
        return;
    };
    let other_prompt = play.play.as_ref().is_some_and(|p| p.has_prompt());
    let held = input.held(ui.keys.interact) && !ui.e_used && !other_prompt;
    let done = play.towers.step_hold(target.index, held, dt);
    let progress = play.towers.hold_progress();
    if let Some(play_state) = play.play.as_mut()
        && !play_state.has_prompt()
        && !ui.e_used
    {
        let action = if target.at_top {
            "climb down"
        } else {
            "climb the radio tower"
        };
        play_state.set_prompt(format!("Hold E: {action}  {:.0}%", progress * 100.0));
    }
    if done && let Some(dest) = play.towers.destination(target.index, target.at_top) {
        if let Some(p) = actors.player_ctrl.as_mut() {
            p.position = dest;
            p.velocity = Vec3::ZERO;
            p.knock = Vec3::ZERO;
        }
        actors.player = dest;
        play.towers.mark_climbed(target.index);
        ui.e_used = true;
    }
}
