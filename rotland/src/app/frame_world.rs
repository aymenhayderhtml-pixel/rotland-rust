//! Survival needs, gun shooting, world entity interactions, and camp life updates.

use engine::Input;
use glam::Vec3;

use super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};

mod boarding_prompt;
mod car_interact;
mod corpse_fire;
mod focus;
mod gun;
mod horse_interact;
mod npc_prompts;
mod recruit_revive_prompt;
mod wall_repair_prompt;
mod world_prompts;

/// Ticks survival needs (hunger, thirst) and active crafting timers.
pub fn update_needs(
    dt: f32,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    audio: &mut Option<audio::Audio>,
) {
    let _phase = engine::timing::PhaseScope::new("world streaming");
    // V10 S3: food spoils with game time (60 real seconds = 1 game hour by default).
    let game_hours = if play.clock_frozen {
        0.0
    } else {
        dt / (60.0 * play.clock.minutes_per_game_hour.max(0.001))
    };
    if let (Some(play_state), Some(p), Some(c)) = (
        play.play.as_mut(),
        actors.player_ctrl.as_mut(),
        actors.combat.as_mut(),
    ) {
        let dead = c.is_dead() || actors.downed.is_down();
        // V10 S3: a meal can raise the maximum health for a while.
        c.health.set_max_multiplier(
            play_state.nutrition.max_health_multiplier() * crate::profession_play::mods(play_state).max_health_mul(),
        );
        let (damage, heal) = play_state.needs_tick(
            dt,
            game_hours,
            p.is_sprinting,
            dead,
            (c.health.current(), c.health.max()),
            &mut p.stamina,
        );
        if heal > 0.0 {
            c.health.heal(heal);
        }
        let boost_heal = play_state.boosts.update(dt);
        if boost_heal > 0.0 && !dead {
            c.health.heal(boost_heal);
        }
        let nvg_cfg = play_state.boosts_cfg.night_vision;
        play_state.night_vision.update(dt, &mut play_state.inventory, &nvg_cfg);
        if play_state.surgery.tick(dt)
            && !dead
            && play_state.inventory.remove("surgery_kit", 1)
        {
            c.health.heal(c.health.max());
            let med_xp = play_state.camp.skills.perks().xp_rewards().medical_item;
            play_state.camp.skills.add_xp("medicine", med_xp);
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast("Surgery complete: full health".into());
        }
        if damage > 0.0 {
            let now = actors.downed.last_play_time();
            let ev = c.take_damage_with_downed(
                &[damage],
                &mut actors.downed.machine,
                now,
                false,
            );
            if ev.downed_now {
                log::info!("the player was downed by hunger, thirst or a wound");
            }
            if ev.died {
                if let Some(pv) = actors.player_visual.as_mut() {
                    pv.animator.play_die();
                }
                log::info!("the player died of hunger, thirst or a wound");
            }
        }
        // An infection lowers the effective maximum health: hold the current health under it.
        let hp_cap = c.health.max() * play_state.medical.max_health_multiplier(&play_state.medical_cfg);
        c.health.clamp_to(hp_cap);
        play_state.health_full = c.health.current() >= c.health.max();
        if let Some(toast) = play_state.camp.craft_tick(dt, &mut play_state.inventory, dead, &mut play_state.journal) {
            if let Some(a) = audio.as_mut() {
                a.event("craftDone", None);
            }
            play_state.hotbar.on_inventory_changed(&play_state.inventory);
            play_state.show_toast(toast);
        }
    }
}

