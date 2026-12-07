//! Application startup, engine argument parsing, and initial state configuration.

use engine::render::LitRenderer;
use engine::{EngineArgs, Gpu};

use super::frame_input::apply_hand;
use super::start_world::start_world;
use super::state::{ActorsState, AudioState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::{hub_ui, menus, play, settings};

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
    apply_launch_args(args, session, play, render, audio);
    apply_ui_args(gpu, args, session, render, ui);
    let save_file = load_save_or_menu(args, session, ui);
    apply_test_flags(args, session, ui);

    match pack::ModelPack::load(paths::repo_path("assets/models.pack")) {
        Ok(pack) => render.pack = Some(pack),
        Err(e) => log::warn!("no model pack ({e}); run `cargo run --release -p baker`"),
    }
    start_world(gpu, save_file, render, world, actors, play, ui, session, audio);

    apply_start_adjustments(gpu, args, render, world, actors, play, ui, session);
}

fn apply_launch_args(
    args: &EngineArgs,
    session: &mut SessionState,
    play: &mut PlaySide,
    render: &mut RenderState,
    audio: &mut AudioState,
) {
    session.seed = args
        .value("--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    session.scene = crate::scene::active().game_mode.unwrap_or_else(|| "play".to_string());

    let bench_arg = args.bench.clone().or_else(|| args.value("--bench").map(std::path::PathBuf::from));
    if let Some(path) = bench_arg {
        session.scene = "play".to_string();
        session.seed = 42;
        session.forced_zombies = Some(0);
        session.bench = Some(super::bench::BenchState::new(path));
    }

    // --hour=H fixes the time (screenshots, benchmarks); play mode otherwise starts at 08:00 and runs
    let forced_hour: Option<f32> = args.value("--hour").and_then(|s| s.parse().ok());
    let start = forced_hour.unwrap_or(if session.scene == "play" {
        world::time::Clock::new().hour
    } else {
        12.0
    });
    play.clock = world::time::Clock::new();
    play.clock.set_time(start);
    play.hour = start;
    // R89: a scene with `run_clock` lets time pass from its hour (fire and rain need it)
    let run_clock = args.flag("--run-clock");
    play.clock_frozen = session.scene != "play" || (forced_hour.is_some() && !run_clock);
    render.flashlight_on = crate::scene::active().flashlight;
    session.free_cam = args.flag("--free");
    session.autowalk = crate::scene::active().autowalk;
    session.autoattack = args.flag("--autoattack");
    session.die_at = args.value("--die-at").and_then(|v| v.parse().ok());
    session.save_at = args.value("--save-at").and_then(|v| v.parse().ok());
    // Scripted runs (screenshots, timed runs, stats) are silent, so tests never make noise
    let muted = args.flag("--mute")
        || ["--shot", "--seconds", "--frames", "--stats"]
            .iter()
            .any(|f| args.value(f).is_some())
        || args.bench.is_some()
        || args.value("--bench").is_some();
    if session.scene == "play" {
        audio.audio = Some(audio::Audio::new(muted));
    }
}

fn apply_ui_args(
    gpu: &Gpu,
    args: &EngineArgs,
    session: &mut SessionState,
    render: &mut RenderState,
    ui: &mut UiState,
) {
    // Test option: open a camp screen at the start (shop, bank, crafting, bounties)
    ui.hub = args.value("--hub").and_then(|h| {
        use hub_ui::HubTab as T;
        let tab = match h {
            "bag" => T::Bag,
            "skills" => T::Skills,
            "bounties" => T::Bounties,
            "profile" => T::Profile,
            "map" => T::Map,
            _ => return None,
        };
        Some(hub_ui::HubUiState::new(hub_ui::HubScreen::Tab(tab)))
    });
    ui.camp_ui = match args.value("--camp-screen") {
        Some("shop") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Shop)),
        Some("bank") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Bank)),
        Some("crafting") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Crafting)),
        Some("bounties") | Some("jobs") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Bounties)),
        Some("upgrades") | Some("board") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Upgrades)),
        Some("guild") => Some(crate::camp_ui::CampUiState::new(crate::camp_ui::CampScreen::Guild)),
        _ => None,
    };
    session.walk = session.scene == "forest" && !session.free_cam;
    ui.cursor_captured = session.scene == "play" && !session.free_cam;
    render.renderer = Some(LitRenderer::new(gpu));
    render.post = Some(engine::render::post::PostPass::new(&gpu.device));
}

