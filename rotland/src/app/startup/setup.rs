//! Startup wiring: renderer, saves, world start and the starting hand.

use engine::render::LitRenderer;

use super::*;
use crate::{menus, play, settings};

pub(super) fn create_renderer(gpu: &Gpu, render: &mut RenderState) {
    render.renderer = Some(LitRenderer::new(gpu));
    render.post = Some(engine::render::post::PostPass::new(&gpu.device));
}

/// Opens the save folder and loads the requested slot, returning the save to start from.
pub(super) fn setup_saves(
    args: &EngineArgs,
    ui: &mut UiState,
    session: &mut SessionState,
) -> Option<save::SaveFile> {
    // Saves: --save-dir keeps tests away from the real folder; --import-godot=N copies a Godot slot
    // (read only) into Rust slot N; --load=N continues slot N; --menu starts on the main menu
    let slots = save::Slots::new(
        args.value("--save-dir")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(save::default_base_dir),
    )
    .with_backups(crate::app::save_load::backup_keep_count());
    let settings_file = match args.value("--save-dir") {
        Some(dir) => std::path::PathBuf::from(dir).join("settings.json"),
        None => settings::settings_path(),
    };
    let mut save_file = None;
    if let Some(n) = args
        .value("--import-godot")
        .and_then(|v| v.parse::<usize>().ok())
    {
        match slots.import_godot(n) {
            Ok(f) => {
                log::info!(
                    "imported Godot slot {n} into {}",
                    slots.path_for(n).map(|p| p.display().to_string()).unwrap_or_default()
                );
                session.active_slot = n as u8;
                save_file = Some(f);
            }
            Err(e) => log::warn!("import of Godot slot {n} failed: {e:?}"),
        }
    }
    if let Some(n) = args.value("--load").and_then(|v| v.parse::<usize>().ok()) {
        match crate::app::save_load::read_slot_logged(&slots, n) {
            Ok(f) => {
                session.active_slot = n as u8;
                save_file = Some(f);
            }
            Err(e) => log::warn!("slot {n} not loaded: {e:?}"),
        }
    }
    if session.active_slot == 0 {
        session.active_slot = 1;
    }
    if let Some(seed) = save_file.as_ref().and_then(crate::session::seed_of) {
        session.seed = seed;
    }
    if session.scene == "play" && !session.free_cam {
        let mut m = if args.flag("--menu") {
            menus::Menus::new(settings::Settings::load(&settings_file))
        } else {
            menus::Menus::in_game(settings::Settings::load(&settings_file))
        };
        m.set_save_path(settings_file);
        ui.menus = Some(m);
    }
    session.slot_cards = crate::session::summaries(&slots);
    session.slots = Some(slots);
    save_file
}

pub(super) fn load_model_pack(render: &mut RenderState) {
    match pack::ModelPack::load(paths::repo_path("assets/models.pack")) {
        Ok(pack) => render.pack = Some(pack),
        Err(e) => log::warn!("no model pack ({e}); run `cargo run --release -p baker`"),
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn start_world_and_bench(
    gpu: &Gpu,
    save_file: Option<save::SaveFile>,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) {
    crate::app::start_world::start_world(
        gpu, save_file, render, world, actors, play, ui, session, audio,
    );

    if session.bench.is_some() {
        if let Some(z) = actors.zombies.as_mut() {
            z.list.clear();
        }
        world.poi_zombies = None;
    }
}

pub(super) fn apply_starting_hand(
    gpu: &Gpu,
    args: &EngineArgs,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
) {
    // Test option: take out hotbar slot N at the start (e.g. --slot=2 for the pistol)
    // Test option --chop: the axe in hand
    if session.test_chop
        && let Some(axe) = play.play.as_ref().and_then(|p| p.weapons.get("axe").cloned())
    {
        let change = play::HandChange::Weapon(Some(axe));
        crate::app::frame_input::apply_hand(change, render, play, actors, world);
    }
    if let Some(n) = args.value("--slot").and_then(|v| v.parse::<usize>().ok())
        && let Some(change) = play.play.as_mut().and_then(|p| p.press(n))
    {
        crate::app::frame_input::apply_hand(change, render, play, actors, world);
    }
    if let Some(weapon_id) = session.anim_shot.weapon.clone()
        && let Some(play_state) = play.play.as_ref()
    {
        match crate::app::anim_shot::weapon_hand_change(play_state, &weapon_id) {
            Some(change) => crate::app::frame_input::apply_hand(change, render, play, actors, world),
            None => log::warn!("--weapon: unknown weapon '{weapon_id}'"),
        }
    }
    if session.anim_shot.cam_yaw_rad.is_some()
        && let Some(rig) = actors.camera_rig.as_mut()
    {
        rig.is_first_person = false;
    }
    crate::app::test_flags::apply_graphics_flag(ui, session.test_flags.graphics);
    crate::app::test_flags::apply_startup(gpu, render, world, actors, play, ui, session);
}
