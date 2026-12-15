//! Storage and gunsmith screens closing when their target goes away.

use super::super::state::{ActorsState, PlaySide, UiState};
use crate::hub_ui;
use crate::storage_play;
use game::storage::StorageTarget;

pub(super) fn close_storage_screen(actors: &mut ActorsState, ui: &mut UiState) {
    // The storage screen shuts when the player walks off, the car drives away, or the horse is no
    // longer a saddled, stopped horse in reach (Godot TrunkScreen; R61-08 rules in storage_play)
    if let Some(key) = actors.open_trunk.clone() {
        let shown = ui.hub.as_ref().is_some_and(|h| h.screen() == hub_ui::HubScreen::Trunk);
        let gone = match StorageTarget::from_key(&key) {
            None => true,
            Some(target) => {
                let riding = !actors.riding.is_none();
                let facts = storage_play::close_facts(
                    &target,
                    actors.player,
                    riding,
                    actors.cars.as_ref(),
                    actors.horses.as_ref().map(|h| &h.sim),
                    actors.boats.as_ref(),
                    actors.carts.as_ref().map(|c| c.carts()),
                    Some(&actors.rafts),
                );
                storage_play::should_close(&target, facts)
            }
        };
        if gone || !shown {
            actors.open_trunk = None;
            if shown {
                ui.hub = None;
            }
        }
    }
}

pub(super) fn close_gunsmith_when_far(actors: &ActorsState, play: &PlaySide, ui: &mut UiState) {
    if let (Some(gs), Some(play_state)) = (ui.gunsmith.as_ref(), play.play.as_ref())
        && let Some(anchor) = gs.anchor
        && anchor.distance(actors.player) > play_state.camp.gunsmith_config.interact_range
    {
        ui.gunsmith = None;
    }
}

pub(super) fn close_mine_shop_when_far(actors: &ActorsState, play: &PlaySide, ui: &mut UiState) {
    if ui.mine_shop.is_some() && play.mine_shop.should_close(actors.player) {
        ui.mine_shop = None;
    }
}
