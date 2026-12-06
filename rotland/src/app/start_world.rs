//! World building, entity spawning, and save restoration for fresh or continued games.

use std::sync::Arc;

use engine::Gpu;
use game::{CameraRig, Player};
use glam::{Mat4, Vec3};
use world::WorldGenerator;

use super::frame_actors::camera_follow;
use super::frame_input::apply_hand;
use super::state::{
    weapon_model_name, ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState,
    WorldState,
};
use crate::{
    camp_npcs, campfire_mesh, car_solid, combat, dog_view, play, player_visual, wildlife, zombies,
};

/// Builds the world for `session.seed` (and restores a save): ground, props, zombies, player, backpack.
pub fn start_world(
    gpu: &Gpu,
    save_file: Option<save::SaveFile>,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    _ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) {
    actors.car_camera.deactivate();
    actors.open_trunk = None;
    audio.car_horn_cooldown = 0.0;
    audio.trunk_was_open = false;
    if let Some(a) = audio.audio.as_mut() {
        a.set_car_engine(false, 0.0);
    }
    // R86: bullet holes from the old world are gone.
    render.hole_fx.clear();
    render.wet.clear(); // R88: a new world starts dry
    world.physics = physics::PhysicsWorld::default();
    world.streamer = None;
    actors.zombies = None;
    actors.combat = None;
    actors.downed.reset();
    play.play = None;
    play.region_banner.reset();
    play.rescue = None;
    super::frame_team::reset(play);
    super::frame_guild::reset(play);
    actors.player_visual = None;
    actors.backpack_view = None;
    actors.player_ctrl = None;
    actors.camera_rig = None;
    actors.camp_npcs = None;
    actors.rescue_view = None;
    actors.gunsmith_world = Default::default();
    render.attachment_view = None;
    actors.camp_guards = None;
    actors.wildlife = None;
    actors.dogs = None;
    actors.horses = None;
    actors.team_models = None;
    actors.cars = None;
    actors.car_solids = car_solid::ParkedCarSolids::default();
    actors.zombie_voices = Some(game::ZombieVoices::new(session.seed));
    let hf = game::HitFeelConfig::from_repo().unwrap_or_default();
    actors.hit_feel_cfg = hf;
    actors.hit_pause = game::HitPause::new();
    actors.melee_shake = game::MeleeShake::new();
    render.blood_pool = game::BloodPool::new(hf.blood_max_marks);
    render.blood_scratch.clear();
    world.poi_zombies = Some(game::PoiZombies::new(session.seed));
    world.trees = game::TreeFelling::new();
    world.trees.set_seed(session.seed as u64);
    world.falling.clear();
    play.skill_seen.clear();
    session.play_time = 0.0;
    if session.scene == "play" && !play.clock_frozen {
        play.clock = world::time::Clock::new();
        play.hour = play.clock.hour;
    }
    let started = std::time::Instant::now();
    // A broken data file stops the game with a message naming the file, not a crash (CRASH-002)
    let world_gen = match game::load_world_generator(session.seed, paths::repo_path("data")) {
        Ok(g) => g,
        Err(err) => {
            log::error!("{err}");
            eprintln!("Rotland can't start the world: {err}");
            std::process::exit(1);
        }
    };
    if let Some(city) = world_gen.city() {
        log::info!("city core at {:?}", city.origin + glam::Vec2::splat(city.size * 0.5));
    }
    if let Some(lake) = world_gen.lake() {
        log::info!("lake center at {:?}, first dock at {:?}", lake.center, lake.docks.first().map(|d| d.start));
    }
    let config = world_gen.config().clone();
    let camp = world_gen.settlements()[0].clone();
    let spawn = camp.respawn_point(&config);
    actors.player = if session.scene == "forest" && session.start_at.is_none() {
        // The same spot as Godot's benchmark: centre of the densest forest chunk near spawn
        let c = world_gen.densest_forest_near(spawn);
        let (x, z) = (
            (c.x as f32 + 0.5) * WorldGenerator::CHUNK_SIZE,
            (c.y as f32 + 0.5) * WorldGenerator::CHUNK_SIZE,
        );
        Vec3::new(x, world_gen.height(x, z), z)
    } else if let Some((x, z)) = session.start_at {
        Vec3::new(x, world_gen.height(x, z) + game::dev_panel::DEV_TELEPORT_GROUND_OFFSET, z)
    } else {
        spawn
    };

    if session.scene == "play" {
        let mut rig = CameraRig::new();
        let mut player = Player::new(actors.player);
        // Start facing where the camera looks (away from it), not toward it
        player.yaw = rig.yaw;
        actors.player_ctrl = Some(player);
        if session.test_first_person {
            rig.is_first_person = true;
        }
        actors.camera_rig = Some(rig);
    }

    if let Some(pack) = &render.pack {
        match game::zombie::ZombieDefs::load_default() {
            Ok(defs) => {
                let mut z = zombies::Zombies::new(&gpu.device, pack, defs);
                z.hit_flash_duration = hf.flash_duration_sec;
                actors.zombies = Some(z);
            }
            Err(e) => log::warn!("data/zombies.json: {e}"),
        }
        if session.scene == "play" {
            match wildlife::Wildlife::new(&gpu.device, pack, session.seed) {
                Ok(w) => actors.wildlife = Some(w),
                Err(e) => log::warn!("data/animals.json: {e}"),
            }
            match game::Cars::from_repo() {
                Ok(mut c) => {
                    c.seed = session.seed;
                    actors.cars = Some(c);
                    actors.car_solids = car_solid::ParkedCarSolids::from_pack(pack);
                    render.car_markers = crate::car_visuals::CarMarkers::from_pack(pack);
                    render.car_emissives = None;
                    render.car_smoke.clear();
                }
                Err(e) => log::warn!("data/vehicles.json: {e}"),
            }
            match dog_view::DogView::new(&gpu.device, pack) {
                Ok(d) => actors.dogs = Some(d),
                Err(e) => log::warn!("data/dog.json: {e}"),
            }
            match crate::horse_view::HorseView::new(&gpu.device, pack) {
                Ok(h) => actors.horses = Some(h),
                Err(e) => log::warn!("horse data: {e}"),
            }
            actors.team_models = Some(crate::companion_model::CompanionModels::new(&gpu.device, pack));
            match play::PlayState::new(session.seed as u64) {
                Ok(state) => play.play = Some(state),
                Err(e) => log::warn!("play systems not loaded: {e}"),
            }
            let equipped_item = play.play.as_ref().and_then(|p| p.hotbar.equipped_item_id());
            let equipped_weapon = play.play.as_ref().and_then(|p| p.equipped_weapon());
            let is_gun = equipped_weapon.as_ref().is_some_and(|d| d.is_gun());
            let combat = combat::Combat::new(if is_gun { "" } else { equipped_item.unwrap_or("") });
            if is_gun
                && let Some(play_state) = play.play.as_mut()
            {
                play_state.gun = equipped_weapon.clone();
            }
            actors.combat = Some(combat);
            let weapon_model = equipped_weapon.as_ref().and_then(weapon_model_name);
            actors.player_visual = Some(player_visual::PlayerVisual::load(
                &gpu.device,
                pack,
                "human_player",
                weapon_model.as_deref(),
            ));
            actors.backpack_view =
                Some(crate::backpack_view::BackpackView::load(&gpu.device, pack));
            render.attachment_view =
                Some(crate::attachment_view::AttachmentView::new(&gpu.device, pack));
        }
    }
    // The camp's people (play scene)
    if let (Some(pack), true) = (&render.pack, session.scene == "play") {
        match game::CampLifeDirector::from_data_dir(camp.clone(), paths::repo_path("data")) {
            Ok(director) => {
                let roof = crate::rooftop_npcs::rooftop_people(&world_gen);
                actors.camp_npcs = Some(camp_npcs::CampNpcs::new(&gpu.device, pack, director, roof))
            }
            Err(e) => log::warn!("camp life not loaded: {e}"),
        }
        match game::CampGuards::from_repo() {
            Ok(g) => actors.camp_guards = Some(g.with_camp_center(camp.center).with_seed(session.seed)),
            Err(e) => log::warn!("camp guards not loaded: {e}"),
        }
        actors.rescue_view = Some(crate::rescue_view::RescueView::new(&gpu.device, pack));
        actors.gunsmith_world = crate::gunsmith_play::GunsmithWorld::new(
            &gpu.device,
            pack,
            &world_gen,
            &mut world.physics,
        );
    }
    play.metro_radio = crate::metro_radio::MetroRadioRuntime::default();
    play.safe_house = crate::safe_house_play::SafeHousePlay::load(&world_gen, save_file.as_ref());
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
    // The river boat (R50-08): its saved place, or moored at the mire_creek stretch (old saves too)
    if let (Some(bw), Some(reach)) = (actors.boats.as_mut(), crate::boat_river::reach_for_world(&world_gen)) {
        bw.add_river_boat(reach, &world_gen);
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
            session.play_time = r.play_time;
            if let Some(c) = actors.combat.as_mut() {
                crate::downed_play::restore_health(c, &mut actors.downed, r.health);
            }
        }
        if let (Some(c), Some(v)) = (actors.cars.as_mut(), file.systems.extra.get("cars")) {
            c.from_save(v);
        }
        actors.riding = game::Riding::None;
        if let Some(ws) = &file.systems.worldstate {
            world
                .trees
                .from_save(&serde_json::json!({ "fallen_trees": ws.fallen_trees }));
            if let Some(pz) = world.poi_zombies.as_mut() {
                pz.from_save(&serde_json::json!({ "visited_pois": ws.visited_pois }));
            }
        }
        if let (Some(d), Some(v)) = (actors.dogs.as_mut(), file.systems.extra.get("dog")) {
            d.sim.from_save(v);
        }
        if let Some(play_state) = play.play.as_mut() {
            if let Some(v) = file.systems.extra.get("street_herds") {
                play_state.metro_herds.restore_save(v);
            }
            if let Some(v) = file.systems.extra.get("mega_herds") {
                play_state.mega_herds.restore_save(v);
            }
            if let Some(v) = file.systems.extra.get("metro_radio") {
                play.metro_radio.restore_save(v);
            }
            let warnings = crate::session::restore_play(file, play_state);
            for w in warnings {
                play_state.show_toast(w);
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
    actors.climb = game::LadderClimb::default();
    // The camp's parked car outside the gate, half a tank (Godot CarManager.EnsureCampCar)
    if let (Some(cars), Some(site)) = (actors.cars.as_mut(), world_gen.settlements().first())
        && !cars.has_record(game::CAMP_CAR_ID)
    {
        let local = site.center + site.local(7.0, 0.0, -27.0);
        let at = Vec3::new(local.x, world_gen.height(local.x, local.z) + 1.0, local.z);
        let cfg = cars.config.clone();
        cars.spawn_car(
            game::CAMP_CAR_ID,
            &cfg.camp_colour,
            at,
            site.yaw,
            cfg.camp_fuel_frac * cfg.tank_litres,
            cfg.health,
        );
    }
    if render.campfire_meshes.is_none() {
        render.campfire_meshes = Some(campfire_mesh::CampfireMeshes::new(&gpu.device));
    }
    // The camp's four beds (a loaded save may already have them) and its fire (the model's marker)
    if let Some(play_state) = play.play.as_mut() {
        if let (Some(pack), Some(site)) = (render.pack.as_ref(), world_gen.settlements().first())
            && let Some(m) = pack.find("settlement")
            && let Some(fire) = game::settlement_campfire_from_markers(
                &m.markers,
                Mat4::from_translation(site.center) * Mat4::from_rotation_y(site.yaw),
            )
        {
            play_state.camp.campfires.add(fire);
        }
        play_state.camp.farm.ensure_camp_plots(world_gen.settlements());
        for (id, n) in &session.give {
            play_state.inventory.add(id, *n);
        }
        play_state.hotbar.on_inventory_changed(&play_state.inventory);
    }
    if let (Some(yaw), Some(p), Some(rig)) = (
        session.start_yaw,
        actors.player_ctrl.as_mut(),
        actors.camera_rig.as_mut(),
    ) {
        p.yaw = yaw;
        rig.yaw = yaw;
    }
    // --animals=...,campfire also lays a burning fire 4 m ahead (screenshots)
    if let (true, Some(play_state), Some(p)) = (
        session.near_animals.iter().any(|a| a == "campfire"),
        play.play.as_mut(),
        actors.player_ctrl.as_ref(),
    ) {
        let at = actors.player + game::yaw_forward(p.yaw) * 4.0;
        play_state.camp.campfires.add(game::Campfire::create(Vec3::new(
            at.x,
            world_gen.height(at.x, at.z),
            at.z,
        )));
    }
    session.near_animals.retain(|a| a != "campfire");
    // --campfires=N (R76, night camp scene): N lit fires spread on a ring 8-30 m around the player
    if let Some(play_state) = play.play.as_mut() {
        for k in 0..session.test_campfires {
            let angle = k as f32 * 2.399_963; // golden angle: an even spread
            let radius = 8.0 + (k as f32 * 7.3) % 22.0;
            let at = actors.player + Vec3::new(angle.cos(), 0.0, angle.sin()) * radius;
            play_state.camp.campfires.add(game::Campfire::create(Vec3::new(at.x, world_gen.height(at.x, at.z), at.z)));
        }
    }
    // ...and `dog` gives the player a grown dog beside them
    if let (true, Some(d), Some(p)) = (
        session.near_animals.iter().any(|a| a == "dog"),
        actors.dogs.as_mut(),
        actors.player_ctrl.as_ref(),
    ) {
        let at = actors.player + game::yaw_right(p.yaw) * 2.0;
        let health = d.sim.config.max_health;
        d.sim.spawn_dog(
            Vec3::new(at.x, world_gen.height(at.x, at.z), at.z),
            health,
            game::DogMode::Follow,
            "Rex",
            play.clock.day,
            game::DogGrowth::NO_START,
        );
    }
    session.near_animals.retain(|a| a != "dog");
    // ...and `drive` seats the player in the camp's car (with --autowalk it drives off)
    if let (true, Some(cars)) = (
        session.near_animals.iter().any(|a| a == "drive"),
        actors.cars.as_mut(),
    ) && let Some(car) = cars.get_mut(game::CAMP_CAR_ID)
    {
        car.set_driven(true);
        cars.driven_car_id = Some(game::CAMP_CAR_ID.to_string());
        actors.riding = game::Riding::Car(game::CAMP_CAR_ID.to_string());
    }
    session.near_animals.retain(|a| a != "drive");
    if let (Some(w), Some(p)) = (actors.wildlife.as_mut(), actors.player_ctrl.as_ref()) {
        let ahead = game::yaw_forward(p.yaw);
        let side = game::yaw_right(p.yaw);
        let n = session.near_animals.len() as f32;
        for (i, species) in session.near_animals.iter().enumerate() {
            let at = actors.player + ahead * 9.0 + side * (i as f32 - (n - 1.0) / 2.0) * 3.0;
            w.sim.spawn_at(
                species,
                Vec3::new(at.x, world_gen.height(at.x, at.z), at.z),
                None,
                None,
            );
        }
    }
    if session.scene == "play" {
        play.rescue = crate::rescue_play::load_state(&world_gen, save_file.as_ref());
    }
    session.loaded_save = save_file;
    let world_gen = Arc::new(world_gen);
    play.metro = crate::metro_play::MetroPlay::start(&world_gen);
    let mut streamer = crate::streaming::Streamer::new(world_gen.clone());
    // Scene runs (--fixed-dt) load chunks in a fixed order, so the picture does not depend on threads (R71)
    streamer.deterministic = session.test_flags.fixed_dt;
    crate::river_view::set_deterministic(session.test_flags.fixed_dt);
    streamer.felled = world
        .trees
        .fallen
        .iter()
        .filter_map(|id| game::parse_tree_id(id))
        .collect();
    // Load the first ring before the first frame (Godot holds the player still until the ground is ready)
    if let Some(pack) = &render.pack {
        while !streamer.is_ready_around(actors.player) {
            streamer.update(
                &gpu.device,
                pack,
                &mut render.library,
                &mut world.physics,
                actors.player,
            );
            std::thread::yield_now();
        }
    }
    // Zombies need the ground's collision, so they spawn after the first ring has loaded. Like the
    // forest25 benchmark: 25 walkers 15-40 m around the player (the real spawner comes in R3-07).
    // In play mode the spawner fills the world over time instead (--zombies=N still forces a ring)
    let forced = session.forced_zombies;
    let ring = if session.scene == "play" {
        forced.unwrap_or(0)
    } else {
        forced.unwrap_or(25)
    };
    if let (Some(z), true) = (actors.zombies.as_mut(), ring > 0) {
        let count = ring;
        z.spawn_ring("walker", actors.player, count, 15.0, 40.0, &world.physics);
    }
    let has_weapon = play.play.as_ref().is_some_and(|p| p.gun.is_some() || p.hotbar.equipped_item_id().is_some())
        || actors.combat.as_ref().is_some_and(|c| c.weapon_id().is_some());
    if !has_weapon
        && let Some(change) = play.play.as_mut().and_then(|p| p.equip_first())
    {
        apply_hand(change, render, play, actors, world);
    }
    log::info!(
        "scene {} at {:?}: {} chunks, {} placed models, {} zombies, ready in {:.0} ms",
        session.scene,
        actors.player,
        streamer.chunks.len(),
        streamer
            .chunks
            .values()
            .map(|c| c.placed.len())
            .sum::<usize>(),
        actors.zombies.as_ref().map_or(0, |z| z.list.len()),
        started.elapsed().as_secs_f64() * 1000.0
    );
    world.streamer = Some(streamer);
    world.world_gen = Some(world_gen);
    // R89: a scene can start a grass fire (or a molotov burst) next to the player
    if let (Some(f), Some(wg)) = (session.test_flags.fire.clone(), world.world_gen.as_deref()) {
        let at = actors.player + glam::Vec3::new(f.offset[0], 0.0, f.offset[1]);
        if f.molotov {
            render.wet.fire.ignite_molotov(at, wg);
        } else {
            render.wet.fire.ignite(at, f.radius_m, 0.0, wg);
        }
    }
    // R32-03: weather (fog, sky tint, particles, zombie senses) and R32-05: body warmth.
    match world::weather::WeatherData::load() {
        Ok(weather_data) => {
            let mut weather = crate::weather_play::WeatherPlay::new(gpu, session.seed, weather_data);
            if let Some(file) = session.loaded_save.as_ref() {
                weather.apply_save(file.systems.world.as_ref().and_then(|w| w.weather.as_ref()));
            }
            // R88: a scene can start the ground wet or dry
            if let Some(wet) = session.test_flags.wetness {
                weather.set_wetness(wet);
            }
            play.weather = Some(weather);
        }
        Err(e) => log::error!("weather data: {e}"),
    }
    match crate::sky_play::SkyData::load() {
        Ok(sky_data) => play.sky = Some(crate::sky_play::SkyPlay::new(gpu, sky_data)),
        Err(e) => log::error!("sky data: {e}"),
    }
    match game::survival::temperature::TemperatureData::load(&paths::repo_path("data/temperature.json")) {
        Ok(temp_data) => {
            match crate::temperature_play::TemperaturePlay::new(temp_data, &paths::repo_path("data/items.json")) {
                Ok(mut temp) => {
                    if let Some(file) = session.loaded_save.as_ref() {
                        temp.apply_save(file.systems.world.as_ref().and_then(|w| w.body_temp));
                    }
                    play.temperature = Some(temp);
                }
                Err(e) => log::error!("warmth: {e}"),
            }
        }
        Err(e) => log::error!("temperature data: {e}"),
    }
    if session.scene == "play" && !session.free_cam {
        if let (Some(rig), Some(p)) = (actors.camera_rig.as_ref(), actors.player_ctrl.as_ref()) {
            render.camera = rig.camera(&p.position, &world.physics);
        }
    } else if session.walk {
        camera_follow(&mut render.camera, actors.player, 0.0);
    } else {
        render.camera.position = actors.player + Vec3::new(0.0, 1.6, 0.0);
        render.camera.look_at(camp.center + Vec3::new(0.0, 1.2, 0.0));
    }
}
