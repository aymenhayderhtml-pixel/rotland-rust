//! Save game capture, loading, and menu actions.

use super::state::{ActorsState, PlaySide, SessionState, UiState, WorldState};
use crate::{menus, session};

/// How many backup copies to keep per slot, from `data/save_backup.json` (`keepCount`).
/// Logs a warning and returns 0 (no backups) when the file cannot be read (R70-01/06).
pub fn backup_keep_count() -> usize {
    let path = paths::repo_path("data/save_backup.json");
    let parsed = std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|text| save::backup::BackupConfig::from_json(&text).map_err(|e| e.to_string()));
    match parsed {
        Ok(config) => config.keep_count,
        Err(e) => {
            log::warn!("save backups off: cannot read {}: {e}", path.display());
            0
        }
    }
}

/// Reads a slot. When the main file is broken or missing and a backup copy was used, logs it.
pub fn read_slot_logged(slots: &save::Slots, slot: usize) -> Result<save::SaveFile, save::SaveError> {
    let loaded = slots.read_with_source(slot)?;
    if let Some(n) = loaded.from_backup {
        log::warn!("slot {slot}: main save broken or missing, loaded backup .bak{n}");
    }
    Ok(loaded.file)
}

/// Writes the game into the active slot (over the file it came from).
pub fn save_now(
    session: &mut SessionState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
) {
    // Teammates' health goes onto their recruits first, so the guild saves it (R23-N5)
    super::frame_team::write_health_back(play);
    let (Some(slots), Some(p), Some(rig), Some(c), Some(play_state), Some(w)) = (
        session.slots.as_ref(),
        actors.player_ctrl.as_ref(),
        actors.camera_rig.as_ref(),
        actors.combat.as_ref(),
        play.play.as_ref(),
        world.world_gen.as_ref(),
    ) else {
        return;
    };
    let spawn = play_state
        .camp
        .settlements
        .try_respawn_point(w.settlements(), w.config())
        .unwrap_or_else(|| w.settlements()[0].respawn_point(w.config()));
    let snap = session::Snapshot {
        seed: session.seed,
        player: p,
        rig,
        health: c.health.current(),
        spawn,
        clock: &play.clock,
        play: play_state,
        play_time: session.play_time,
        trees: Some(&world.trees),
        poi_zombies: world.poi_zombies.as_ref(),
        weather: play.weather.as_ref().map(|w| w.to_save()),
        body_temp: play.temperature.as_ref().map(|t| t.value()),
    };
    let mut file = session::capture(session.loaded_save.as_ref(), &snap);
    crate::rescue_play::save_rescued_ids(play.rescue.as_ref(), &mut file);
    if let Some(d) = &actors.dogs {
        file.systems.extra.insert(game::DOG_SAVE_ID.into(), d.sim.to_save());
    }
    if let Some(c) = &actors.cars {
        file.systems.extra.insert(game::CAR_SYSTEM_ID.into(), c.to_save());
    }
    if let Some(b) = &actors.bikes {
        file.systems
            .extra
            .insert(crate::bike_save::KEY.into(), crate::bike_save::to_extra(b));
    }
    if let Some(o) = &world.ore {
        file.systems.extra.insert(game::MINE_ORE_SAVE_ID.into(), o.to_save());
    }
    if let Some(mz) = &world.mine_zombies {
        file.systems.extra.insert(
            crate::mine::zombies::MINE_ZOMBIES_SAVE_ID.into(),
            mz.to_save(),
        );
    }
    // V10 Z4: killed boss ids and each boss's damaged health
    if let Some(bs) = &world.bosses {
        file.systems
            .extra
            .insert(crate::bosses::SAVE_KEY.into(), bs.to_save());
    }
    // V10 W4B: the bunker zombie dead/respawn map
    if let Some(bz) = &world.bunker_zombies {
        file.systems.extra.insert(
            crate::bunker::zombies::BUNKER_ZOMBIES_SAVE_ID.into(),
            bz.to_save(),
        );
    }
    // V10 W5 W4C: the sewer zombie dead/respawn map
    if let Some(sz) = &world.sewers_zombies {
        file.systems.extra.insert(
            crate::sewers::zombies::SEWERS_ZOMBIES_SAVE_ID.into(),
            sz.to_save(),
        );
    }
    // V10 PD: hospital zombie dead/respawn map
    if let Some(h) = &world.hospital {
        file.systems
            .extra
            .insert(crate::hospital::HOSPITAL_SAVE_ID.into(), h.zombies.to_save());
    }
    // V10 W4 Z3: plague nests (HP, destroyed and seen by nest id)
    file.systems
        .extra
        .insert(game::nests::NESTS_SAVE_ID.into(), play.nests.to_save());
    // V10 W5 W7: radio towers (climbed by tower id)
    file.systems
        .extra
        .insert(game::towers::TOWERS_SAVE_ID.into(), play.towers.to_save());
    // V10 N6: town reclaim (kills, freed towns, drop days)
    file.systems
        .extra
        .insert(game::reclaim::RECLAIM_SAVE_ID.into(), play.reclaim.to_save());
    // V10 P3: endings reached (victory paths)
    file.systems.extra.insert(game::endgame::SAVE_ID.into(), play.endgame.save_value());
    // V10 Z7: livestock (penned animals and snares)
    file.systems
        .extra
        .insert(crate::livestock::LIVESTOCK_SAVE_ID.into(), play.livestock.to_save());
    // V10 W6: world aging (highest day seen)
    file.systems.extra.insert(game::world_aging::SAVE_KEY.into(), play.world_aging.to_save());
    // V10 W5 B3: the placed traps (kind, position, wear left and turret ammo)
    file.systems
        .extra
        .insert(game::traps::TRAPS_SAVE_ID.into(), play.traps.to_save());
    // V10 W5 S6: the gas mask and the filter left in it
    file.systems
        .extra
        .insert(game::hygiene::HYGIENE_SAVE_ID.into(), play_state.hygiene.to_save());
    if let Some(h) = &actors.horses {
        file.systems.extra.insert(crate::horse_save::KEY.into(), crate::horse_save::to_extra(&h.sim));
    }
    if let Some(b) = &actors.boats {
        file.systems
            .extra
            .insert(crate::boat_save::KEY.into(), crate::boat_save::to_extra(b));
    }
    // V6: rafts, skiffs and docks
    file.systems.extra.insert(crate::rafts::KEY.into(), actors.rafts.to_save());
    // V10 W5 V4: the carts (position, yaw, hitch and contents)
    if let Some(c) = &actors.carts {
        file.systems
            .extra
            .insert(crate::carts::CARTS_SAVE_ID.into(), c.to_save());
    }
    if let Some(t) = &actors.train {
        file.systems
            .extra
            .insert(crate::train_save::KEY.into(), crate::train_save::to_extra(t));
    }
    if let Some(h) = &actors.handcar {
        file.systems
            .extra
            .insert(game::handcar::SAVE_KEY.into(), game::handcar::to_value(&h.state, &h.ups));
    }
    if let Some(v) = play_state.metro_herds.to_save() {
        file.systems.extra.insert("street_herds".into(), v);
    }
    if let Some(v) = play_state.mega_herds.to_save() {
        file.systems.extra.insert("mega_herds".into(), v);
    }
    // V10 W6 W5: curveball world events (the running event and its days)
    file.systems.extra.insert(
        game::world_events::WORLD_EVENTS_SAVE_ID.into(),
        play_state.world_events.to_save(),
        );
    // V10 N7: roadside events (distance and which ones fired)
    file.systems.extra.insert(
        game::road_events::ROAD_EVENTS_SAVE_ID.into(),
        play_state.road_events.to_save(),
        );
    file.systems.extra.insert(game::MAP_PINS_SAVE_ID.into(), play_state.map_pins.to_save());
    // V10 P6: the journal (only the ids of the entries the player unlocked)
    file.systems
        .extra
        .insert(game::journal::JOURNAL_SAVE_ID.into(), play_state.journal.to_save());
    // V10 N5: the main story progress
    file.systems
        .extra
        .insert(game::main_quest::SAVE_ID.into(), play_state.main_quest.state().to_save());
    // V3 W6: the mystery fragments found (old saves have none)
    file.systems.extra.insert(game::mystery::MYSTERY_SAVE_ID.into(), play_state.mystery.to_save());
    // V10 W1: the season state (the clock day still decides it each frame)
    file.systems
        .extra
        .insert(world::seasons::SAVE_ID.into(), play.seasons.to_save());
    // V3 W1: the living region (territory owners, day and RNG)
    file.systems.extra.insert(
        game::region::REGION_SAVE_ID.into(),
        play.region_play.save_value(),
    );
    // V3 W4: the Rot's kill pressure per territory
    file.systems.extra.insert(
        game::adapt::ADAPT_SAVE_ID.into(),
        play.rot_adapt.save_value(),
    );
    // V3 W7: recent war events, so the smoke columns survive a reload
    file.systems.extra.insert(crate::war_smoke::SAVE_KEY.into(), crate::war_smoke::save_value());
    if let Some(v) = play.metro_radio.to_save() {
        file.systems.extra.insert("metro_radio".into(), v);
    }
    play.safe_house.save_into(&mut file.systems.extra);
    play.mine_shop.save_into(&mut file.systems.extra);
    // Weapons saving: equipped weapon in hand and loaded magazine rounds
    let equipped = if let Some(gun) = &play_state.gun {
        gun.id.clone()
    } else if let Some(wid) = c.weapon_id() {
        wid.to_string()
    } else {
        String::new()
    };
    let magazines = play_state.shooting().all_magazines();
    file.systems.weapons = Some(save::WeaponsSaveData {
        equipped,
        magazines,
    });
    // Settlements saving: visited safe zones and respawn camp
    let mut visited: Vec<String> = play_state.camp.settlements.visited().iter().cloned().collect();
    visited.sort();
    file.systems.settlements = Some(save::SettlementsSaveData {
        visited,
        respawn: play_state.camp.settlements.respawn_id().map(|s| s.to_string()),
        camp_upgrades: play_state.camp.upgrades_to_save(),
    });
    // Base building saving: placed base parts
    file.systems.base = Some(play.build_mode.to_save());
    // V10-W2: power fuel and battery
    file.systems.extra.insert(crate::power_play::POWER_SAVE_ID.into(), play.power.to_save());
    // V10 S4: comfort and the Rested buff
    file.systems.extra.insert(
        crate::comfort_play::COMFORT_SAVE_ID.into(),
        crate::comfort_play::to_save(&play.comfort),
    );
    // V10 W4 B4: claimed safehouses and their boards
    play_state.claims.save_into(&mut file.systems.extra);
    // V10 W8 S7: fatigue value
    play_state.fatigue.save_into(&mut file.systems.extra);
    // V10 PG: camp member jobs (keyed by resident index)
    if let Some(v) = crate::camp_jobs_play::to_save(actors) {
        file.systems.extra.insert(game::camp_jobs::JOBS_SAVE_ID.into(), v);
    }
    // V10 N3: camp morale roster
    if let Some(npcs) = actors.camp_npcs.as_ref() {
        file.systems.extra.insert(game::morale::MORALE_SAVE_ID.into(), npcs.director.morale_to_save());
    }
    // V10 S2: worn clothing and its wetness
    file.systems
        .extra
        .insert(game::clothing::SAVE_ID.into(), play_state.clothing.to_save());
    // V10 P5: bag loadouts
    file.systems.extra.insert("loadouts".into(), play_state.loadouts.to_save());
    match slots.write(session.active_slot as usize, &file) {
        Ok(()) => {
            log::info!(
                "saved slot {} to {}",
                session.active_slot,
                slots.path_for(session.active_slot as usize).unwrap_or_else(|_| std::path::PathBuf::new()).display()
            );
            session.slot_cards = session::summaries(slots);
            session.loaded_save = Some(file);
        }
        Err(e) => log::warn!("save to slot {} failed: {e:?}", session.active_slot),
    }
}

