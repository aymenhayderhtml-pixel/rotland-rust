//! Applies one clicked hub action to the game state.

use crate::app::state::ActorsState;
use crate::{camp_ui, hub_ui, map_ui, storage_play, trunk_play};
use game::storage::StorageTarget;

type Hand = Option<crate::play::HandChange>;

/// Returns the hand change to apply and whether the hub should close.
pub(super) fn apply(
    action: Option<hub_ui::HubAction>,
    state: &mut hub_ui::HubUiState,
    play_state: &mut crate::play::PlayState,
    actors: &mut ActorsState,
    hud: &mut crate::hud::Hud,
) -> (Hand, bool) {
    let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
    let mut hand = None;
    let mut close_hub = false;
    match action {
        Some(hub_ui::HubAction::Close) => close_hub = true,
        Some(hub_ui::HubAction::TrunkMove {
            from_trunk,
            slot,
            count,
        }) => trunk_move(from_trunk, slot, count, play_state, actors, hud),
        Some(hub_ui::HubAction::Craft { recipe }) => craft(recipe, play_state, state, dead),
        Some(hub_ui::HubAction::DogCommand(hub_ui::DogCommand::Close))
            if state.screen() == hub_ui::HubScreen::DogMenu =>
        {
            close_hub = true
        }
        Some(hub_ui::HubAction::DogCommand(cmd)) => dog_command(cmd, play_state, state, actors),
        Some(hub_ui::HubAction::RenameDog { name }) => rename_dog(name, state, actors),
        Some(hub_ui::HubAction::Map(map_ui::MapAction::AddMarker(at))) => {
            play_state.map.set_waypoint(at)
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::RemoveMarker)) => {
            play_state.map.clear_waypoint()
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::AddPin { position, color, label })) => {
            play_state.map_pins.add_pin(position, color, &label);
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::RemovePin(id))) => {
            play_state.map_pins.remove_pin(id);
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::SetPlaceLooted { id, looted })) => {
            play_state.map_pins.set_looted(&id, looted);
            if let Some(b) = play_state.map.found.iter_mut().find(|b| b.id == id) {
                b.looted = looted;
            }
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::ToggleLayer(layer))) => {
            play_state.map_pins.layers.toggle(layer);
        }
        Some(hub_ui::HubAction::Map(map_ui::MapAction::Close)) => close_hub = true,
        Some(hub_ui::HubAction::PickPerk {
            skill_id,
            tier,
            perk_id,
        }) => match play_state.camp.skills.pick_perk(&skill_id, tier, &perk_id) {
            Ok(perk) => state.set_status(format!("Picked perk: {}", perk.name)),
            Err(e) => state.set_status(e),
        },
        // R60-08: Radio Distress accept / abandon from the Jobs tab
        Some(hub_ui::HubAction::AcceptDistress { id }) => {
            let status = play_state.camp.accept_distress(&id);
            state.set_status(status);
        }
        Some(hub_ui::HubAction::AbandonDistress { id }) => {
            let status = play_state.camp.abandon_distress(&id);
            state.set_status(status);
        }
        Some(hub_ui::HubAction::CancelCraft) => cancel_craft(play_state, state, dead),
        Some(hub_ui::HubAction::BagTool(hub_ui::bag_tools::BagTool::QuickStack)) => {
            quick_stack_open(play_state, state, actors)
        }
        Some(a) => hand = bag_action(a, play_state, state, actors),
        None => {}
    }
    (hand, close_hub)
}

fn trunk_move(
    from_trunk: bool,
    slot: usize,
    count: u32,
    play_state: &mut crate::play::PlayState,
    actors: &mut ActorsState,
    hud: &mut crate::hud::Hud,
) {
    let target = actors.open_trunk.as_deref().and_then(StorageTarget::from_key);
    let store = target.as_ref().and_then(|t| {
        storage_play::store_mut(
            t,
            actors.cars.as_mut(),
            actors.horses.as_mut().map(|h| &mut h.sim),
            actors.boats.as_mut(),
            actors.carts.as_mut().map(|c| c.carts_mut()),
            Some(&mut actors.rafts),
        )
    });
    if let Some(store) = store {
        let moved_info = if from_trunk {
            store.slot(slot).map(|s| (s.item_id.clone(), s.count))
        } else {
            None
        };
        let action = hub_ui::HubAction::TrunkMove {
            from_trunk,
            slot,
            count,
        };
        if let Some(toast) = trunk_play::apply_storage_action(
            &action,
            store,
            &mut play_state.inventory,
            &play_state.items,
        ) {
            play_state.show_toast(toast);
        }
        if let Some((item_id, count_before)) = moved_info {
            let count_after = store
                .slot(slot)
                .filter(|s| s.item_id == item_id)
                .map_or(0, |s| s.count);
            let moved = count_before.saturating_sub(count_after);
            if moved > 0 {
                hud.on_pickup(&item_id, moved);
            }
        }
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
}

fn craft(
    recipe: String,
    play_state: &mut crate::play::PlayState,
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

fn dog_command(
    cmd: hub_ui::DogCommand,
    play_state: &mut crate::play::PlayState,
    state: &mut hub_ui::HubUiState,
    actors: &mut ActorsState,
) {
    if let Some(d) = actors.dogs.as_mut() {
        let status = crate::app::frame_ui::dog_command(
            &mut d.sim,
            cmd,
            state,
            &mut play_state.inventory,
        );
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
        if let Some(s) = status {
            state.set_status(s);
        }
    }
}

fn rename_dog(name: String, state: &mut hub_ui::HubUiState, actors: &mut ActorsState) {
    if let Some(d) = actors.dogs.as_mut() {
        d.sim.set_name(&name);
    }
    state.set_screen(hub_ui::HubScreen::DogMenu);
}

fn cancel_craft(play_state: &mut crate::play::PlayState, state: &mut hub_ui::HubUiState, dead: bool) {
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

/// V10 P5: moves bag stacks that the open trunk, cart or boat hold already holds into it.
fn quick_stack_open(
    play_state: &mut crate::play::PlayState,
    state: &mut hub_ui::HubUiState,
    actors: &mut ActorsState,
) {
    let target = actors.open_trunk.as_deref().and_then(StorageTarget::from_key);
    let store = target.as_ref().and_then(|t| {
        storage_play::store_mut(
            t,
            actors.cars.as_mut(),
            actors.horses.as_mut().map(|h| &mut h.sim),
            actors.boats.as_mut(),
            actors.carts.as_mut().map(|c| c.carts_mut()),
            Some(&mut actors.rafts),
        )
    });
    let msg = match store {
        Some(chest) => {
            let moved = hub_ui::bag_tools::quick_stack(&mut play_state.inventory, chest);
            format!("Quick-stacked {moved} items")
        }
        None => "Open a trunk, cart or boat hold first".into(),
    };
    state.set_status(msg);
}

fn bag_action(
    action: hub_ui::HubAction,
    play_state: &mut crate::play::PlayState,
    state: &mut hub_ui::HubUiState,
    actors: &ActorsState,
) -> Hand {
    let (change, status) =
        play_state.bag_action(&action, state.split_count(), actors.player);
    if let Some(s) = status {
        state.set_status(s);
    }
    change
}
