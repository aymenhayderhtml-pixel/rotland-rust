//! Engine stats, display requests, and window cursor management.

use engine::GameStats;

use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::display;

/// Render scale and V-Sync from Settings, applied while playing (--scale / --vsync still win).
pub fn display(ui: &UiState) -> Option<engine::DisplayRequest> {
    ui.menus.as_ref().map(|m| display::display_request(&m.settings))
}

/// Returns whether the mouse cursor should be captured by the window.
pub fn cursor_grab(ui: &UiState, session: &SessionState) -> Option<bool> {
    if session.bench.is_some() {
        return Some(false);
    }
    if session.scene == "play" && !session.free_cam {
        Some(
            ui.cursor_captured
                && !ui.screen_open()
                && !ui.menus.as_ref().is_some_and(|m| m.wants_cursor()),
        )
    } else {
        None
    }
}

/// Returns whether the game loop should terminate.
pub fn should_quit(session: &SessionState) -> bool {
    session.quit
}

/// Collects runtime statistics for headless tests, benchmarks, and debug dumps.
pub fn get_stats(
    render: &RenderState,
    world: &WorldState,
    actors: &ActorsState,
    play: &PlaySide,
    _ui: &UiState,
    session: &SessionState,
    audio: &AudioState,
) -> GameStats {
    let mut s = GameStats::new();
    if let Some(r) = &render.renderer {
        s.insert("drawCalls".into(), r.last.draws.into());
        s.insert("triangles".into(), r.last.triangles.into());
        s.insert("shadowDrawCalls".into(), r.last.shadow_draws.into());
        s.insert("shadowTriangles".into(), r.last.shadow_triangles.into());
    }
    s.insert("colliders".into(), world.physics.collider_count().into());
    let (x, z) = (actors.player.x, actors.player.z);
    s.insert(
        "playerPosition".into(),
        format!("{:.2} {:.2} {:.2}", actors.player.x, actors.player.y, actors.player.z).into(),
    );
    if let Some(h) = world.physics.ground_height(x, z) {
        // Must equal the generator's height (same triangles): a quick health check of the collision world
        s.insert(
            "groundCheck".into(),
            format!("physics {h:.3} vs terrain {:.3}", world.height(x, z)).into(),
        );
    }
    s.insert("scene".into(), session.scene.clone().into());
    if let Some(a) = &audio.audio {
        // Counted even when muted, so scripted runs can check sounds without playing them
        s.insert("soundsPlayed".into(), a.played.into());
        s.insert("zombieVoices".into(), play.voices_played.into());
        s.insert("poisCleared".into(), play.pois_cleared.into());
        if let Some(pz) = &world.poi_zombies {
            s.insert("poiZombiesAwake".into(), pz.awake_count().into());
            s.insert("poisVisited".into(), pz.visited_ids().len().into());
        }
        if let Some(z) = &actors.zombies {
            let near = z
                .list
                .iter()
                .filter(|q| !q.health.is_dead())
                .map(|q| q.position.distance(actors.player))
                .fold(f32::MAX, f32::min);
            s.insert("nearestZombie".into(), format!("{near:.1}").into());
        }
        s.insert("lastSound".into(), a.last_played.clone().into());
        s.insert("soundLive".into(), a.is_live().into());
    }
    s.insert("seed".into(), session.seed.into());
    if let Some(st) = &world.streamer {
        s.insert("groundChunks".into(), st.chunks.len().into());
        s.insert(
            "placedModels".into(),
            st.chunks.values().map(|c| c.placed.len()).sum::<usize>().into(),
        );
    }
    if let Some(z) = &actors.zombies {
        s.insert("zombies".into(), z.list.len().into());
        s.insert("zombiesAlive".into(), z.alive().into());
        // R86: live ragdolls (physics bodies) and corpses kept in the world
        s.insert("ragdollsLive".into(), z.ragdolls.live().into());
        s.insert("corpses".into(), z.list.iter().filter(|c| c.health.is_dead()).count().into());
        // R87: wound marks on living and dead zombies, lost limbs, and flying limb pieces
        s.insert("woundMarks".into(), z.gore.per.values().map(|g| g.wounds.len()).sum::<usize>().into());
        s.insert("limbsLost".into(), z.gore.per.values().map(|g| g.limbs.lost.len()).sum::<usize>().into());
        s.insert("looseLimbs".into(), z.gore.loose.len().into());
        s.insert("zombiesFar".into(), z.far_count().into());
    }
    if let Some(st) = &world.streamer {
        s.insert(
            "ladders".into(),
            st.chunks.values().map(|c| c.ladders.len()).sum::<usize>().into(),
        );
    }
    s.insert("climbing".into(), actors.climb.is_active().into());
    if let Some(play_state) = &play.play {
        s.insert(
            "campfires".into(),
            play_state.camp.campfires.campfires().len().into(),
        );
        if let Some(g) = actors.dogs.as_ref().and_then(|d| d.sim.dog()) {
            s.insert(
                "dogPosition".into(),
                format!("{:.2} {:.2} {:.2}", g.position().x, g.position().y, g.position().z).into(),
            );
            s.insert("dogClip".into(), g.current_clip().to_string().into());
        }
        if let Some(car) = actors.cars.as_ref().and_then(|c| c.get(game::CAMP_CAR_ID)) {
            let at = car.body.position;
            s.insert(
                "campCar".into(),
                format!(
                    "{:.2} {:.2} {:.2} {:.0}kmh fuel {:.1}",
                    at.x,
                    at.y,
                    at.z,
                    car.speed_kmh(),
                    car.tank.litres()
                )
                .into(),
            );
        }
        s.insert("mapChunks".into(), play_state.map.explore.chunk_count().into());
        s.insert("hint".into(), play.hint_text.clone().unwrap_or_default().into());
        s.insert("felledTrees".into(), world.trees.fallen.len().into());
        s.insert(
            "guardShots".into(),
            actors.camp_guards.as_ref().map_or(0, |g| g.total_shots_fired()).into(),
        );
        s.insert("parkedSolids".into(), actors.car_solids.count().into());
        s.insert("mapBuildings".into(), play_state.map.found.len().into());
        s.insert(
            "strayDogs".into(),
            actors.dogs.as_ref().map_or(0, |d| d.sim.strays().len()).into(),
        );
        s.insert(
            "profile".into(),
            format!(
                "kills {} headshots {} deaths {} distance {:.0}",
                play_state.stats.kills(),
                play_state.stats.headshots(),
                play_state.stats.deaths(),
                play_state.stats.distance_metres()
            )
            .into(),
        );
        s.insert(
            "bubbles".into(),
            actors.camp_npcs.as_ref().map_or(0, |c| {
                c.director
                    .residents()
                    .iter()
                    .filter(|r| r.visible && r.bubble.is_saying())
                    .count()
            })
            .into(),
        );
        s.insert(
            "campChats".into(),
            actors.camp_npcs.as_ref().map_or(0, |c| c.director.chats().len()).into(),
        );
        s.insert(
            "campfiresLit".into(),
            play_state
                .camp
                .campfires
                .campfires()
                .iter()
                .filter(|f| f.is_lit())
                .count()
                .into(),
        );
    }
    if let Some(h) = &actors.horses {
        s.insert("wildHorses".into(), h.sim.horse_count().into());
        s.insert("horseHerds".into(), h.sim.herd_count().into());
        // R51-07: the tamed horse, for the save/load proof (coat, name, mode, place, feet on the ground)
        s.insert("tamedHorses".into(), usize::from(h.sim.tamed.is_some()).into());
        if let Some(t) = &h.sim.tamed {
            let ground = world.height(t.position.x, t.position.z);
            s.insert(
                "tamedHorse".into(),
                serde_json::json!({
                    "coat": t.coat.model_name(),
                    "name": t.name,
                    "mode": format!("{:?}", t.mode),
                    "x": t.position.x,
                    "y": t.position.y,
                    "z": t.position.z,
                    "feetAboveGround": t.position.y - ground,
                    "wildTwinAlive": t.wild_uid.is_some_and(|u| h.sim.herds.horses().any(|w| w.wild_uid == u)),
                }),
            );
        }
    }
    if let Some(w) = &actors.wildlife {
        s.insert("animals".into(), w.sim.live_count().into());
        let species: Vec<String> = w
            .sim
            .list
            .iter()
            .filter(|a| !a.is_dead())
            .map(|a| a.species_id.clone())
            .collect();
        s.insert("animalSpecies".into(), species.join(",").into());
    }
    if let Some(c) = &actors.combat {
        s.insert("playerHealth".into(), format!("{:.0}", c.health.current()).into());
        s.insert("kills".into(), c.kills.into());
        s.insert("shots".into(), c.shots.into());
        if let Some(play_state) = &play.play {
            s.insert("ammoBag".into(), play_state.inventory.count("pistol_ammo").into());
            s.insert("ammoMag".into(), play_state.last_shot.ammo.0.into());
        }
        s.insert("playerDead".into(), c.is_dead().into());
    }
    if let Some(p) = &actors.player_ctrl {
        s.insert(
            "playerSpeed".into(),
            format!("{:.2}", p.horizontal_speed()).into(),
        );
        s.insert("playerOnFloor".into(), p.on_floor.into());
        s.insert("playerCrouching".into(), p.crouching.into());
        s.insert("playerSprinting".into(), p.is_sprinting.into());
        s.insert(
            "playerStamina".into(),
            format!("{:.1}", p.stamina.current).into(),
        );
    }
    // R44 safe house: game hour, claim and ladder state, rescues, zombies chasing (travel check)
    s.insert("gameHour".into(), play.hour.into());
    // R46a subway: underground (below a station's street) and the station id under the player
    s.insert("underground".into(), play.subway.underground.into());
    s.insert("subwayStation".into(), play.subway.station_id.clone().into());
    s.insert("subwayTunnel".into(), play.subway.tunnel_id.clone().into()); // R46b
    s.insert("safeHouseClaimed".into(), play.safe_house.state.claimed.into());
    s.insert("safeHouseLadderDown".into(), play.safe_house.state.ladder_down.into());
    let rescued = play.rescue.as_ref().map_or(0, |r| r.rescued_ids_sorted().len());
    s.insert("rescuedCount".into(), rescued.into());
    // Rope rail count: 1 with the ladder down, 0 up (the rail the streamer adds around the roof)
    let rails = world.streamer.as_ref().map_or(0, |st| st.extra_ladders.len());
    s.insert("safeHouseRails".into(), rails.into());
    let chasing = actors.zombies.as_ref().map_or(0, |z| {
        game::chasing::count_chasing_near(
            z.active().iter().map(|a| (a.position, a.is_chasing)),
            actors.player,
            play.safe_house.chase_radius_m(),
        )
    });
    s.insert("chasingZombies".into(), chasing.into());
    // R45 park and stadium: the horde's pure counts (inside + outside = total), its real zombies,
    // the spawn density at the player, and whether the player is in the park.
    let split = play.play.as_ref().and_then(|p| p.stadium_horde.split(play.hour));
    s.insert("stadiumHordeInside".into(), split.map_or(0, |v| v.inside).into());
    s.insert("stadiumHordeOutside".into(), split.map_or(0, |v| v.outside).into());
    let real = play.play.as_ref().map_or(0, |p| p.stadium_horde.real_count());
    s.insert("stadiumHordeReal".into(), real.into());
    let (mh_count, mh_total, mh_real, mh_near) = play.play.as_ref().map_or((0, 0, 0, 0), |p| {
        p.mega_herds
            .stats_counts(glam::Vec2::new(actors.player.x, actors.player.z))
    });
    s.insert("megaHerds".into(), mh_count.into());
    s.insert("megaHerdZombiesTotal".into(), mh_total.into());
    s.insert("megaHerdZombiesReal".into(), mh_real.into());
    s.insert("megaHerdsNear".into(), mh_near.into());
    let night = !(6.0..20.0).contains(&play.hour);
    let density = match (world.world_gen.as_ref(), play.play.as_ref().and_then(|p| p.metro_spawn_cfg()), actors.player_ctrl.as_ref()) {
        (Some(w), Some(cfg), Some(_)) => crate::play_metro::metro_profile_at(w, actors.player, night, cfg)
            .map_or(0.0, |p| p.density),
        _ => 0.0,
    };
    s.insert("metroDensity".into(), density.into());
    let in_park = world.world_gen.as_ref().and_then(|w| w.metro_layout()).and_then(world::metro::park::park_site)
        .is_some_and(|site| world::metro::park::park_contains(&site, glam::Vec2::new(actors.player.x, actors.player.z)));
    s.insert("inPark".into(), in_park.into());
    s.insert("bloodMarks".into(), render.blood_pool.marks().len().into());
    // R85: bullet holes on screen and live particles (sparks, smoke, dust, fire)
    s.insert("bulletHoles".into(), render.hole_fx.visible_count().into());
    s.insert("particlesLive".into(), render.particle_fx.live().into());
    // R88: puddle discs and footprints alive, and the ground wetness (0..1)
    s.insert("puddles".into(), render.wet.puddles.count().into());
    s.insert("footprints".into(), render.wet.footprints.count().into());
    // R89: grass fire cells burning now (flames included), char marks, and flame pools
    let fire = render.wet.fire.counts();
    s.insert("burningCells".into(), fire.burning.into());
    s.insert("burntCells".into(), fire.burnt.into());
    s.insert("firePools".into(), fire.pools.into());
    s.insert("wetness".into(), play.weather.as_ref().map_or(0.0, |w| w.wetness()).into());
    s.insert("hitPaused".into(), actors.hit_pause.is_paused().into());
    // R84: doors, windows and barricades that broke this run, with seconds into the run and the scene's crowd size
    let breaks: Vec<serde_json::Value> = play
        .breach
        .broken
        .iter()
        .map(|(part, at)| serde_json::json!({ "part": part, "atSec": at }))
        .collect();
    s.insert("breachBroken".into(), breaks.into());
    s.insert("breachPushers".into(), play.breach.scene_pushers.into());
    if let Some((part, at)) = play.breach.broken.first() {
        println!("BREACH {part} broken at {at:.1} s with {} pushers", play.breach.scene_pushers.unwrap_or(0));
    }
    if let (Some(play_state), Some(z)) = (&play.play, &actors.zombies)
        && (!z.siege_routes.is_empty() || play_state.camp.nights.attack_active())
    {
        let center = z.camp_center.unwrap_or(actors.player);
        let yaw = world
            .world_gen
            .as_ref()
            .and_then(|g| g.settlements().first())
            .map_or(0.0, |st| st.yaw);
        let positions: Vec<glam::Vec3> = z
            .list
            .iter()
            .filter(|q| !q.health.is_dead() && z.siege_routes.contains_key(&q.id))
            .map(|q| q.position)
            .collect();
        let pos_split = game::horde_tactics::count_by_side(&positions, center, yaw);
        let mut target_split = [0usize; 4];
        for r in z.siege_routes.values() {
            target_split[r.target_side.index()] += 1;
        }
        let climbers = z.pile_tracker.active_climber_count();
        let climbed_over = z.pile_tracker.climbed_over_count();
        let focus = play_state
            .camp
            .nights
            .attack_focus_side()
            .map_or("none", |f| f.key());
        s.insert(
            "siegeAttackersBySide".into(),
            serde_json::json!({
                "north": pos_split[0],
                "east": pos_split[1],
                "south": pos_split[2],
                "west": pos_split[3],
            }),
        );
        s.insert(
            "siegeTargetsBySide".into(),
            serde_json::json!({
                "north": target_split[0],
                "east": target_split[1],
                "south": target_split[2],
                "west": target_split[3],
            }),
        );
        s.insert("siegeClimbersActive".into(), climbers.into());
        s.insert("siegeClimbedOver".into(), climbed_over.into());
        s.insert("siegeFocusSide".into(), focus.into());
        if let Some(hint) = play_state.camp.nights.pre_siege_hint() {
            s.insert("siegePreHint".into(), hint.into());
        }
        println!(
            "SIEGE SPLIT focus={} pos=[N:{} E:{} S:{} W:{}] targets=[N:{} E:{} S:{} W:{}] climbers={} climbed_over={}",
            focus,
            pos_split[0], pos_split[1], pos_split[2], pos_split[3],
            target_split[0], target_split[1], target_split[2], target_split[3],
            climbers,
            climbed_over
        );
    }
    s
}