/// Guns shooting, reload, bash, and world interaction prompts (crates, NPCs, cars, butchering).
pub fn update_world_interactions(
    input: &Input,
    dt: f32,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut Option<audio::Audio>,
) {
    let _phase = engine::timing::PhaseScope::new("world streaming");
    if let Some(st) = world.streamer.as_ref() {
        let current = st.chunks.len();
        if current > world.last_chunk_count {
            for _ in 0..(current - world.last_chunk_count) {
                engine::timing::count_new_chunk();
            }
        }
        world.last_chunk_count = current;
    }
    let alive_now = !actors.combat.as_ref().is_some_and(|c| c.is_dead()) && !actors.downed.is_down();
    if alive_now && session.scene == "play" && play.play.is_some() && actors.player_ctrl.is_some() {
        gun::gun_block(input, dt, session, render, ui, play, actors, world, audio);
        let mut focus = focus::read_focus(input, ui, session, play, actors, world);
        let lake = world.world_gen.as_ref().and_then(|g| g.lake());
        car_interact::car_block(input, dt, render, play, actors, ui, audio, &mut focus, lake);
        corpse_fire::corpse_block(dt, play, actors, &mut focus);
        corpse_fire::fire_block(play, ui, &mut focus);
        world_prompts::world_block(dt, session, audio, play, actors, world, ui, &mut focus);
        npc_prompts::npc_block(input, play, actors, world, ui, &mut focus);
        // R84: board up or repair a window, door or barricade in front (before the wall repair prompt)
        boarding_prompt::boarding_block(dt, input, play, ui, &mut focus);
        wall_repair_prompt::repair_block(play, actors, world, ui, &mut focus);
        recruit_revive_prompt::recruit_revive_block(input, dt, actors, play, ui, &focus);
        // Horses come last: only when no other prompt is showing and E is unused (R51-06b)
        horse_interact::horse_block(input, dt, play, actors, ui, &mut focus);
        // Dirty water is last of all: E fills only when no other prompt took the press (R57-08)
        world_prompts::fill_water_block(dt, world, actors, play, ui, &mut focus);
        // V10 W5 V4: carts (grab/let go, hitch/unhitch, hold E for storage)
        crate::carts::interact(input, dt, actors, play, ui);
        // V10 W5 W7: hold E at a radio tower to climb it (or down from the top)
        crate::towers::climb_block(input, dt, play, actors, ui);
        // V10 P1 PB: E at the bunker hatch / sewer manhole goes in, E at the inside spot goes back up
        crate::inside_world::entry_play::entry_block(input, world, actors, ui);
    }

    // Zombies chase the living player; while dead they lose the target
    if let (Some(play_state), Some(z), Some(w), Some(p)) = (
        play.play.as_mut(),
        actors.zombies.as_mut(),
        world.world_gen.as_ref(),
        actors.player_ctrl.as_ref(),
    ) {
        let forward = game::yaw_forward(p.yaw);
        let night = !(6.0..20.0).contains(&play.hour);
        // R78: noise this frame (combat noises and screams) feeds the director's pressure
        let noise_events = actors.noises_scratch.len() + actors.scream_noises.len();
        play_state.spawn_tick(dt, actors.player, forward, night, z, &world.physics, w, noise_events, &mut play.rot_adapt, &play.region_play);
        play_state.metro_herds.tick(
            session.play_time,
            play.clock.day,
            actors.player,
            play_state.spawner_hard_cap(),
            z,
            &world.physics,
            w,
            session.seed as u64,
            &mut play.rot_adapt,
            &play.region_play,
        );
        play_state.stadium_horde.tick(
            play.hour,
            actors.player,
            play_state.spawner_hard_cap(),
            z,
            &world.physics,
            w,
        ); // R45-05
    }
    if !play.clock_frozen {
        let before = play.clock.day as f32 * 24.0 + play.clock.hour;
        play.clock.advance(dt);
        play.hour = play.clock.hour;
        // Fires burn in game hours (Godot Campfire: 5 h per load of wood)
        let hours = play.clock.day as f32 * 24.0 + play.clock.hour - before;
        play.elapsed_hours = hours.max(0.0);
        if let Some(play_state) = play.play.as_mut() {
            play_state.camp.campfires.advance_hours(hours.max(0.0));
        }
    } else {
        play.elapsed_hours = 0.0;
    }
    if let Some(play_state) = play.play.as_mut() {
        for f in play_state.camp.campfires.campfires_mut() {
            f.visuals.update(dt);
        }
    }
    if let Some(c) = actors.camp_npcs.as_mut() {
        let alive = !actors.combat.as_ref().is_some_and(|cb| cb.is_dead());
        let player = alive.then_some(actors.player);
        c.update_with_nav(dt, play.hour, player, Some(&world.nav.system), Some(&world.physics));
    }
    if let Some(rv) = actors.rescue_view.as_mut() {
        rv.update(dt);
    }
    actors.gunsmith_world.update(dt);
}

fn metro_radio_console_pos(world_gen: &world::WorldGenerator, player_pos: Vec3) -> Option<Vec3> {
    let metro = world_gen.metro_world()?;
    let plan = world::metro::climb_towers(metro)
        .into_iter()
        .find(|p| p.kind == world::metro::ClimbKind::Landmark)?;
    let t = metro.towers.get(plan.tower)?;
    if (player_pos.x - t.pos.x).abs() > 40.0 || (player_pos.z - t.pos.y).abs() > 40.0 {
        return None;
    }
    let chunk = (
        (t.pos.x / world::WorldGenerator::CHUNK_SIZE).floor() as i32,
        (t.pos.y / world::WorldGenerator::CHUNK_SIZE).floor() as i32,
    );
    world::metro::climb_in_chunk(metro, chunk, &|x, z| world_gen.height(x, z))
        .props
        .into_iter()
        .find(|p| p.model == "radio_console")
        .map(|p| p.position)
}
