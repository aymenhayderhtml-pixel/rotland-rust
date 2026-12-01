//! Horse prompts and E for one frame (R51-06b). It runs LAST in the prompt chain: only when no other
//! prompt is showing and E is unused. Feeding goes through `feed_nearest` (the real rules), and the
//! scripted `--horse=tame` run presses E through this same code.

use game::Riding;

use super::super::state::{ActorsState, PlaySide, UiState, WorldState};
use super::focus::Focus;
use crate::horse_tame_play::prompt::{self, HorseSlot};
use crate::horse_tame_play::{feed_nearest, flat_dist, nearest_wild};

/// Feed range of a wild horse (`feedRangeM`) and the reach of the tamed horse's E toggle.
// new: DECISIONS 2026-12-01 (tamed horse E reach, the same as the feed range)
const TAMED_REACH_M: f32 = 2.5;

/// The horse prompt and E for this frame. Nothing happens while riding; menus are handled by focus.
pub(super) fn horse_block(
    dt: f32,
    world: &WorldState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    if !matches!(actors.riding, Riding::None) || ui.screen_open() {
        return;
    }
    let (Some(play_state), Some(view), Some(p)) = (play.play.as_mut(), actors.horses.as_mut(), actors.player_ctrl.as_mut()) else {
        return;
    };
    let feed_range = view.sim.config.feed_range_m;

    // The scripted run walks the player first (crouched, at the real speed) and says if E is pressed
    let mut run_press = false;
    if let Some(mut run) = view.sim.tame.run.take() {
        let ground = |x: f32, z: f32| world.physics.ground_height(x, z).unwrap_or_else(|| world.height(x, z));
        let mut inp = crate::horse_tame_play::run::RunInput {
            dt,
            player: &mut actors.player,
            yaw: &mut p.yaw,
            crouch: &mut p.crouching,
            bag: &mut play_state.inventory,
            ground: &ground,
        };
        run_press = run.before_press(&view.sim, &mut inp);
        p.position = actors.player;
        view.sim.tame.run = Some(run);
    }
    let player = actors.player;

    let tamed_near = view.sim.tamed.as_ref().is_some_and(|t| flat_dist(t.position, player) <= TAMED_REACH_M);
    let wild_near = nearest_wild(&view.sim, player, feed_range);
    let other_prompt = focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || focus.car_prompt.is_some()
        || focus.corpse_prompt.is_some()
        || play_state.has_prompt();
    let press = (focus.pressed || run_press) && !ui.e_used;
    let slot = prompt::horse_slot(tamed_near, wild_near.is_some(), view.sim.tamed.is_some(), other_prompt, ui.e_used);
    match slot {
        HorseSlot::None => {}
        HorseSlot::Tamed => {
            let Some(mode) = view.sim.tamed.as_ref().map(|t| t.mode) else { return };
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
