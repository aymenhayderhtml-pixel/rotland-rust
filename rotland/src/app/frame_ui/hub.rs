//! The player hub for one frame: bag, crafting, skills, bounties, the map, the dog and the trunk.

use engine::egui;

use super::dog_command;
use super::super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};
use crate::{camp_ui, hub_ui, map_ui, storage_play, trunk_play};
use game::storage::StorageTarget;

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
    let empty_camps = [];
    let boat_marks = actors.boats.as_ref().map(|b| b.map_marks()).unwrap_or_default();
    let camps: &[glam::Vec2] = if ui.hub.is_some() {
        if world.camps.is_empty()
            && let Some(g) = world.world_gen.as_ref()
        {
            world.camps = g
                .settlements()
                .iter()
                .map(|s| glam::Vec2::new(s.center.x, s.center.z))
                .collect();
        }
        &world.camps
    } else {
        &empty_camps
    };
    // R59-08: the stable and kennel labels on the map, only while the map is open
    let pen_marks = if ui.hub.is_some() { crate::app::frame_pens::pen_map_marks(world) } else { Vec::new() };
    let yaw = actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw);
    let day = play.clock.day;
    if let (Some(play_state), Some(state), false) = (play.play.as_mut(), ui.hub.as_mut(), on_main) {
        let dog = actors.dogs.as_ref().and_then(|d| {
            d.sim
                .dog()
                .filter(|g| !g.is_dead())
                .map(|g| (g, d.sim.config.feed_items.clone()))
        });
        // The map opens centred on the player (Godot MapView)
        if state.map_ui.centre == glam::Vec2::ZERO {
            state
                .map_ui
                .centre_on(glam::Vec2::new(actors.player.x, actors.player.z));
        }
        let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
        // The storage the trunk screen shows: car trunk, saddlebags or boat hold (R61-08)
        let storage = actors.open_trunk.as_deref().and_then(StorageTarget::from_key);
        let store = storage.as_ref().and_then(|t| {
            storage_play::store_ref(t, actors.cars.as_ref(), actors.horses.as_ref().map(|h| &h.sim), actors.boats.as_ref())
        });
        // Live board: deliver progress follows the bag
        play_state.camp.bounties.sync_bag_progress(&|id| play_state.inventory.count(id));
        // R60-10: job pins and notices for the map (accepted guild and distress jobs)
        let player_xz = glam::Vec2::new(actors.player.x, actors.player.z);
        let (job_pins, job_notes) = super::job_view::job_pins(play_state, world, player_xz);
        let mega_herds = play_state.mega_herds.nearby_map_markers(player_xz);
        let action = {
            let view = hub_ui::HubView {
                inventory: Some(&play_state.inventory),
                hotbar: Some(&play_state.hotbar),
                item_registry: Some(&play_state.items),
                crafting: Some(&play_state.camp.crafting),
                recipe_registry: Some(&play_state.camp.recipes),
                skills: Some(&play_state.camp.skills),
                skill_registry: Some(play_state.camp.skills.registry()),
                bounty_manager: Some(&play_state.camp.bounties),
                // R60-08: the Jobs tab (Radio rows, Field Contracts board)
                distress: super::job_view::distress_info(
                    &play_state.camp.distress,
                    play_state.camp.distress_config.max_accepted,
                ),
                guild: Some(play_state.camp.guild.manager()),
                wallet: Some(&play_state.camp.wallet),
                bank: Some(&play_state.camp.bank),
                difficulty_settings: Some(&play_state.camp.difficulty),
                difficulty_config: Some(&play_state.camp.difficulty_config),
                days_survived: play.clock.day,
                play_time_seconds: session.play_time,
                kills: play_state.stats.kills(),
                kills_by_type: Some(play_state.stats.kills_by_type()),
                headshots: play_state.stats.headshots(),
                deaths: play_state.stats.deaths(),
                distance_metres: play_state.stats.distance_metres(),
                is_dead: dead,
                near_lit_campfire: play_state.camp.campfires.near_campfire(actors.player),
                dog: dog.as_ref().map(|(g, food)| hub_ui::DogView {
                    name: g.name().to_string(),
                    mode: format!("{:?}", g.mode()),
                    hunger: 0.0,
                    health: g.health().current(),
                    max_health: g.health().max(),
                    age: (day - g.bought_day).max(1) as u32,
                    has_food_in_bag: food.iter().any(|f| play_state.inventory.has(f, 1)),
                    pack_inventory: Some(g.pack()),
                    pack_max_weight: g.pack().max_weight(),
                    pack_slots: g.pack().slot_count(),
                }),
                map: Some(crate::map_ui::MapView {
                    player_pos: Some(glam::Vec2::new(actors.player.x, actors.player.z)),
                    player_yaw: yaw,
                    map_state: &play_state.map,
                    generator: world.world_gen.as_deref(),
                    camps,
                    pen_marks: &pen_marks,
                    boats: &boat_marks,
                    motor_marker: actors.boats.as_ref().and_then(|b| b.motor_marker()),
                    horse: actors.horses.as_ref().and_then(|v| crate::horse_care_play::horse_map_mark(&v.sim)),
                    bounties: play_state.camp.bounties.active(),
                    camp_warning: play_state.camp.nights.map_warning(),
                    job_pins: &job_pins,
                    job_notes: &job_notes,
                    mega_herds: &mega_herds,
                }),
                health: actors
                    .combat
                    .as_ref()
                    .map(|c| (c.health.current(), c.health.max())),
                trunk_inventory: store,
                trunk_max_weight: store.map_or(40.0, |s| s.max_weight()),
                storage_title: storage.as_ref().map_or("Car trunk", |t| t.title()),
                list_label: storage_play::list_label(storage.as_ref()),
                // the hotbar decides what is in the hand (R20-02)
                equipped_weapon: play_state.hotbar.equipped_item_id(),
                ..Default::default()
            };
            hub_ui::draw(ctx, state, &view, &mut ui.icons)
        };
        match action {
            Some(hub_ui::HubAction::Close) => {
                ui.hub = None;
                actors.open_trunk = None;
            }
            Some(hub_ui::HubAction::TrunkMove { from_trunk, slot, count }) => {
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
                            ui.hud.on_pickup(&item_id, moved);
                        }
                    }
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                }
            }
            Some(hub_ui::HubAction::Craft { recipe }) => {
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
            Some(hub_ui::HubAction::DogCommand(hub_ui::DogCommand::Close))
                if state.screen() == hub_ui::HubScreen::DogMenu =>
            {
                close_hub = true
            }
            Some(hub_ui::HubAction::DogCommand(cmd)) => {
                if let Some(d) = actors.dogs.as_mut() {
                    let status = dog_command(&mut d.sim, cmd, state, &mut play_state.inventory);
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                    if let Some(s) = status {
                        state.set_status(s);
                    }
                }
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
            Some(a) => {
                let (change, status) = play_state.bag_action(&a, state.split_count(), actors.player);
                hand = change;
                if let Some(s) = status {
                    state.set_status(s);
                }
            }
            None => {}
        }
    }
    if close_hub {
        ui.hub = None;
        if actors.open_trunk.is_some() {
            actors.open_trunk = None;
        }
    }
    hand
}
