//! World-actor phases of the simulation update: POI zombies, voices, guards, wildlife, cars,
//! siege, buildings, navigation, dogs, teammates, doors, guild and metro life.

use glam::Vec3;

use super::super::frame_sim_actors::{step_camp_guards, step_cars as step_cars_system, step_dogs as step_dogs_system, step_wildlife};
use super::super::frame_sim_zombies::{step_poi_zombies, step_zombie_voices};
use super::super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};
use super::super::{frame_cars, frame_guild, frame_siege, frame_team};

/// POI zombie sites, zombie voices and camp guards; returns the zombie status rows.
pub(super) fn step_poi_voices_guards(
    dt: f32,
    actors: &mut ActorsState,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
    audio: &mut AudioState,
) -> Vec<(u64, Vec3, bool)> {
    let Some(z) = actors.zombies.as_mut() else {
        return Vec::new();
    };

    step_poi_zombies(
        z,
        world,
        render.pack.as_ref(),
        play,
        actors.player,
        &mut actors.zombie_pos_scratch,
    );

    // MINE-7: mine zombies wake/despawn with inside mode, via the normal zombie system.
    crate::mine::zombies::step(z, world, render, play, actors.player);

    // V10 W4B: bunker zombies wake/despawn with inside mode, the same way.
    crate::bunker::zombies::step(z, world, play, actors.player);
    // V10 W5 W4C: sewer zombies use the same wake/despawn rule.
    crate::sewers::zombies::step(z, world, play, actors.player);
    // V10 W4A: the hospital's zombies use the same wake/despawn rule.
    crate::hospital::zombies::step(z, world, play, actors.player);
    // V10 W6 W4D: the mall's zombies use the same wake/despawn rule.
    crate::mall::zombies::step(z, world, play, actors.player);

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
        game::camp_nights::is_night_hour(play.hour),
    );

    let mut zombie_status = std::mem::take(&mut actors.zombie_status_scratch);
    zombie_status.clear();
    zombie_status.extend(z.list.iter().map(|q| (q.id, q.position, q.health.is_dead())));
    zombie_status
}

/// Wildlife step and parked-car spawning for newly loaded chunks.
#[allow(clippy::too_many_arguments)]
pub(super) fn step_wildlife_and_spawn(
    dt: f32,
    alive: bool,
    actors: &mut ActorsState,
    world: &WorldState,
    play: &mut PlaySide,
    ui: &mut UiState,
    audio: &mut AudioState,
    noises_scratch: &[(Vec3, f32)],
    zombie_status: &[(u64, Vec3, bool)],
    bites: &mut Vec<f32>,
) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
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
        noises_scratch,
        zombie_status,
        bites,
    );

    // Parked cars beside gas stations and houses, once per newly loaded chunk (R56-03)
    if let (Some(cars), Some(st), Some(g)) = (
        actors.cars.as_mut(),
        world.streamer.as_ref(),
        world.world_gen.as_ref(),
    ) {
        frame_cars::spawn_poi_cars(cars, st, g);
    }

    // V10 N2: armed Scrap Raiders at road checkpoints, roaming and fighting.
    // V10 P3 RG: the raised shield and the player's facing go with it (bullets from the front).
    let forward = actors
        .player_ctrl
        .as_ref()
        .map_or([0.0, -1.0], |p| [-p.yaw.sin(), -p.yaw.cos()]);
    crate::raiders::step_raiders(
        dt,
        z,
        actors.player,
        alive,
        world,
        &mut play.raiders,
        actors.raider_models.as_mut(),
        play.play.as_mut(),
        &mut ui.hud,
        audio,
        bites,
        zombie_status,
        &mut actors.shield,
        forward,
    );
}

/// Cars, ramming and trunk state.
pub(super) fn step_cars(
    dt: f32,
    actors: &mut ActorsState,
    world: &mut WorldState,
    play: &mut PlaySide,
    audio: &mut AudioState,
) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    step_cars_system(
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
    // Motorbikes (V1): the same frame slot as the cars
    crate::bike_play::step_bikes(dt, actors, world, play, audio);
}

/// Base siege, map buildings and the navigation update.
pub(super) fn step_siege_buildings_nav(
    dt: f32,
    alive: bool,
    actors: &mut ActorsState,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };

    // Base siege: zombies chasing the player hit the player's walls (R22-N4)
    {
        let _phase = engine::timing::PhaseScope::new("siege");
        frame_siege::update_siege(
            dt,
            render.pack.as_ref(),
            play,
            &mut world.physics,
            Some(&mut *z),
            actors.player,
            alive,
        );
    }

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

    {
        let _phase = engine::timing::PhaseScope::new("nav");
        world.nav.update(
            actors.player,
            world.world_gen.as_deref(),
            world.streamer.as_ref(),
            &world.physics,
            &world.trees,
            &play.build_mode,
            &actors.car_solids,
        );
    }
}

/// Stray dogs and their fights.
pub(super) fn step_dogs(
    dt: f32,
    alive: bool,
    actors: &mut ActorsState,
    world: &WorldState,
    play: &mut PlaySide,
    session: &SessionState,
    audio: &mut AudioState,
    zombie_status: &[(u64, Vec3, bool)],
) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };
    step_dogs_system(
        dt,
        z,
        actors.dogs.as_mut(),
        actors.wildlife.as_mut(),
        actors.player,
        actors.player_ctrl.as_ref(),
        alive,
        zombie_status,
        &mut actors.animal_status_scratch,
        world,
        play,
        session.seed,
        audio,
    );
}

/// Teammates walk/fight, then door opening for everyone nearby.
pub(super) fn step_team_and_doors(
    dt: f32,
    actors: &mut ActorsState,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    let Some(z) = actors.zombies.as_mut() else {
        return;
    };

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
    frame_team::update(
        &frame_team::TeamFrame {
            dt,
            player: actors.player,
            player_yaw: actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw),
            camp: frame_team::camp_point(world.world_gen.as_deref()),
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
}

/// Guild task hooks and metro life.
pub(super) fn step_guild_and_metro(
    dt: f32,
    actors: &mut ActorsState,
    world: &mut WorldState,
    render: &mut RenderState,
    play: &mut PlaySide,
    ui: &mut UiState,
    noises_scratch: &[(Vec3, f32)],
    zombie_status: &[(u64, Vec3, bool)],
) {
    // Guild task hooks: explore places, clear and ready checks, tracker rows (R24-N6)
    frame_guild::update(play, world, actors.player, dt, &mut ui.hud);
    let player_running = actors.player_ctrl.as_ref().is_some_and(|p| p.is_sprinting);
    let gunshot_at = noises_scratch
        .iter()
        .filter(|(_, r)| *r >= 20.0) // new: DECISIONS 2026-11-27
        .map(|(p, _)| *p)
        .next();
    // R93: live zombies scare crows too
    let live_zombies: Vec<Vec3> = zombie_status.iter().filter(|z| !z.2).map(|z| z.1).collect();
    // V10 W5 Z5: crows circle the corpses of dead animals
    let corpse_spots: Vec<Vec3> = actors
        .wildlife
        .as_ref()
        .map(|w| {
            w.sim
                .list
                .iter()
                .filter(|a| a.is_dead() && !a.retired)
                .map(|a| a.position)
                .collect()
        })
        .unwrap_or_default();
    render.metro_life.update(
        dt,
        actors.player,
        player_running,
        gunshot_at,
        &live_zombies,
        &corpse_spots,
        world.streamer.as_ref(),
        world.world_gen.as_deref(),
    );
}
