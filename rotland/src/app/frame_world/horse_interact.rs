//! Horse prompts and E for one frame (R51-06b). It runs LAST in the prompt chain: only when no other
//! prompt is showing and E is unused. Feeding goes through `feed_nearest` (the real rules), and the
//! scripted `--horse=tame` run presses E through this same code.

use engine::Input;
use game::Riding;
use winit::keyboard::KeyCode;

use super::super::state::{ActorsState, PlaySide, UiState};
use glam::Vec3;
use super::focus::Focus;
use crate::storage_hold::{self, HoldEvent};
use crate::{horse_care_play, storage_play};
use crate::horse_ride::request_dismount;
use game::horses::bags;
use game::storage::StorageTarget;
use crate::horse_tame_play::prompt::{self, HorseSlot};
use crate::horse_tame_play::{feed_nearest, flat_dist, nearest_wild};

/// Feed range of a wild horse (`feedRangeM`) and the reach of the tamed horse's E toggle.
// new: DECISIONS 2026-12-01 (tamed horse E reach, the same as the feed range)
const TAMED_REACH_M: f32 = 2.5;

/// The horse prompt and E for this frame. Menus are handled by focus.
pub(super) fn horse_block(
    input: &Input,
    dt: f32,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    // Every frame that does not step the E hold timer restarts it (R61-13), so no old press lingers
    if ui.screen_open() {
        reset_hold(actors);
        return;
    }
    // On the horse, E is get-off only (R52-07a): it runs before the other horse rules
    if actors.riding.horse_id().is_some() {
        reset_hold(actors);
        ride_block(play, actors, ui, focus);
        return;
    }
    if !matches!(actors.riding, Riding::None) {
        reset_hold(actors);
        return;
    }
    let build_active = play.build_mode.active;
    let (Some(play_state), Some(view)) = (play.play.as_mut(), actors.horses.as_mut()) else {
        return;
    };
    let feed_range = view.sim.config.feed_range_m;
    // While the rider is climbing on, the horse prompts and E wait (R52-10)
    if view.sim.ride_phase.is_busy() {
        view.e_hold.reset();
        return;
    }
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
    if slot != HorseSlot::Tamed {
        view.e_hold.reset();
    }
    match slot {
        HorseSlot::None => {}
        HorseSlot::Tamed => {
            tamed_slot(input, dt, view, play_state, ui, &mut actors.open_trunk, player, press);
        }
        HorseSlot::AlreadyHorse => {
            play_state.set_prompt("You already have a horse".to_string());
        }
        HorseSlot::Wild => {
            wild_slot(view, play_state, ui, player, wild_near, press);
        }
    }
    // Near enough to see it (hudShowRangeM) and nothing else showing: the horse's health alone (R53-09)
    health_prompt(slot, other_prompt, busy, ui, view, play_state, player);
}

#[allow(clippy::too_many_arguments)]
fn tamed_slot(
    input: &Input,
    dt: f32,
    view: &mut crate::horse_view::HorseView,
    play_state: &mut crate::play::PlayState,
    ui: &mut UiState,
    open_trunk: &mut Option<String>,
    player: Vec3,
    press: bool,
) {
    let feed_range = view.sim.config.feed_range_m;
    let Some(t) = view.sim.tamed.as_ref() else { return };
    let dist = flat_dist(t.position, player);
    let stopped = t.speed <= view.sim.ride_cfg.mount_max_speed_mps;
    // Saddled and stopped: a hold of E opens the saddlebags, a tap mounts (R61-13)
    let bags_ok = bags::can_open(&view.sim.care, stopped) && dist <= TAMED_REACH_M;
    let event = if bags_ok && !ui.e_used && !ui.screen_open() {
        view.e_hold.step(input.held(ui.keys.interact), dt, storage_hold::hold_seconds())
    } else {
        view.e_hold.reset();
        HoldEvent::Idle
    };
    if event == HoldEvent::Open {
        storage_play::open_screen(StorageTarget::Horse.key(), open_trunk, &mut ui.hub);
        ui.e_used = true;
    }
    // Where saddlebags are possible, the tap waits for the release (a hold never mounts first)
    let press_now = if bags_ok { event == HoldEvent::Tap } else { press };
    // The one E rule (R52-10): feed, saddle (with its pause), mount, or follow/stay
    let (action, toast) = horse_care_play::tamed_e(&mut view.sim, &mut play_state.inventory, dist, feed_range, press_now);
    let mut text = horse_care_play::tamed_prompt_for(action, &view.sim);
    if bags_ok {
        text.push_str("   [hold E] Saddlebags");
    }
    // The horse's health is on the bottom-left strip only (F3-HUD)
    play_state.set_prompt(text);
    if press_now {
        if let Some(msg) = toast {
            play_state.show_toast(msg);
        }
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
        ui.e_used = true;
    }
}

fn wild_slot(
    view: &mut crate::horse_view::HorseView,
    play_state: &mut crate::play::PlayState,
    ui: &mut UiState,
    player: Vec3,
    wild_near: Option<(u64, f32)>,
    press: bool,
) {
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

fn health_prompt(
    slot: HorseSlot,
    other_prompt: bool,
    busy: bool,
    ui: &UiState,
    view: &crate::horse_view::HorseView,
    play_state: &mut crate::play::PlayState,
    player: Vec3,
) {
    if slot == HorseSlot::None
        && !other_prompt
        && !busy
        && !ui.e_used
        && let Some(t) = view.sim.tamed.as_ref()
        && flat_dist(t.position, player) <= view.sim.config.hud_show_range_m
    {
        play_state.set_prompt(prompt::health_text(&view.sim));
    }
}

/// Restarts the E hold timer of the horse (no horse system: nothing to restart).
fn reset_hold(actors: &mut ActorsState) {
    if let Some(view) = actors.horses.as_mut() {
        view.e_hold.reset();
    }
}

/// E while on the horse: get off, when the horse is slow enough (R52-07a). Nothing while climbing.
/// Also shows the "hungry, no gallop" toast once per hungry spell (R52-10).
fn ride_block(play: &mut PlaySide, actors: &mut ActorsState, ui: &mut UiState, focus: &mut Focus) {
    let (Some(view), Some(play_state)) = (actors.horses.as_mut(), play.play.as_mut()) else {
        return;
    };
    if view.sim.hungry_gallop_refused {
        view.sim.hungry_gallop_refused = false;
        if !view.sim.hungry_toasted {
            view.sim.hungry_toasted = true;
            play_state.show_toast(horse_care_play::HUNGRY_TOAST.to_string());
        }
    }
    if view.sim.ride_phase.is_busy() {
        return;
    }
    // The horse's health is on the bottom-left strip only (F3-HUD)
    play_state.set_prompt("[E] Get off the horse".to_string());
    if focus.pressed && !ui.e_used {
        if let Err(msg) = request_dismount(&mut view.sim) {
            play_state.show_toast(msg.to_string());
        }
        ui.e_used = true;
    }
}
