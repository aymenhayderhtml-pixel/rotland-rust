//! Simulation updates: zombie AI, camp guards, wildlife, companion dogs, and bite damage.

use glam::Vec3;

use super::frame_boats::step_boats;
use super::frame_sim_actors::{step_camp_guards, step_cars, step_dogs, step_wildlife};
use super::frame_sim_player::{apply_player_bites, step_water};
use super::frame_sim_zombies::{step_poi_zombies, step_zombie_voices, step_zombies_and_events};
use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};

fn update_blood_marks(
    dt: f32,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
) {
    render.blood_pool.update(dt);
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    let cfg = &actors.hit_feel_cfg;
    for (idx, (pos, died_now)) in z.take_blood_events().into_iter().enumerate() {
        let (point, normal) = world
            .physics
            .raycast(pos + Vec3::Y * 0.8, Vec3::NEG_Y, 2.5)
            .map_or((pos, Vec3::Y), |h| (h.point, h.normal));
        let seed = pos.x * 12.9898
            + pos.z * 78.233
            + (idx + render.blood_pool.marks().len()) as f32 * 1.618;
        let yaw = seed.rem_euclid(std::f32::consts::TAU);
        let radius = if died_now {
            cfg.blood_kill_radius_m
        } else {
            cfg.blood_hit_radius_m
        };
        render
            .blood_pool
            .spawn(point, normal, yaw, radius, cfg.blood_lifetime_sec);
    }
}

