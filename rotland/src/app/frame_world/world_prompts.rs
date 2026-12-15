//! World prompts for one frame: rescue and radio interactions, the safe house, the rooftop trader,
//! beds, crates, farm plots and pickups. Each takes the prompt that is nearest to the player.

use glam::{Vec2, Vec3};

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
    // V10 W4 B4: boards at a claim use the breaching numbers (same code as base boarding).
    let board_rules = play.breach.cfg.as_ref().map_or_else(game::claims::BoardRules::default, |c| game::claims::BoardRules {
        board_wood: c.board_wood,
        max_boards: c.max_boards,
        board_seconds: c.board_seconds,
    });
    let mut sleep_hour = None;
    // V3 W6: the Hollow's ending choice opens after its heart fade (run after the prompt chain).
    let mut hollow_end = false;
    let corpse_prompt = focus.corpse_prompt.take();
    let (free_world, rescue_interact, radio_interact) =
        rescue_radio_ticks(play, actors, world, ui, ppos, free, pressed, dt);
    let (safe_absent, safe_prompt) =
        safe_house_frame(session, play, actors, world, ui, ppos, pressed, free_world, &mut other_dist);
    // V10 Q-B: livestock (wild animals walk, E snare / pen / lure). Runs before the prompt chain.
    let livestock_prompt = crate::livestock::world_frame(dt, world, play, ppos, facing, free_world && pressed && !ui.e_used);
    if livestock_prompt.as_ref().is_some_and(|lp| lp.consumed) {
        ui.e_used = true;
        focus.pressed = false;
    }
    if let Some(play_state) = play.play.as_mut() {
        if let Some(lp) = livestock_prompt.as_ref() {
            play_state.set_prompt(lp.text.clone());
            other_dist = other_dist.min(lp.dist);
        }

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
        // V3 W6: a mystery note or symbol in reach (E reads it); strange places speak at night.
        if free_world
            && safe_absent
            && npc_none
            && !play_state.has_prompt()
            && let Some(id) = crate::mystery_play::near_read_id(play_state, ppos)
        {
            play_state.set_prompt("[E] Read".to_string());
            other_dist = other_dist.min(crate::mystery_play::READ_REACH_M);
            if focus.pressed && !ui.e_used {
                ui.e_used = true;
                focus.pressed = false;
                crate::mystery_play::read_fragment(play_state, &id);
            }
        }
        if free_world {
            crate::mystery_play::place_frame(play_state, ppos, game::camp_nights::is_night_hour(play.hour));
        }
        // V3 W6: E at the Hollow's sealed door or heart (the mine's deepest hall).
        let hollow_active = free_world && safe_absent && npc_none && !play_state.has_prompt();
        let e_press = hollow_active && focus.pressed && !ui.e_used;
        let crate::play::PlayState { mystery, inventory, .. } = play_state;
        let has_keycard = mystery.keycard_item().is_some_and(|id| inventory.has(id, 1));
        let frame = mystery.hollow_frame(ppos, has_keycard, hollow_active, e_press, dt);
        if let Some((text, dist)) = frame.prompt {
            play_state.set_prompt(text);
            other_dist = other_dist.min(dist);
        }
        if frame.used_e {
            ui.e_used = true;
            focus.pressed = false;
        }
        if let Some(line) = frame.toast {
            play_state.show_toast(line);
        }
        hollow_end |= frame.open_ending;
        // PB: the bunker hatch and the sewer manhole show their E prompt when the player stands by them
        if free_world && npc_none && !play_state.has_prompt()
            && let Some(text) = inside_entry_prompt(world, ppos)
        {
            play_state.set_prompt(text.to_string());
        }
        // V10 P1 PE: a parked car in reach also shows the vehicle bay prompt (key Y)
        if free_world && npc_none && crate::vehicle_bay::input::car_in_reach(actors, ppos).is_some() {
            let base = play_state.prompt_text().to_string();
            let text = if base.is_empty() {
                crate::vehicle_bay::input::PROMPT.to_string()
            } else {
                format!("{base}   {}", crate::vehicle_bay::input::PROMPT)
            };
            play_state.set_prompt(text);
        }
        // V10 W4 B4: a claimed safehouse's bed, chest or flag in reach
        let claim_prompt = if free_world && safe_absent && npc_none && !play_state.has_prompt() {
            let crate::play::PlayState { claims, inventory, hotbar, .. } = play_state;
            claims.interact_tick(
                dt,
                ppos,
                focus.pressed && !ui.e_used,
                focus.shift,
                board_rules,
                inventory,
                hotbar,
            )
        } else {
            None
        };
        if let Some(prompt) = claim_prompt {
            play_state.set_prompt(prompt.text);
            other_dist = other_dist.min(prompt.distance);
            if prompt.consumed {
                ui.e_used = true;
                focus.pressed = false;
            }
            match prompt.effect {
                Some(crate::claims::ClaimEffect::Slept { hour }) => {
                    let toast = play_state.claims.config().map(|c| c.prompts.slept.clone());
                    sleep_hour = Some((hour, toast));
                }
                Some(crate::claims::ClaimEffect::OpenStorage) => {
                    ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Bank));
                }
                None => {}
            }
        }
        // V10 P3 RF: a freed town's outpost trader (small stock) and its waiting supply crate
        // new: DECISIONS 2026-12-11 (3 m outpost reach when data did not load)
        if free_world && npc_none && !play_state.has_prompt() {
            let range = play.reclaim.cfg().map_or(3.0, |c| c.outpost.interact_range_m);
            if let Some(dist) = play.reclaim.outpost_trader_near(ppos, range) {
                play_state.set_prompt("[E] Outpost trader".into());
                other_dist = other_dist.min(dist);
                if focus.pressed && !ui.e_used {
                    play.safe_house.shop_on_roof = false;
                    play.reclaim.open_outpost_shop();
                    ui.camp_ui = Some(camp_ui::CampUiState::new(camp_ui::CampScreen::Shop));
                    ui.e_used = true;
                }
            }
        }
        if free_world && npc_none && !play_state.has_prompt() {
            let range = play.reclaim.cfg().map_or(3.0, |c| c.outpost.interact_range_m);
            if let Some(prompt) = play.reclaim.supply_interact(
                ppos,
                focus.pressed && !ui.e_used,
                &mut play_state.inventory,
                range,
            ) {
                play_state.set_prompt(prompt.text);
                other_dist = other_dist.min(prompt.distance);
                if prompt.opened {
                    play_state.hotbar.on_inventory_changed(&play_state.inventory);
                    ui.e_used = true;
                    focus.pressed = false;
                }
            }
        }
        // V10 P3 RF: a roadside survivor waits with a pending road event (E shares food)
        let road_prompt = if free_world && npc_none && !play_state.has_prompt() {
            let crate::play::PlayState { road_events, inventory, hotbar, camp, .. } = play_state;
            let p = road_events.interact_tick(
                ppos,
                focus.pressed && !ui.e_used,
                inventory,
                &mut camp.factions,
                &camp.factions_config,
            );
            if p.as_ref().is_some_and(|q| q.consumed) {
                hotbar.on_inventory_changed(inventory);
            }
            p
        } else {
            None
        };
        if let Some(prompt) = road_prompt {
            play_state.set_prompt(prompt.text);
            other_dist = other_dist.min(prompt.distance);
            if prompt.consumed {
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
    // Sleeping moves the clock forward to the morning hour and saves at the end of the frame.
    if let Some((hour, toast)) = sleep_hour {
        let now = play.clock.hour;
        let hours = if now < hour { hour - now } else { 24.0 - now + hour };
        play.clock.advance_hours(hours);
        play.hour = play.clock.hour;
        if let Some(play_state) = play.play.as_mut() {
            play_state.claims.pending_save = true;
            // V10 W8 S7: a bed clears fatigue
            play_state.fatigue.state.rest(&play_state.fatigue.cfg, true);
            if let Some(text) = toast {
                play_state.show_toast(text);
            }
        }
    }
    // V10 W8 S7: a pass-out at full fatigue loses 2 game hours
    let pass_out = play.play.as_mut().and_then(|p| p.fatigue.state.take_pass_out());
    if let Some(hours) = pass_out {
        play.clock.advance_hours(hours);
        play.hour = play.clock.hour;
    }
    if hollow_end {
        crate::endgame::wire::open_choice(play, world);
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

/// PB: the E prompt for the bunker hatch / hall and the sewer manhole / junction, when the player
/// stands within range of that entry spot on the ground.
fn inside_entry_prompt(world: &WorldState, ppos: Vec3) -> Option<&'static str> {
    use crate::bunker::BunkerSpot;
    use crate::inside_world::bunker as bunker_entry;
    use crate::inside_world::sewers as sewers_entry;
    use crate::sewers::SewerSpot;
    let here = Vec2::new(ppos.x, ppos.z);
    if let Some(hall) = world.bunker.as_ref().and_then(|b| b.spot_pose(BunkerSpot::Hall))
        && bunker_entry::within_entry_range(here, hall.xz)
    {
        return Some(bunker_entry::LEAVE_PROMPT);
    }
    if let Some(hatch) = world.bunker.as_ref().and_then(|b| b.spot_pose(BunkerSpot::Hatch))
        && bunker_entry::within_entry_range(here, hatch.xz)
    {
        return Some(bunker_entry::ENTER_PROMPT);
    }
    if let Some(junction) = world.sewers.as_ref().and_then(|s| s.spot_pose(SewerSpot::Junction))
        && sewers_entry::within_entry_range(here, junction.xz)
    {
        return Some(sewers_entry::LEAVE_PROMPT);
    }
    if let Some(manhole) = world.sewers.as_ref().and_then(|s| s.spot_pose(SewerSpot::Manhole))
        && sewers_entry::within_entry_range(here, manhole.xz)
    {
        return Some(sewers_entry::ENTER_PROMPT);
    }
    None
}
