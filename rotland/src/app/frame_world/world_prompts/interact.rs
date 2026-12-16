//! Prompt helpers for the world interactions.

use super::*;

pub(super) fn rescue_radio_ticks(
    play: &mut PlaySide,
    actors: &ActorsState,
    world: &WorldState,
    ui: &mut UiState,
    ppos: Vec3,
    free: bool,
    pressed: bool,
    dt: f32,
) -> (
    bool,
    Option<crate::rescue_play::RescueInteract>,
    Option<crate::metro_radio::RadioInteract>,
) {
    let Some(play_state) = play.play.as_mut() else {
        return (free, None, None);
    };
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
        .and_then(|wg| super::super::metro_radio_console_pos(wg, ppos));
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
    (free_world, rescue_interact, radio_interact)
}

/// Applies a safe house effect (rest, bank, travel) and its toast.
fn apply_safe_house_effect(
    effect: crate::safe_house_play::SafeHouseEffect,
    clock: &mut world::time::Clock,
    hour_out: &mut f32,
    ui: &mut UiState,
    safe_house: &crate::safe_house_play::SafeHousePlay,
    play_state: &mut crate::play::PlayState,
) {
    use crate::safe_house_play::SafeHouseEffect;
    match effect {
        SafeHouseEffect::Rested { hour } => {
            clock.set_time(hour);
            *hour_out = clock.hour;
        }
        SafeHouseEffect::OpenBank => {
            ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Bank));
        }
        SafeHouseEffect::Travel { hours, .. } => {
            let _ = clock.advance_hours(hours);
            *hour_out = clock.hour;
        }
        SafeHouseEffect::Claimed | SafeHouseEffect::ToggleLadder { .. } | SafeHouseEffect::TravelBlocked => {}
    }
    if let Some(text) = safe_house.toast(effect) {
        play_state.show_toast(text);
    }
}

/// Rooftop trader, beds, crates, farm plots, and the safe house prompt at its ordered spot.
#[allow(clippy::too_many_arguments)]
pub(super) fn world_props_interact(
    play_state: &mut crate::play::PlayState,
    world: &WorldState,
    ui: &mut UiState,
    ppos: Vec3,
    facing: Vec3,
    pressed: bool,
    dt: f32,
    interact_range: f32,
    npc_none: bool,
    free_world: bool,
    other_dist: &mut f32,
    shop_on_roof: &mut bool,
    pressed_out: &mut bool,
    safe_prompt: Option<&str>,
) {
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
        *other_dist = (*other_dist).min(tp.distance(ppos));
        if pressed {
            *shop_on_roof = true;
            ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Shop));
        }
    }

    // A bed in front comes before crates; tilling with a hoe only when nothing else is offered
    let bed = free_world && play_state.camp.bed_takes_press(ppos, facing, &play_state.inventory);
    play_state.interact_tick(dt, pressed && free_world && !bed, ppos, facing, &world.near_crates_scratch);
    // The safe house prompt (R44 fix) goes after the crate prompt, which overwrites the prompt each frame
    if let Some(text) = safe_prompt {
        play_state.set_prompt(text.to_string());
    }
    if play_state.has_prompt()
        && let Some(target) = crate::crates::find_target(ppos, facing, &world.near_crates_scratch, &play_state.world_items)
    {
        let d = match target {
            crate::crates::InteractTarget::Crate(s) => s.position.distance(ppos),
            crate::crates::InteractTarget::WorldItem(_, w) => w.position.distance(ppos),
        };
        *other_dist = (*other_dist).min(d);
    }
    // V10-W3 B5: a placed workstation in front (collect ready goods or start a recipe)
    let mut station_used = false;
    // v3.1 K1: E at the death bag takes the lost items back
    if free_world && !play_state.has_prompt()
        && let Some(prompt) = crate::death_bag::prompt(play_state, ppos)
    {
        play_state.set_prompt(prompt.to_string());
        *other_dist = (*other_dist).min(crate::crates::INTERACT_RANGE);
        if pressed && let Some(toast) = crate::death_bag::take(play_state) {
            play_state.show_toast(toast);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            station_used = true;
            *pressed_out = false;
        }
    }
    if free_world && !play_state.has_prompt()
        && let Some((prompt, toast)) = play_state.camp.workstation_interact(
            ppos,
            facing,
            &mut play_state.inventory,
            pressed,
        )
    {
        if !prompt.is_empty() {
            play_state.set_prompt(prompt);
            *other_dist = (*other_dist).min(2.5);
        }
        if let Some(t) = toast {
            play_state.show_toast(t);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            if pressed {
                station_used = true;
                *pressed_out = false;
            }
        }
    }
    farm_interact(
        play_state,
        world,
        ppos,
        facing,
        pressed && !station_used,
        bed,
        free_world,
        other_dist,
        pressed_out,
    );
}

/// Applies the corpse, rescue and radio prompts and the pickup sound, in order.
pub(super) fn apply_world_prompts(
    play_state: &mut crate::play::PlayState,
    audio: &mut Option<audio::Audio>,
    corpse_prompt: Option<String>,
    rescue_interact: Option<&crate::rescue_play::RescueInteract>,
    radio_interact: Option<&crate::metro_radio::RadioInteract>,
    other_dist: &mut f32,
) {
    if let Some(text) = corpse_prompt {
        play_state.set_prompt(text);
    }
    if let Some(r) = rescue_interact {
        if let Some(text) = &r.prompt {
            play_state.set_prompt(text.clone());
        }
        *other_dist = (*other_dist).min(r.distance);
    }
    if let Some(r) = radio_interact {
        if let Some(text) = &r.prompt {
            play_state.set_prompt(text.clone());
        }
        *other_dist = (*other_dist).min(r.distance);
    }
    if let (true, Some(a)) = (play_state.picked_up, audio.as_mut()) {
        a.event("pickup", None);
    }
}

/// The safe house tick and its effect; returns whether no safe house prompt is active and its prompt.
#[allow(clippy::too_many_arguments)]
pub(super) fn safe_house_frame(
    session: &SessionState,
    play: &mut PlaySide,
    actors: &ActorsState,
    world: &WorldState,
    ui: &mut UiState,
    ppos: Vec3,
    pressed: bool,
    free_world: bool,
    other_dist: &mut f32,
) -> (bool, Option<String>) {
    let Some(play_state) = play.play.as_mut() else {
        return (free_world, None);
    };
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
        apply_safe_house_effect(
            effect,
            &mut play.clock,
            &mut play.hour,
            ui,
            &play.safe_house,
            play_state,
        );
    }
    if let Some(r) = &safe_interact
        && r.prompt.is_some()
    {
        *other_dist = (*other_dist).min(r.distance);
    }
    let safe_absent = safe_interact.is_none();
    (safe_absent, safe_interact.and_then(|r| r.prompt))
}

/// Tills, plants or harvests at a farm plot in front and applies its prompt and toast.
#[allow(clippy::too_many_arguments)]
fn farm_interact(
    play_state: &mut crate::play::PlayState,
    world: &WorldState,
    ppos: Vec3,
    facing: Vec3,
    pressed: bool,
    bed: bool,
    free_world: bool,
    other_dist: &mut f32,
    pressed_out: &mut bool,
) {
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
                *other_dist = (*other_dist).min(2.0);
            }
            if let Some(t) = toast {
                play_state.show_toast(t);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
                // The farm used the press (a planting or a harvest): the horse may not also use it (R51-06b)
                if farm_press {
                    *pressed_out = false;
                }
            }
        }
    }
}