fn load_save_or_menu(
    args: &EngineArgs,
    session: &mut SessionState,
    ui: &mut UiState,
) -> Option<save::SaveFile> {
    // Saves: --save-dir keeps tests away from the real folder; --import-godot=N copies a Godot slot
    // (read only) into Rust slot N; --load=N continues slot N; --menu starts on the main menu
    let slots = save::Slots::new(
        args.value("--save-dir")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(save::default_base_dir),
    )
    .with_backups(super::save_load::backup_keep_count());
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
        match super::save_load::read_slot_logged(&slots, n) {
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

fn apply_test_flags(args: &EngineArgs, session: &mut SessionState, ui: &mut UiState) {
    ui.dev_panel.open = args.flag("--dev-panel");
    // R79: `--god-mode` keeps the player at full health (benchmark scenes with a standing crowd)
    ui.dev_panel.god_mode = args.flag("--god-mode");
    // R79: `--f1-view=influence` (or flow, colliders, lod) switches a zombie F1 view on, for pictures
    if let Some(view) = args.value("--f1-view") {
        ui.dev_panel.turn_on_zombie_view(view);
    }
    session.start_at = crate::scene::active().start_at.map(|[x, z]| (x, z));
    session.snapshot_after_s = crate::scene::active().bug_snapshot_after_s;
    if session.bench.is_some() {
        session.forced_zombies = Some(0);
    } else {
        session.forced_zombies = args.value("--zombies").and_then(|s| s.parse::<usize>().ok());
    }
    session.test_climb = args.flag("--climb");
    session.test_chop = args.flag("--chop");
    session.test_first_person = args.flag("--first-person");
    session.test_poi = args.flag("--poi");
    session.test_backpack = match args.value("--backpack") {
        Some("small") => Some(crate::backpack_view::BackpackKind::Small),
        Some("large") => Some(crate::backpack_view::BackpackKind::Large),
        _ => None,
    };
    session.test_explosion = args.flag("--test-explosion");
    session.test_car_yaw = args
        .value("--car-yaw")
        .and_then(|s| s.parse::<f32>().ok())
        .map(f32::to_radians);
    session.anim_shot = super::anim_shot::AnimShotState::from_args(args);
    session.test_flags = super::test_flags::TestFlags::from_args(args);
    // --job-tab=quick|field|radio (R60-06): sets the Job Board tab, or opens the board on it
    if let Some(flag) = session.test_flags.job_tab {
        crate::app::frame_ui::job_view::apply_job_tab_flag(flag, ui.hub.as_mut(), &mut ui.camp_ui);
    }
    session.autoattack = session.autoattack || session.test_flags.hit_feel.is_some();
    session.test_campfires = args.value("--campfires").and_then(|s| s.parse::<usize>().ok()).unwrap_or(0).min(64);
    session.near_animals = args
        .value("--animals")
        .map(|s| {
            s.split(',')
                .filter(|e| !e.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    session.start_yaw = args
        .value("--yaw")
        .and_then(|s| s.parse::<f32>().ok())
        .map(f32::to_radians);
    session.give = args
        .value("--give")
        .map(|s| {
            s.split(',')
                .filter(|e| !e.is_empty())
                .map(|e| match e.split_once(':') {
                    Some((id, n)) => (id.to_string(), n.parse().unwrap_or(1)),
                    None => (e.to_string(), 1),
                })
                .collect()
        })
        .unwrap_or_default();
}

fn apply_start_adjustments(
    gpu: &Gpu,
    args: &EngineArgs,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
) {
    if session.bench.is_some() {
        if let Some(z) = actors.zombies.as_mut() {
            z.list.clear();
        }
        world.poi_zombies = None;
    }

    // Test option: take out hotbar slot N at the start (e.g. --slot=2 for the pistol)
    // Test option --chop: the axe in hand
    if session.test_chop
        && let Some(axe) = play.play.as_ref().and_then(|p| p.weapons.get("axe").cloned())
    {
        apply_hand(play::HandChange::Weapon(Some(axe)), render, play, actors, world);
    }
    if let Some(n) = args.value("--slot").and_then(|v| v.parse::<usize>().ok())
        && let Some(change) = play.play.as_mut().and_then(|p| p.press(n))
    {
        apply_hand(change, render, play, actors, world);
    }
    if let Some(weapon_id) = session.anim_shot.weapon.clone()
        && let Some(play_state) = play.play.as_ref()
    {
        match super::anim_shot::weapon_hand_change(play_state, &weapon_id) {
            Some(change) => apply_hand(change, render, play, actors, world),
            None => log::warn!("--weapon: unknown weapon '{weapon_id}'"),
        }
    }
    if session.anim_shot.cam_yaw_rad.is_some()
        && let Some(rig) = actors.camera_rig.as_mut()
    {
        rig.is_first_person = false;
    }
    super::test_flags::apply_graphics_flag(ui, session.test_flags.graphics);
    super::test_flags::apply_startup(gpu, render, world, actors, play, ui, session);
}
