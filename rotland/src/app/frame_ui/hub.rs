//! The player hub for one frame: bag, crafting, skills, bounties, the map, the dog and the trunk.

use engine::egui;

use super::super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};

mod actions;
mod view;

/// Draws the hub while it is open and applies its action. Returns a hand change to apply, if any.
pub(super) fn hub_panel(
    ctx: &egui::Context,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    on_main: bool,
) -> Option<crate::play::HandChange> {
    let mut hand = None;
    let mut close_hub = false;
    let day = play.clock.day;
    let mine_shop = play.mine_shop.map_marker().map(|(p, l)| (p, l.to_string()));
    if let (Some(play_state), Some(state), false) = (play.play.as_mut(), ui.hub.as_mut(), on_main) {
        let action = view::draw_hub(
            ctx,
            world,
            actors,
            play_state,
            state,
            &mut ui.icons,
            session,
            day,
            mine_shop.as_ref().map(|(p, l)| (*p, l.as_str())),
        );
        let (change, close) =
            actions::apply(action, state, play_state, actors, &mut ui.hud);
        hand = change;
        close_hub = close;
    }
    if close_hub {
        ui.hub = None;
        if actors.open_trunk.is_some() {
            actors.open_trunk = None;
        }
    }
    hand
}
