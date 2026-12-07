//! Application startup, engine argument parsing, and initial state configuration.

use engine::{EngineArgs, Gpu};

use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};

mod args;
mod setup;

/// Initializes engine and CLI arguments, sets up save folders, and starts the world.
pub fn init(
    gpu: &Gpu,
    args: &EngineArgs,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) {
    args::apply_scene_args(args, session, play, render);
    args::apply_session_args(args, session);
    let muted = args::muted(args);
    args::apply_audio(session, audio, muted);
    args::apply_menu_args(args, ui, session);
    setup::create_renderer(gpu, render);
    let save_file = setup::setup_saves(args, ui, session);
    args::apply_dev_test_args(args, ui, session);
    setup::load_model_pack(render);
    setup::start_world_and_bench(gpu, save_file, render, world, actors, play, ui, session, audio);
    setup::apply_starting_hand(gpu, args, render, world, actors, play, ui, session);
}
