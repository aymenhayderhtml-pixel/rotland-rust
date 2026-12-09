//! World prompts for one frame: rescue and radio interactions, the safe house, the rooftop trader,
//! beds, crates, farm plots and pickups. Each takes the prompt that is nearest to the player.

use glam::Vec3;

use super::super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};
use super::super::water_fill;
use super::focus::Focus;
use crate::camp_ui;

mod interact;

use self::interact::{apply_world_prompts, rescue_radio_ticks, safe_house_frame, world_props_interact};

/// Rescue, radio, safe house, rooftop trader, beds, crates, farm plots and pickups, in that order.
pub(super) fn world_block(
    dt: f32,
    session: &SessionState,
    audio: &mut Option<audio::Audio>,
    play: &mut PlaySide,
    actors: &ActorsState,
    world: &WorldState,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    let free = focus.free;
    let pressed = focus.pressed;
    let ppos = focus.ppos;
    let facing = focus.facing;
    let interact_range = focus.interact_range;
    let npc_none = focus.npc.is_none();
    let mut other_dist = focus.other_dist;
    let corpse_prompt = focus.corpse_prompt.take();
    let (free_world, rescue_interact, radio_interact) =
        rescue_radio_ticks(play, actors, world, ui, ppos, free, pressed, dt);
    let (safe_absent, safe_prompt) =
        safe_house_frame(session, play, actors, world, ui, ppos, pressed, free_world, &mut other_dist);
    if let Some(play_state) = play.play.as_mut() {

        world_props_interact(
            play_state,
            world,
            ui,
            ppos,
            facing,
            pressed,
            dt,
            interact_range,
            npc_none,
            free_world && safe_absent,
            &mut other_dist,
            &mut play.safe_house.shop_on_roof,
            &mut focus.pressed,
            safe_prompt.as_deref(),
        );
        // Mine entrance ore shop (MINE-6): E at the stall opens the ore shop screen
        if free_world
            && safe_absent
            && npc_none
            && !play_state.has_prompt()
            && let Some((prompt, dist)) = play.mine_shop.interact_prompt(ppos)
            && dist < other_dist
        {
            play_state.set_prompt(prompt);
            other_dist = dist;
            if focus.pressed && !ui.e_used {
                ui.mine_shop = Some(rotland_ui::shop_ui::MineShopUiState::default());
                ui.cursor_captured = false;
                ui.e_used = true;
                focus.pressed = false;
            }
        }
        apply_world_prompts(
            play_state,
            audio,
            corpse_prompt,
            rescue_interact.as_ref(),
            radio_interact.as_ref(),
            &mut other_dist,
        );
        focus.other_dist = other_dist;
        focus.rescue_free = rescue_interact.is_none();
    }
}

/// Dirty water (R56-02), run LAST in the prompt chain (R57-08): E fills only when nothing else
/// applies, so the horse, NPC, car, corpse, dog and crate prompts keep their press.
pub(super) fn fill_water_block(
    dt: f32,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    focus: &mut Focus,
) {
    let ppos = focus.ppos;
    let facing = focus.facing;
    let Some(play_state) = play.play.as_mut() else {
        return;
    };
    let in_reach = crate::crates::find_target(ppos, facing, &world.near_crates_scratch, &play_state.world_items).is_some();
    let bed = play_state.camp.bed_in_front(ppos, facing).is_some();
    let other_prompt = focus.npc.is_some()
        || focus.shopkeeper.is_some()
        || play_state.has_prompt()
        || play_state.picked_up
        || ui.e_used
        || in_reach
        || bed;
    let spot = water_fill::fill_spot(world, actors, &play.water.swim_cfg, play.water.fishing_cfg.max_water_distance);
    let frame = water_fill::fill_frame(focus.free, other_prompt, spot, focus.pressed && !ui.e_used);
    if frame.show {
        play_state.set_prompt(water_fill::FILL_PROMPT.to_string());
    }
    let fill_cooldown_sec = play.water.swim_cfg.dirty_water_cooldown_sec;
    if let Some(text) = water_fill::fill_dirty_water(
        play_state,
        &mut play.water.dirty_water_cooldown,
        fill_cooldown_sec,
        frame.show,
        frame.fill,
        dt,
    ) {
        play_state.show_toast(text);
        focus.pressed = false;
    }
}