/// Executes entity AI simulations: zombies, POI spawns, voices, guards, wildlife, cars, and dogs.
pub fn update_sim(
    dt: f32,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut AudioState,
) {
    if session.test_flags.crash_test {
        panic!("--crash-test: forced crash for the R70 checks");
    }
    let _phase = engine::timing::PhaseScope::new("physics");
    update_blood_marks(dt, render, world, actors);
    super::frame_gore::update_gore(render, actors);
    let alive = !actors.combat.as_ref().is_some_and(|c| c.is_dead());
    if !actors.hit_pause.is_paused() {
        let mut noises_scratch = std::mem::take(&mut actors.noises_scratch);
    noises_scratch.clear();
    if let Some(c) = actors.combat.as_mut() {
        noises_scratch.extend(c.noises.iter().map(|n| (n.position, n.radius)));
        // Read once here: the list only waits during a hit pause, so nothing is heard twice (R57-08)
        c.noises.clear();
    }
    // Wild horses hear the combat noises and the zombie-list noises (car and boat engines, screams).
    // Copied here, before the zombies take that list, so each noise reaches them exactly once (R51-06a).
    if let Some(h) = actors.horses.as_mut() {
        h.sim.begin_noises(&noises_scratch, &actors.scream_noises);
    }

    // Zombies can't reach a player on a ladder (they bang instead), and the camp seals the player off
    let player_unreachable = actors.climb.is_active();
    let player_in_safe_zone = world.world_gen.as_ref().is_some_and(|g| {
        g.settlements().iter().any(|s| s.contains(actors.player, 0.0, g.config()))
    }) && play.play.as_ref().is_none_or(|p| p.camp.nights.camp_safe());
    // The last camp entered becomes the respawn camp (SettlementWatcher.cs)
    if let (Some(g), Some(pl)) = (world.world_gen.as_ref(), play.play.as_mut()) {
        pl.camp.settlements.update(actors.player, g.settlements(), g.config());
    }
    if let Some(z) = actors.zombies.as_mut() {
        if let (Some(play_state), Some(w)) = (play.play.as_mut(), world.world_gen.as_ref()) {
            crate::mega_herd_play::step_frame(
                dt,
                play_state,
                z,
                actors.player,
                player_in_safe_zone,
                &noises_scratch,
                &actors.scream_noises,
                &world.physics,
                w,
                session.seed as u64,
                &mut ui.hud,
            );
        }
        let mut bites = std::mem::take(&mut actors.bites_scratch);
        bites.clear();

        let z_out = step_zombies_and_events(
            dt,
            z,
            alive,
            actors.player,
            actors.combat.as_ref(),
            actors.player_ctrl.as_mut(),
            actors.player_visual.as_mut(),
            &mut actors.guard,
            &mut actors.heard_scratch,
            &mut actors.scream_noises,
            player_unreachable,
            player_in_safe_zone,
            world.world_gen.as_deref(),
            &world.physics,
            play,
            &mut ui.hud,
            audio,
            &mut bites,
            &mut actors.noise_rings,
        );
        let (hit_from, big_knock) = (z_out.hit_from, z_out.big_knock);
        // R53-06: zombies go for the owned horse outside camp and hurt it (same camp test as the player)
        if let Some(h) = actors.horses.as_mut() {
            let horse_in_camp = h.sim.tamed.as_ref().is_some_and(|t| {
                world.world_gen.as_ref().is_some_and(|g| {
                    g.settlements().iter().any(|s| s.contains(t.position, 0.0, g.config()))
                })
            });
            let ridden = actors.riding.horse_id().is_some() || h.sim.ride_phase.is_busy();
            crate::horse_danger::zombie_pass::run(
                &mut h.sim,
                z,
                [actors.player.x, actors.player.z],
                horse_in_camp,
                ridden,
                dt,
            );
        }
        // R32-06/07: frozen bites chill the body; bloater bursts make toxic clouds.
        if z_out.chill > 0.0
            && let Some(temp) = play.temperature.as_mut()
        {
            temp.body.chill(z_out.chill);
        }
        for b in z_out.toxic_bursts {
            render.toxic_cloud_view.spawn(b.position, b.radius, b.duration);
            actors.toxic_clouds.spawn(game::zombie::ToxicBurst {
                pos: b.position,
                radius: b.radius,
                seconds: b.duration,
                player_dps: b.player_dps,
                zombie_dps: b.zombie_dps,
            });
        }
        actors.toxic_clouds.update(dt);
        render.toxic_cloud_view.update(dt);
        if alive {
            let (player_dps, _) = actors.toxic_clouds.damage_at(actors.player);
            if player_dps > 0.0
                && let Some(c) = actors.combat.as_mut()
            {
                let now = actors.downed.last_play_time();
                c.take_damage_with_downed(&[player_dps * dt], &mut actors.downed.machine, now, false);
            }
        }
        for zb in &mut z.list {
            let (_, zombie_dps) = actors.toxic_clouds.damage_at(zb.position);
            if zombie_dps > 0.0 && !zb.health.is_dead() {
                let mut info = game::DamageInfo::new(zombie_dps * dt);
                info.damage_type = "toxic".to_string();
                zb.health.take_damage(info);
            }
        }

        step_poi_zombies(
            z,
            world,
            render.pack.as_ref(),
            play,
            actors.player,
            &mut actors.zombie_pos_scratch,
        );

        step_zombie_voices(
            dt,
            z,
            actors.zombie_voices.as_mut(),
            audio,
            actors.player,
            &mut actors.voice_zombies_scratch,
            &mut play.voices_played,
        );

        step_camp_guards(
            dt,
            z,
            actors.camp_guards.as_mut(),
            actors.camp_npcs.as_mut(),
            &mut actors.guard_posts_scratch,
            &mut actors.guard_targets_scratch,
            &world.physics,
            audio,
        );

        let mut zombie_status = std::mem::take(&mut actors.zombie_status_scratch);
        zombie_status.clear();
        zombie_status.extend(z.list.iter().map(|q| (q.id, q.position, q.health.is_dead())));

        step_wildlife(
            dt,
            z,
            actors.wildlife.as_mut(),
            actors.player,
            actors.player_ctrl.as_ref(),
            alive,
            world.world_gen.as_deref(),
            &world.physics,
            play,
            &mut ui.hud,
            audio,
            &noises_scratch,
            &zombie_status,
            &mut bites,
        );

        // Parked cars beside gas stations and houses, once per newly loaded chunk (R56-03)
        if let (Some(cars), Some(st), Some(g)) = (
            actors.cars.as_mut(),
            world.streamer.as_ref(),
            world.world_gen.as_ref(),
        ) {
            super::frame_cars::spawn_poi_cars(cars, st, g);
        }

        step_cars(
            dt,
            z,
            actors.cars.as_mut(),
            actors.open_trunk.as_deref(),
            &actors.car_input,
            &mut world.physics,
            &mut actors.car_solids,
            &mut actors.car_solids_scratch,
            &mut actors.car_targets_scratch,
            &mut actors.car_gone_scratch,
            world.streamer.as_ref(),
            actors.wildlife.as_mut(),
            actors.player,
            play,
            audio,
            &mut actors.car_camera,
            &mut actors.scream_noises,
            &mut actors.noise_rings,
        );

        // Base siege: zombies chasing the player hit the player's walls (R22-N4)
        super::frame_siege::update_siege(
            dt,
            render.pack.as_ref(),
            play,
            &mut world.physics,
            Some(&mut *z),
            actors.player,
            alive,
        );

        // Buildings near the player go on the map (Godot MapBuilding / WorldMap)
        if let (Some(st), Some(play_state), Some(g)) = (
            world.streamer.as_ref(),
            play.play.as_mut(),
            world.world_gen.as_ref(),
        ) {
            play_state.note_buildings(
                actors.player,
                st.chunks
                    .values()
                    .map(|c| (c.pois.as_slice(), c.crates.as_slice())),
                g.poi_config(),
            );
        }

        world.nav.update(
            actors.player,
            world.world_gen.as_deref(),
            world.streamer.as_ref(),
            &world.physics,
            &world.trees,
            &play.build_mode,
            &actors.car_solids,
        );
        step_dogs(
            dt,
            z,
            actors.dogs.as_mut(),
            actors.wildlife.as_mut(),
            actors.player,
            actors.player_ctrl.as_ref(),
            alive,
            &zombie_status,
            &mut actors.animal_status_scratch,
            world,
            play,
            session.seed,
            audio,
        );

        // Hired teammates walk with the player, guard the camp and fight; zombies hit them back (R23-N5)
        play.team.player_health_frac = actors.combat.as_ref().map_or(1.0, |c| {
            (c.health.current() / c.health.max().max(1.0)).clamp(0.0, 1.0)
        });
        play.team.is_night = !(6.0..20.0).contains(&play.hour);
        let wkind = play.weather.as_ref().map(|w| w.state.kind);
        play.team.is_storm = wkind == Some(world::weather::WeatherKind::Storm);
        play.team.is_rain = matches!(
            wkind,
            Some(world::weather::WeatherKind::Rain | world::weather::WeatherKind::Storm)
        );
        super::frame_team::update(
            &super::frame_team::TeamFrame {
                dt,
                player: actors.player,
                player_yaw: actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw),
                camp: super::frame_team::camp_point(world.world_gen.as_deref()),
                player_downed: actors.downed.is_down(),
                teammate_range: actors.downed.teammate_range(),
            },
            z,
            &world.physics,
            &world.nav.system,
            play,
            &mut ui.hud,
            actors.team_models.as_mut(),
        );
        let door_reach = world.nav.system.config().door_open_reach_m;
        crate::nav_play::open_unboarded_doors_for_actors(
            door_reach,
            actors,
            play.companions.as_ref(),
            &mut play.build_mode,
            &mut world.physics,
            render.pack.as_ref(),
        );
        // Guild task hooks: explore places, clear and ready checks, tracker rows (R24-N6)
        super::frame_guild::update(play, world, actors.player, dt, &mut ui.hud);
        let player_running = actors.player_ctrl.as_ref().is_some_and(|p| p.is_sprinting);
        let gunshot_at = noises_scratch
            .iter()
            .filter(|(_, r)| *r >= 20.0) // new: DECISIONS 2026-11-27
            .map(|(p, _)| *p)
            .next();
        // R93: live zombies scare crows too
        let live_zombies: Vec<Vec3> = zombie_status.iter().filter(|z| !z.2).map(|z| z.1).collect();
        render.metro_life.update(
            dt,
            actors.player,
            player_running,
            gunshot_at,
            &live_zombies,
            world.streamer.as_ref(),
            world.world_gen.as_deref(),
        );
        actors.zombie_status_scratch = zombie_status;
        actors.noises_scratch = noises_scratch;

        apply_player_bites(
            actors.combat.as_mut(),
            &mut actors.downed,
            actors.player_visual.as_mut(),
            actors.player_ctrl.as_ref(),
            &mut actors.hit_react,
            actors.player,
            &bites,
            hit_from,
            big_knock,
            render,
            play,
            session,
            audio,
        );
        actors.bites_scratch = bites;
    }
    }
    // Exhaust and damage smoke ticks once per frame whenever cars exist (independent of the zombie sim)
    if let Some(cars) = actors.cars.as_ref() {
        let draw_states = cars.draw_states();
        render.car_smoke.update(dt, &draw_states, &render.car_markers);
    }
    render.explosion_view.update(dt, actors.player);

    // R59-05: camp pens (animals go in on a night attack, heal there, come out after)
    super::frame_pens::update(dt, world, actors, play);
    super::frame_horses::step_horses(dt, render, play, actors, world);
    step_boats(dt, world, actors);
    step_water(dt, alive, world, actors, play, session, audio);
}
