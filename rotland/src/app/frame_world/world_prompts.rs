//! World prompts for one frame: rescue and radio interactions, the safe house, the rooftop trader,
//! beds, crates, farm plots and pickups. Each takes the prompt that is nearest to the player.

use glam::Vec3;

use super::super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};
use super::super::water_fill;
use super::focus::Focus;
use crate::camp_ui;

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
    if let Some(play_state) = play.play.as_mut() {
        let rescue_interact = if free
            && let (Some(rescue), Some(z)) = (play.rescue.as_mut(), actors.zombies.as_ref())
        {
            crate::rescue_play::interact_tick(rescue, ppos, z, play_state, play.companions.as_mut(), pressed)
        } else {
            None
        };
        if rescue_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        let free_world = free && rescue_interact.is_none();
        let console_pos = world
            .world_gen
            .as_deref()
            .and_then(|wg| super::metro_radio_console_pos(wg, ppos));
        let radio_interact = if free_world {
            play.metro_radio
                .interact_tick(dt, ppos, console_pos, play_state, pressed)
        } else {
            play.metro_radio.advance_playback(dt, play_state);
            None
        };
        if radio_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        let free_world = free_world && radio_interact.is_none();

        // R44-05 safe house: claim, bed, storage, rope ladder, fast travel signs
        let home_sign = world.world_gen.as_deref().and_then(|wg| wg.home_sign_pos());
        let at = ppos;
        let chase_r = play.safe_house.chase_radius_m();
        let zombies = actors.zombies.as_ref();
        let chasing = || {
            zombies.map_or(0, |z| {
                game::chasing::count_chasing_near(z.active().iter().map(|a| (a.position, a.is_chasing)), at, chase_r)
            })
        };
        let safe_interact = if let Some(test) =
            play.safe_house.test_travel(session.test_flags.travel.as_deref(), session.play_time, home_sign, &chasing)
        {
            Some(test)
        } else if free_world {
            play.safe_house.interact_tick(at, pressed, home_sign, &chasing)
        } else {
            None
        };
        if safe_interact.as_ref().is_some_and(|r| r.consumed_press) {
            ui.e_used = true;
        }
        if let Some(effect) = safe_interact.as_ref().and_then(|r| r.effect) {
            use crate::safe_house_play::SafeHouseEffect;
            match effect {
                SafeHouseEffect::Rested { hour } => {
                    play.clock.set_time(hour);
                    play.hour = play.clock.hour;
                }
                SafeHouseEffect::OpenBank => {
                    ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Bank));
                }
                SafeHouseEffect::Travel { hours, .. } => {
                    let _ = play.clock.advance_hours(hours);
                    play.hour = play.clock.hour;
                }
                SafeHouseEffect::Claimed | SafeHouseEffect::ToggleLadder { .. } | SafeHouseEffect::TravelBlocked => {}
            }
            if let Some(text) = play.safe_house.toast(effect) {
                play_state.show_toast(text);
            }
        }
        if let Some(r) = &safe_interact
            && r.prompt.is_some()
        {
            other_dist = other_dist.min(r.distance);
        }
        let free_world = free_world && safe_interact.is_none();

        // The rooftop trader (R44-05): E opens the rooftop shop with its own stock
        let roof_trader = if free_world && npc_none {
            world
                .world_gen
                .as_deref()
                .and_then(|wg| crate::rooftop_npcs::trader_position(wg, ppos))
                .filter(|tp| tp.distance(ppos) <= interact_range)
        } else {
            None
        };
        if let Some(tp) = roof_trader {
            play_state.set_prompt("[E] Rooftop trader".into());
            other_dist = other_dist.min(tp.distance(ppos));
            if pressed {
                play.safe_house.shop_on_roof = true;
                ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Shop));
            }
        }

        // A bed in front comes before crates; tilling with a hoe only when nothing else is offered
        let bed = free_world && play_state.camp.bed_in_front(ppos, facing).is_some();
        play_state.interact_tick(dt, pressed && free_world && !bed, ppos, facing, &world.near_crates_scratch);
        // The safe house prompt (R44 fix) goes after the crate prompt, which overwrites the prompt each frame
        if let Some(r) = &safe_interact
            && let Some(text) = &r.prompt
        {
            play_state.set_prompt(text.clone());
        }
        if play_state.has_prompt()
            && let Some(target) = crate::crates::find_target(ppos, facing, &world.near_crates_scratch, &play_state.world_items)
        {
            let d = match target {
                crate::crates::InteractTarget::Crate(s) => s.position.distance(ppos),
                crate::crates::InteractTarget::WorldItem(_, w) => w.position.distance(ppos),
            };
            other_dist = other_dist.min(d);
        }
        if free_world && (bed || !play_state.has_prompt()) {
            let physics = &world.physics;
            let ground = |spot: Vec3| {
                physics
                    .raycast(spot + Vec3::Y * 3.0, Vec3::NEG_Y, 6.0)
                    .map(|h| (h.point, h.normal))
            };
            let farm_press = pressed && !play_state.picked_up;
            if let Some((prompt, toast)) = play_state.camp.farm_interact(
                ppos,
                facing,
                &mut play_state.inventory,
                farm_press,
                ground,
            ) {
                if !prompt.is_empty() {
                    play_state.set_prompt(prompt);
                    other_dist = other_dist.min(2.0);
                }
                if let Some(t) = toast {
                    play_state.show_toast(t);
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                    // The farm used the press (a planting or a harvest): the horse may not also use it (R51-06b)
                    if farm_press {
                        focus.pressed = false;
                    }
                }
            }
        }
        if let Some(text) = corpse_prompt {
            play_state.set_prompt(text);
        }
        if let Some(r) = &rescue_interact {
            if let Some(text) = &r.prompt {
                play_state.set_prompt(text.clone());
            }
            other_dist = other_dist.min(r.distance);
        }
        if let Some(r) = &radio_interact {
            if let Some(text) = &r.prompt {
                play_state.set_prompt(text.clone());
            }
            other_dist = other_dist.min(r.distance);
        }
        if let (true, Some(a)) = (play_state.picked_up, audio.as_mut()) {
            a.event("pickup", None);
        }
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
