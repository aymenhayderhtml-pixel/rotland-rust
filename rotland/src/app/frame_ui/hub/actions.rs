//! Hub panel actions: applying the clicked hub button to the game state.

use super::super::dog_command;
use crate::app::state::ActorsState;
use crate::hud::Hud;
use crate::play::{HandChange, PlayState};
use crate::{camp_ui, hub_ui, map_ui, storage_play, trunk_play};
use game::storage::StorageTarget;

/// Applies one hub action. Returns the hand change and whether the hub should close.
pub(super) fn apply_hub_action(
    action: Option<hub_ui::HubAction>,
    state: &mut hub_ui::HubUiState,
    play_state: &mut PlayState,
    actors: &mut ActorsState,
    hud: &mut Hud,
    dead: bool,
) -> (Option<HandChange>, bool) {
    let mut hand = None;
    let mut close_hub = false;
    match action {
        Some(hub_ui::HubAction::Close) => {
            actors.open_trunk = None;
            close_hub = true;
        }
        Some(hub_ui::HubAction::TrunkMove { from_trunk, slot, count }) => {
            apply_trunk_move(from_trunk, slot, count, play_state, actors, hud);
        }
        Some(hub_ui::HubAction::Craft { recipe }) => {
            apply_craft(recipe, play_state, state, dead);
        }
        Some(hub_ui::HubAction::DogCommand(hub_ui::DogCommand::Close))
            if state.screen() == hub_ui::HubScreen::DogMenu =>
        {
            close_hub = true
        }
        Some(hub_ui::HubAction::DogCommand(cmd)) => {
            apply_dog_command(cmd, play_state, state, actors);
        }
        Some(hub_ui::HubAction::RenameDog { name }) => {
            if let Some(d) = actors.dogs.as_mut() {
                d.sim.set_name(&name);
            }
            state.set_screen(hub_ui::HubScreen::DogMenu);
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::AddMarker(at))) => {
            play_state.map.set_waypoint(at)
        }
        Some(hub_ui::HubAction::Map(_)) => play_state.map.clear_waypoint(),
        // R60-08: Radio Distress accept / abandon from the Jobs tab
        Some(hub_ui::HubAction::AcceptDistress { id }) => {
            let status = play_state.camp.accept_distress(&id);
            state.set_status(status);
        }
        Some(hub_ui::HubAction::AbandonDistress { id }) => {
            let status = play_state.camp.abandon_distress(&id);
            state.set_status(status);
        }
        Some(hub_ui::HubAction::CancelCraft) => {
            apply_cancel_craft(play_state, state, dead);
        }
        Some(a) => {
            let (change, status) = play_state.bag_action(&a, state.split_count(), actors.player);
            hand = change;
            if let Some(s) = status {
                state.set_status(s);
            }
        }
        None => {}
    }
    (hand, close_hub)
}

fn apply_trunk_move(
    from_trunk: bool,
    slot: usize,
    count: u32,
    play_state: &mut PlayState,
    actors: &mut ActorsState,
    hud: &mut Hud,
) {
    let target = actors.open_trunk.as_deref().and_then(StorageTarget::from_key);
    let store = target.as_ref().and_then(|t| {
        storage_play::store_mut(t, actors.cars.as_mut(), actors.horses.as_mut().map(|h| &mut h.sim), actors.boats.as_mut())
    });
    if let Some(store) = store {
        let moved_info = if from_trunk {
            store.slot(slot).map(|s| (s.item_id.clone(), s.count))
        } else {
            None
        };
        let action = hub_ui::HubAction::TrunkMove { from_trunk, slot, count };
        if let Some(toast) = trunk_play::apply_storage_action(
            &action,
            store,
            &mut play_state.inventory,
            &play_state.items,
        ) {
            play_state.show_toast(toast);
        }
        if let Some((item_id, count_before)) = moved_info {
            let count_after = store.slot(slot).filter(|s| s.item_id == item_id).map_or(0, |s| s.count);
            let moved = count_before.saturating_sub(count_after);
            if moved > 0 {
                hud.on_pickup(&item_id, moved);
            }
        }
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
}

fn apply_craft(
    recipe: String,
    play_state: &mut PlayState,
    state: &mut hub_ui::HubUiState,
    dead: bool,
) {
    let items = play_state.items.clone();
    let status = play_state.camp.apply(
        camp_ui::CampAction::Craft { recipe },
        &mut play_state.inventory,
        &items,
        dead,
    );
    play_state.hotbar.on_inventory_changed(&play_state.inventory);
    if let Some(s) = status {
        state.set_status(s);
    }
}

fn apply_cancel_craft(play_state: &mut PlayState, state: &mut hub_ui::HubUiState, dead: bool) {
    let items = play_state.items.clone();
    if let Some(s) = play_state.camp.apply(
        camp_ui::CampAction::CancelCraft,
        &mut play_state.inventory,
        &items,
        dead,
    ) {
        state.set_status(s);
    }
}

fn apply_dog_command(
    cmd: hub_ui::DogCommand,
    play_state: &mut PlayState,
    state: &mut hub_ui::HubUiState,
    actors: &mut ActorsState,
) {
    if let Some(d) = actors.dogs.as_mut() {
        let status = dog_command(&mut d.sim, cmd, state, &mut play_state.inventory);
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
        if let Some(s) = status {
            state.set_status(s);
        }
    }
}
