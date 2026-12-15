//! Corpse and campfire prompts for one frame: butchering a corpse in front, and cooking or relighting
//! a campfire in front. Merges the nearest prompt distances.

use super::super::state::{ActorsState, PlaySide, UiState};
use super::focus::Focus;
use crate::hub_ui;

/// A corpse in front (or one being butchered) comes next: E starts the butchering timer.
pub(super) fn corpse_block(dt: f32, play: &mut PlaySide, actors: &mut ActorsState, focus: &mut Focus) {
    let ppos = focus.ppos;
    let facing = focus.facing;
    let pressed = focus.pressed;
    let npc = focus.npc.take();
    if let Some(play_state) = play.play.as_mut() {
        let mut corpse_prompt = None;
        let mut corpse_dist = f32::INFINITY;
        if let (None, Some(w)) = (&npc, actors.wildlife.as_mut()) {
            let (prompt, toast) = w.butcher_tick(
                dt,
                pressed,
                ppos,
                facing,
                &mut play_state.inventory,
                &mut play_state.camp.skills,
            );
            if let Some(t) = toast {
                play_state.show_toast(t);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                // The press was used to butcher: no other E action may use it this frame (R51-06b)
                if pressed {
                    focus.pressed = false;
                }
            }
            if prompt.is_some() {
                corpse_dist = 2.0;
            }
            corpse_prompt = prompt;
        }
        focus.corpse_prompt = corpse_prompt;
        focus.corpse_dist = corpse_dist;
        focus.npc = npc;
    }
}

/// A campfire in front: E cooks (opens the bag's crafting) or relights it with wood. Then merges the prompts.
pub(super) fn fire_block(play: &mut PlaySide, ui: &mut UiState, focus: &mut Focus) {
    let ppos = focus.ppos;
    let pressed = focus.pressed;
    let shift = focus.shift;
    let npc = focus.npc.take();
    let corpse_prompt = focus.corpse_prompt.take();
    let corpse_dist = focus.corpse_dist;
    let car_dist = focus.car_dist;
    let car_prompt = focus.car_prompt.take();
    // new: DECISIONS 2026-12-15 (fallback morning hour when the claims data is missing; W0-FATIGUE)
    let sleep_hour = play
        .play
        .as_ref()
        .and_then(|p| p.claims.config().map(|c| c.sleep_hour))
        .unwrap_or(6.0);
    let mut slept_on_ground = false;
    if let Some(play_state) = play.play.as_mut() {
        let mut fire_prompt = None;
        let mut fire_dist = f32::INFINITY;
        let mut open_crafting = false;
        if npc.is_none() && corpse_prompt.is_none() {
            let fires = play_state.camp.campfires.campfires_mut();
            if let Some(fire) = fires
                .iter_mut()
                .filter(|f| f.distance_flat(ppos) < 2.0)
                .min_by(|a, b| {
                    a.distance_flat(ppos)
                        .total_cmp(&b.distance_flat(ppos))
                })
            {
                fire_dist = fire.distance_flat(ppos);
                let lit = fire.is_lit();
                let prompt = fire.prompt(Some(&play_state.inventory)).to_string();
                fire_prompt = Some(if lit {
                    format!("{prompt}   [Shift+E] Rest on the ground")
                } else {
                    prompt
                });
                if pressed {
                    // The press was used at the fire: no other E action may use it this frame (R51-06b)
                    focus.pressed = false;
                    if lit && shift {
                        // new: V3 W0 (Shift+E at a lit fire sleeps on the ground, half fatigue left)
                        play_state.fatigue.state.rest(&play_state.fatigue.cfg, false);
                        play_state.claims.pending_save = true;
                        play_state.show_toast("You sleep on the ground until morning".into());
                        slept_on_ground = true;
                    } else {
                        match fire.interact(&mut play_state.inventory) {
                            game::CampfireInteractResult::OpenCrafting => open_crafting = true,
                            game::CampfireInteractResult::Relit => {
                                play_state.show_toast("The fire is burning again".into());
                                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                            }
                            game::CampfireInteractResult::NeedsWood => {
                                play_state.show_toast("Needs wood".into())
                            }
                        }
                    }
                }
            }
        }
        if open_crafting {
            let mut hub = hub_ui::HubUiState::new(hub_ui::HubScreen::Tab(hub_ui::HubTab::Bag));
            hub.set_status("Cooking at the campfire");
            ui.hub = Some(hub);
        }
        let other_dist = corpse_dist.min(fire_dist).min(car_dist);
        let corpse_prompt = corpse_prompt.or(fire_prompt).or(car_prompt);
        let free = npc.is_none() && corpse_prompt.is_none();
        focus.other_dist = other_dist;
        focus.corpse_prompt = corpse_prompt;
        focus.free = free;
        focus.npc = npc;
    }
    // A ground sleep moves the clock to the sleep hour, the same way the claim bed does.
    if slept_on_ground {
        let now = play.clock.hour;
        let hours = if now < sleep_hour { sleep_hour - now } else { 24.0 - now + sleep_hour };
        play.clock.advance_hours(hours);
        play.hour = play.clock.hour;
    }
}
