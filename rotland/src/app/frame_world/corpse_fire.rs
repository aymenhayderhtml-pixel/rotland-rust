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
    let npc = focus.npc.take();
    let corpse_prompt = focus.corpse_prompt.take();
    let corpse_dist = focus.corpse_dist;
    let car_dist = focus.car_dist;
    let car_prompt = focus.car_prompt.take();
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
                fire_prompt = Some(fire.prompt(Some(&play_state.inventory)).to_string());
                if pressed {
                    // The press was used at the fire: no other E action may use it this frame (R51-06b)
                    focus.pressed = false;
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
}
