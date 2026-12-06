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

mod camp_setup;
mod entities;
mod finish;
mod reset;
mod restore;
mod stream_start;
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
    let hf = reset::reset_world(audio, render, world, actors, play, session);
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

    entities::spawn_entities(gpu, hf, render, world, actors, play, session, &world_gen, &camp);
    restore::restore_saved_game(render, world, actors, play, session, &save_file, &world_gen);
    camp_setup::camp_setup(gpu, render, play, actors, session, &world_gen, &save_file);
    session.loaded_save = save_file;
    let world_gen = Arc::new(world_gen);
    stream_start::start_streaming(gpu, render, world, actors, play, session, world_gen, started);
    finish::finish_world(gpu, render, world, actors, play, session, &camp);
}
