use super::*;

/// Restores a saved game: metro radio, safe house, horses, boats, the player, cars, world state and the backpack.
pub(super) fn restore_saved_game(
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    session: &mut SessionState,
    save_file: &Option<save::SaveFile>,
    world_gen: &WorldGenerator,
) {
    play.metro_radio = crate::metro_radio::MetroRadioRuntime::default();
    play.safe_house = crate::safe_house_play::SafeHousePlay::load(world_gen, save_file.as_ref());
    play.mine_shop = crate::mine_shop::MineShopPlay::load(Some(world_gen), save_file.as_ref());
    if session.scene == "play" {
        play.mine_shop
            .spawn_scenery(world_gen, &mut actors.gunsmith_world, &mut world.physics);
    }
    // Wild horses and the tamed horse: a new game or an old save starts with none (R51-06b)
    if let Some(h) = actors.horses.as_mut() {
        let ground = |x: f32, z: f32| world.physics.ground_height(x, z).unwrap_or_else(|| world.height(x, z));
        let extra = save_file.as_ref().and_then(|f| f.systems.extra.get(crate::horse_save::KEY));
        crate::horse_save::restore(&mut h.sim, extra, &ground);
    }
    // Rowing boats: where they were left (systems.extra "boats"), or the dock spots (new game, old save)
    let boat_cfg = game::boats::BoatConfig::from_repo().unwrap_or_else(|e| {
        log::warn!("boats.json not loaded, using defaults: {e}");
        game::boats::BoatConfig::default()
    });
    let saved_boats = save_file.as_ref().and_then(|f| f.systems.extra.get(crate::boat_save::KEY));
    actors.boats = world_gen
        .lake()
        .map(|lake| crate::boat_world::BoatWorld::new(lake, saved_boats, boat_cfg));
    // V6: rafts and docks (systems.extra "rafts"); an old save or new world gets the starter raft and skiff
    let saved_rafts = save_file.as_ref().and_then(|f| f.systems.extra.get(crate::rafts::KEY));
    actors.rafts = crate::rafts::RaftWorld::new(saved_rafts);
    if saved_rafts.is_none()
        && let Some(lake) = world_gen.lake()
    {
        actors.rafts.spawn_starters(lake);
    }
    // V10 W5 V4: the hand cart and car trailer (position + contents), or spawned beside the player
    let saved_carts = save_file
        .as_ref()
        .and_then(|f| f.systems.extra.get(crate::carts::CARTS_SAVE_ID));
    let cart_spawn = actors.player;
    {
        let cart_ground = |x: f32, z: f32| {
            world
                .physics
                .ground_height(x, z)
                .unwrap_or_else(|| world.height(x, z))
        };
        actors.carts = Some(crate::carts::CartPlay::new(saved_carts, cart_spawn, &cart_ground));
    }
    // R101: the passenger train on the rail loop (a missing save value starts a fresh train)
    let saved_train = save_file.as_ref().and_then(|f| f.systems.extra.get(crate::train_save::KEY));
    actors.train = Some(crate::train_play::TrainWorld::new(
        world_gen,
        saved_train,
        session.seed as u64,
    ));
    // V5: the rail handcar (a missing save value parks it past the first station)
    let saved_handcar = save_file.as_ref().and_then(|f| f.systems.extra.get(game::handcar::SAVE_KEY));
    actors.handcar = Some(crate::handcar::HandcarWorld::new(saved_handcar, world_gen.rail()));
    // The river boat (R50-08): its saved place, or moored at the mire_creek stretch (old saves too)
    if let (Some(bw), Some(reach)) = (actors.boats.as_mut(), crate::boat_river::reach_for_world(world_gen)) {
        bw.add_river_boat(reach, world_gen);
    }
    // A saved game: the player where they were, the clock, the backpack and the emptied crates
    if let Some(file) = &save_file {
        if let (Some(r), Some(p), Some(rig)) = (
            crate::session::restore(file),
            actors.player_ctrl.as_mut(),
            actors.camera_rig.as_mut(),
        ) {
            p.position = r.position;
            p.yaw = r.body_yaw;
            rig.yaw = r.camera_yaw;
            rig.pitch = r.camera_pitch;
            actors.player = r.position;
            // --hour (screenshots) wins over the saved hour
            if !play.clock_frozen {
                play.clock.set_time(r.hour);
                play.hour = play.clock.hour;
            }
            play.clock.day = r.day.max(1);
            // V10 W1: the saved season (old saves have no key; the clock day decides it anyway)
            play.seasons
                .from_save(file.systems.extra.get(world::seasons::SAVE_ID));
            session.play_time = r.play_time;
            if let Some(c) = actors.combat.as_mut() {
                crate::downed_play::restore_health(c, &mut actors.downed, r.health);
            }
        }
        // MINE-5: the ore rocks of the mine, with the rocks broken before the save (old saves: all standing)
        world.ore = crate::mine::ore::build(world_gen);
        if let (Some(o), Some(v)) = (world.ore.as_mut(), file.systems.extra.get(game::MINE_ORE_SAVE_ID)) {
            o.from_save(v);
        }
        // V10 W4 Z3: plague nests (built from the world seed first, then the saved HP/destroyed/seen)
        play.nests.ensure_built(world_gen);
        if let Some(v) = file.systems.extra.get(game::nests::NESTS_SAVE_ID) {
            play.nests.load_from_save(v);
        }
        // V10 W5 W7: radio towers (built from the world seed first, then the saved climbed flags)
        play.towers.ensure_built(world_gen);
        if let Some(v) = file.systems.extra.get(game::towers::TOWERS_SAVE_ID) {
            play.towers.load_from_save(v);
        }
        // V10 N6: town reclaim (old saves have no key: nothing freed)
        if let Some(v) = file.systems.extra.get(game::reclaim::RECLAIM_SAVE_ID) {
            play.reclaim.load_from_save(v);
        }
        // V10 Z7: livestock (old saves have no key: empty pen)
        play.livestock.ensure_ready();
        if let Some(v) = file.systems.extra.get(crate::livestock::LIVESTOCK_SAVE_ID) {
            play.livestock.load_from_save(v);
        }
        // V10 W6: world aging (old saves have no key: day 0)
        if let Some(v) = file.systems.extra.get(game::world_aging::SAVE_KEY) {
            play.world_aging.load_from_save(v);
        }
        // V10 W5 B3: placed traps (old saves have no key: none)
        if let Some(v) = file.systems.extra.get(game::traps::TRAPS_SAVE_ID) {
            play.traps.load_from_save(v);
        }
        // MINE-7: mine zombie dead/respawn map (old saves have no key; runtime builds fresh).
        if let Some(v) = file.systems.extra.get(crate::mine::zombies::MINE_ZOMBIES_SAVE_ID) {
            if world.mine_zombies.is_none() {
                world.mine_zombies = crate::mine::zombies::build(world_gen);
            }
            if let Some(mz) = world.mine_zombies.as_mut() {
                mz.load_save(v);
            }
        }
        // V10 Z4: killed bosses and damaged health (old saves hold a plain id array).
        let empty = serde_json::Value::Null;
        let saved = file
            .systems
            .extra
            .get(crate::bosses::SAVE_KEY)
            .unwrap_or(&empty);
        world.bosses = crate::bosses::build_from_save(saved);
        // V10 W4B: bunker zombie dead/respawn map (old saves have no key; runtime builds fresh).
        if let Some(v) = file.systems.extra.get(crate::bunker::zombies::BUNKER_ZOMBIES_SAVE_ID) {
            if world.bunker_zombies.is_none() {
                world.bunker_zombies = crate::bunker::zombies::build(world_gen);
            }
            if let Some(bz) = world.bunker_zombies.as_mut() {
                bz.load_save(v);
            }
        }
        // V10 W5 W4C: sewer zombie dead/respawn map (old saves have no key; runtime builds fresh).
        if let Some(v) = file.systems.extra.get(crate::sewers::zombies::SEWERS_ZOMBIES_SAVE_ID) {
            if world.sewers_zombies.is_none() {
                world.sewers_zombies = crate::sewers::zombies::build(world_gen);
            }
            if let Some(sz) = world.sewers_zombies.as_mut() {
                sz.load_save(v);
            }
        }
        // V10 PD: hospital zombie dead/respawn map (the hospital is built at stream start).
        if let (Some(v), Some(h)) = (file.systems.extra.get(crate::hospital::HOSPITAL_SAVE_ID), world.hospital.as_mut()) {
            h.load_save(v);
        }
        if let (Some(c), Some(v)) = (actors.cars.as_mut(), file.systems.extra.get(game::CAR_SYSTEM_ID)) {
            c.from_save(v);
        }
        if let (Some(b), Some(v)) = (
            actors.bikes.as_mut(),
            file.systems.extra.get(crate::bike_save::KEY),
        ) {
            crate::bike_save::restore(b, Some(v));
        }
        actors.riding = game::Riding::None;
        // V10-W2: power fuel and battery (the base parts were loaded with the save)
        if let Some(v) = file.systems.extra.get(crate::power_play::POWER_SAVE_ID) {
            play.power.restore(v);
        }
        // V10 S4: comfort and the Rested buff
        if let Some(v) = file.systems.extra.get(crate::comfort_play::COMFORT_SAVE_ID) {
            crate::comfort_play::from_save(&mut play.comfort, v);
        }
        if let Some(ws) = &file.systems.worldstate {
            world
                .trees
                .from_save(&serde_json::json!({ "fallen_trees": ws.fallen_trees }));
            if let Some(pz) = world.poi_zombies.as_mut() {
                pz.from_save(&serde_json::json!({ "visited_pois": ws.visited_pois }));
            }
        }
        if let (Some(d), Some(v)) = (actors.dogs.as_mut(), file.systems.extra.get(game::DOG_SAVE_ID)) {
            d.sim.from_save(v);
        }
        if let Some(play_state) = play.play.as_mut() {
            // V10 W4 B4: claimed safehouses and their boards (old saves have no key: none)
            play_state
                .claims
                .restore(file.systems.extra.get(crate::claims::CLAIMS_SAVE_ID));
            // V10 W8 S7: fatigue value (old saves: 0)
            play_state.fatigue.restore(file.systems.extra.get(crate::fatigue_play::FATIGUE_SAVE_ID));
            if let Some(v) = file.systems.extra.get("street_herds") {
                play_state.metro_herds.restore_save(v);
            }
            if let Some(v) = file.systems.extra.get("mega_herds") {
                play_state.mega_herds.restore_save(v);
            }
            // V10 W6 W5: curveball world events (old saves have no key: none running)
            if let Some(v) = file.systems.extra.get(game::world_events::WORLD_EVENTS_SAVE_ID) {
                play_state.world_events.restore_save(v);
            }
            // V10 N7: roadside events (old saves keep the fresh roll)
            if let Some(v) = file.systems.extra.get(game::road_events::ROAD_EVENTS_SAVE_ID) {
                play_state.road_events.restore_save(v);
            }
            // V10 P3: endings reached (old saves: none yet)
            if let Some(v) = file.systems.extra.get(game::endgame::SAVE_ID) {
                play.endgame.load(Some(v));
            }
            if let Some(v) = file.systems.extra.get(game::MAP_PINS_SAVE_ID) {
                play_state.map_pins.from_save(v);
            }
            // V10 P6: the journal entries unlocked before the save (old saves: none yet)
            if let Some(v) = file.systems.extra.get(game::journal::JOURNAL_SAVE_ID) {
                play_state.journal.from_save(v);
            }
            // V10 N5: the main story (old saves: nothing read yet)
            if let Some(v) = file.systems.extra.get(game::main_quest::SAVE_ID) {
                let _ = play_state.main_quest.state_mut().from_save(v);
            }
            // V3 W6: the mystery fragments found (old saves: nothing read yet)
            if let Some(v) = file.systems.extra.get(game::mystery::MYSTERY_SAVE_ID) {
                play_state.mystery.load_save(v);
            }
            if let Some(v) = file.systems.extra.get("metro_radio") {
                play.metro_radio.restore_save(v);
            }
            // V10 S2: worn clothing and wetness (old saves have no key: nothing worn)
            if let Some(v) = file.systems.extra.get(game::clothing::SAVE_ID) {
                play_state.clothing.from_save(v);
            }
            // V10 P5: bag loadouts (old saves have no key: empty slots)
            if let Some(v) = file.systems.extra.get("loadouts") {
                play_state.loadouts = crate::hub_ui::bag_tools::BagLoadouts::from_save(v);
            }
            // V10 W5 S6: the gas mask and its filter (old saves have no key: mask off, full filter)
            if let Some(v) = file.systems.extra.get(game::hygiene::HYGIENE_SAVE_ID) {
                play_state.hygiene.from_save(v);
            }
            // V10 PG: camp member jobs (an old save has no key: nobody has a job)
            if let Some(f) = save_file.as_ref()
                && let Some(v) = f.systems.extra.get(game::camp_jobs::JOBS_SAVE_ID)
                && let Some(npcs) = actors.camp_npcs.as_mut()
                && let Err(e) = npcs.director.jobs.from_save(v)
            {
                log::warn!("camp jobs not loaded: {e}");
            }
            // V10 N3: camp morale roster (an old save has no key: members are added on the next frame)
            if let Some(f) = save_file.as_ref()
                && let Some(v) = f.systems.extra.get(game::morale::MORALE_SAVE_ID)
                && let Some(npcs) = actors.camp_npcs.as_mut()
            {
                npcs.director.morale_from_save(v);
            }
            let warnings = crate::session::restore_play(file, play_state);
            for w in warnings {
                play_state.show_toast(w);
            }
            // V10 W4 B4: a save made before claim flags existed gets one, so safehouses work there too
            let starter_flags = play_state.claims.config().map_or(0, |c| c.starter_flags);
            if starter_flags > 0 && play_state.inventory.count("claim_flag") == 0 {
                play_state.inventory.add("claim_flag", starter_flags);
                play_state.hotbar.on_inventory_changed(&play_state.inventory);
            }
            // Loaded magazine rounds for every gun (R56-05); old saves have none and stay full
            if let Some(w) = file.systems.weapons.as_ref() {
                play_state.shooting_mut().restore_magazines(&w.magazines);
            }
            let saved_equipped = file.systems.weapons.as_ref().map(|w| w.equipped.as_str());
            play_state.hotbar.fixup_equipped_from_save(saved_equipped, &mut play_state.inventory);
            let change = play_state.equipped_hand_change();
            apply_hand(
                change,
                render,
                play,
                actors,
                world,
            );
        }
    }
    // V10 P2: the sandbox day length of this world (the rest of the setup comes from the save)
    crate::profession_play::apply_loaded_sandbox(play);
    // V3 W1: living region (old saves have no key: starts fresh from data/region.json)
    let saved_region = save_file
        .as_ref()
        .and_then(|f| f.systems.extra.get(game::region::REGION_SAVE_ID));
    play.region_play
        .restore(saved_region, session.seed as u64, play.clock.day);
    // V3 W4: the Rot's memory of how the player kills (old saves have no key: no pressure yet)
    let saved_adapt = save_file
        .as_ref()
        .and_then(|f| f.systems.extra.get(game::adapt::ADAPT_SAVE_ID));
    play.rot_adapt.restore(saved_adapt);
    // V3 W7: recent war events (old saves have no key: no smoke yet)
    let saved_smoke = save_file
        .as_ref()
        .and_then(|f| f.systems.extra.get(crate::war_smoke::SAVE_KEY));
    crate::war_smoke::restore(saved_smoke);
    actors.climb = game::LadderClimb::default();
}
