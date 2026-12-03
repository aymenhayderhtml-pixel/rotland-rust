//! Horse prompts and E for one frame (R51-06b). It runs LAST in the prompt chain: only when no other
//! prompt is showing and E is unused. Feeding goes through `feed_nearest` (the real rules), and the
//! scripted `--horse=tame` run presses E through this same code.

use engine::Input;
use game::Riding;
use game::horses::care::{SADDLE_ITEM, try_feed, try_saddle};
use winit::keyboard::KeyCode;

use super::super::state::{ActorsState, PlaySide, UiState};
use super::focus::Focus;
use crate::horse_care_play::{self, TamedAction};
use crate::horse_ride::{request_dismount, request_mount};
use crate::horse_tame_play::prompt::{self, HorseSlot};
use crate::horse_tame_play::{feed_nearest, flat_dist, nearest_wild};

/// Feed range of a wild horse (`feedRangeM`) and the reach of the tamed horse's E toggle.
// new: DECISIONS 2026-12-01 (tamed horse E reach, the same as the feed range)
const TAMED_REACH_M: f32 = 2.5;

/// The horse prompt and E for this frame. Menus are handled by focus.
pub(super) fn horse_block(
    input: &Input,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    if ui.screen_open() {
        return;
    }
    // On the horse, E is get-off only (R52-07a): it runs before the other horse rules
    if actors.riding.horse_id().is_some() {
        ride_block(play, actors, ui, focus);
        return;
    }
    if !matches!(actors.riding, Riding::None) {
        return;
    }
    let build_active = play.build_mode.active;
    let (Some(play_state), Some(view)) = (play.play.as_mut(), actors.horses.as_mut()) else {
        return;
    };
    let feed_range = view.sim.config.feed_range_m;
    // H whistles the tamed horse to the player (R52-08). Only on foot: a car's horn is H too.
    if input.pressed(KeyCode::KeyH) {
        let msg = horse_care_play::whistle(&mut view.sim);
        play_state.show_toast(msg);
    }
    // E is busy elsewhere: a pickup this frame, build mode's door, or a ladder or rope
    let busy = play_state.picked_up || build_active || actors.climb.is_active();

    let player = actors.player;

    let tamed_near = view.sim.tamed.as_ref().is_some_and(|t| flat_dist(t.position, player) <= TAMED_REACH_M);
    let wild_near = nearest_wild(&view.sim, player, feed_range);
    let other_prompt = focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || focus.car_prompt.is_some()
        || focus.corpse_prompt.is_some()
        || play_state.has_prompt();
    // E comes from the input (a real key, or the scripted run's press through the same input)
    let press = focus.pressed && !ui.e_used;
    let slot = prompt::horse_slot(tamed_near, wild_near.is_some(), view.sim.tamed.is_some(), other_prompt, ui.e_used, busy);
    match slot {
        HorseSlot::None => {}
        HorseSlot::Tamed => {
            let Some(t) = view.sim.tamed.as_ref() else { return };
            let (mode, dist) = (t.mode, flat_dist(t.position, player));
            let cfg = view.sim.care_cfg.clone();
            let saddled = view.sim.care.saddled;
            let food = horse_care_play::food_in_bag(&play_state.inventory, &cfg);
            let saddle_item = play_state.inventory.has(SADDLE_ITEM, 1);
            // (a) feed, (b) saddle, (c) mount when saddled, else follow/stay (R52-08 E order)
            let action = horse_care_play::tamed_action(
                dist <= feed_range,
                food,
                view.sim.care.fed,
                cfg.feed_max,
                saddle_item,
                saddled,
            );
            match action {
                TamedAction::Feed => {
                    play_state.set_prompt("[E] Feed the horse".to_string());
                    if press {
                        let msg = try_feed(&mut view.sim.care, &mut play_state.inventory, &cfg)
                            .unwrap_or_else(|e| e.to_string());
                        play_state.hotbar.on_inventory_changed(&play_state.inventory);
                        play_state.show_toast(msg);
                        ui.e_used = true;
                    }
                }
                TamedAction::Saddle => {
                    play_state.set_prompt("[E] Saddle the horse".to_string());
                    if press {
                        let msg = try_saddle(&mut view.sim.care, &mut play_state.inventory)
                            .unwrap_or_else(|e| e.to_string());
                        play_state.hotbar.on_inventory_changed(&play_state.inventory);
                        play_state.show_toast(msg);
                        ui.e_used = true;
                    }
                }
                TamedAction::Mount => {
                    // A saddled horse: E mounts it (R52-07a)
                    play_state.set_prompt("[E] Mount the horse".to_string());
                    if press {
                        if let Err(msg) = request_mount(&mut view.sim, dist) {
                            play_state.show_toast(msg.to_string());
                        }
                        ui.e_used = true;
                    }
                }
                TamedAction::Toggle => {
                    play_state.set_prompt(prompt::tamed_prompt(mode).to_string());
                    if press {
                        let next = if mode == game::horses::HorseMode::Follow {
                            game::horses::HorseMode::Stay
                        } else {
                            game::horses::HorseMode::Follow
                        };
                        if let Some(t) = view.sim.tamed.as_mut() {
                            t.mode = next;
                        }
                        play_state.show_toast(prompt::tamed_toggle_toast(next).to_string());
                        ui.e_used = true;
                    }
                }
            }
        }
        HorseSlot::AlreadyHorse => {
            play_state.set_prompt("You already have a horse".to_string());
        }
        HorseSlot::Wild => {
            let Some((id, _)) = wild_near else { return };
            let food = prompt::first_food(&play_state.inventory, &view.sim.config);
            let feeds_needed = view.sim.config.feeds_needed;
            let state = view.sim.tame.states.get(&id).cloned().unwrap_or_default();
            play_state.set_prompt(prompt::wild_prompt(&state, food.as_deref(), feeds_needed));
            if press {
                if let Some(Ok(item)) = feed_nearest(&mut view.sim, player, &mut play_state.inventory) {
                    let (feeds, needed) = view.sim.tame.states.get(&id).map_or((0, feeds_needed), |s| (s.feeds, feeds_needed));
                    play_state.show_toast(prompt::feed_toast(&item, feeds, needed));
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                }
                ui.e_used = true;
            }
        }
    }
}

/// E while on the horse: get off, when the horse is slow enough (R52-07a). Nothing while climbing.
fn ride_block(play: &mut PlaySide, actors: &mut ActorsState, ui: &mut UiState, focus: &mut Focus) {
    let (Some(view), Some(play_state)) = (actors.horses.as_mut(), play.play.as_mut()) else {
        return;
    };
    if view.sim.ride_phase.is_busy() {
        return;
    }
    play_state.set_prompt("[E] Get off the horse".to_string());
    if focus.pressed && !ui.e_used {
        if let Err(msg) = request_dismount(&mut view.sim) {
            play_state.show_toast(msg.to_string());
        }
        ui.e_used = true;
    }
}