/// Closes pause and main menus, returning mouse capture to the game.
pub fn close_menus(ui: &mut UiState) {
    if let Some(m) = ui.menus.as_mut() {
        m.set_screen(menus::Screen::None);
    }
    ui.cursor_captured = true;
}

/// Does what the player picked in a menu.
pub fn menu_action(
    action: menus::MenuAction,
    session: &mut SessionState,
    world: &WorldState,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    use menus::MenuAction;
    match action {
        MenuAction::Resume => {
            if let Some(m) = ui.menus.as_mut() {
                m.set_screen(menus::Screen::None);
            }
            ui.cursor_captured = true;
        }
        MenuAction::NewGame { slot, setup } => {
            session.active_slot = slot;
            // A fresh world: the seed comes from the clock, like Godot's new game
            let seed = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(42, |d| d.as_nanos() as i32);
            session.pending_world = Some((seed, None));
            // V10 P2: the profession, traits and sandbox picked on the setup screen
            session.new_game_setup = Some(setup);
            play.build_mode.reset();
            super::frame_siege::clear(play);
            close_menus(ui);
        }
        MenuAction::Continue { slot } => {
            let read = session.slots.as_ref().map(|s| read_slot_logged(s, slot as usize));
            match read {
                Some(Ok(file)) => {
                    session.active_slot = slot;
                    if let Some(base) = &file.systems.base {
                        play.build_mode.load_from_save(base);
                    } else {
                        play.build_mode.reset();
                    }
                    super::frame_siege::clear(play);
                    session.pending_world = Some((
                        session::seed_of(&file).unwrap_or(session.seed),
                        Some(file),
                    ));
                    close_menus(ui);
                }
                Some(Err(e)) => log::warn!("slot {slot} not loaded: {e:?}"),
                None => {}
            }
        }
        MenuAction::DeleteSlot { slot } => {
            if let Some(slots) = &session.slots {
                if let Err(e) = slots.delete(slot as usize) {
                    log::warn!("slot {slot} not deleted: {e:?}");
                }
                session.slot_cards = session::summaries(slots);
            }
        }
        MenuAction::SaveAndQuitToMenu => {
            save_now(session, world, actors, play);
            if let Some(m) = ui.menus.as_mut() {
                m.set_screen(menus::Screen::Main);
            }
        }
        MenuAction::Quit => {
            // Quitting from the pause menu keeps the game; from the main menu there is nothing to save
            if ui.menus.as_ref().is_some_and(|m| *m.screen() == menus::Screen::Paused) {
                save_now(session, world, actors, play);
            }
            session.quit = true;
        }
        MenuAction::SettingsChanged(new) => {
            if let Some(m) = ui.menus.as_mut() {
                m.settings = new;
            }
        }
    }
}
