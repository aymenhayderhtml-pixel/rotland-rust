//! Rotland (Rust). R0: the real world with real trees and 25 zombies, for the go/no-go speed test.
//! Options: --scene=forest|camp (forest = Godot's forest25 benchmark walk), --seed=N (42), --hour=H (12),
//! --free (fly with mouse + WASD instead of the scripted walk), plus the engine's --shot / --stats / --seconds.

#[cfg(test)]
mod shader_check_tests;
#[cfg(test)]
mod r70_checks_tests;
mod bug_snapshot;
mod main_quest; // new: V10 N5 the main story
mod mystery_play; // new: V3 W6 the mystery fragments
mod endgame; // new: V10 P3 ending tracker
mod character_lod;
mod bullet_holes;
mod footprints; // new: R88 footprints in snow and mud
mod shields; // new: V10 C7 held shields (raise, block, break)
mod world_aging_view; // new: V10 W6 world aging (daily tick, lamps, vines, loot)
mod fire_play; // new: R89 grass fire
mod ground_discs; // new: R88 flat discs for puddles and prints
mod puddles; // new: R88 puddles on wet ground
mod gore_view;
mod particle_fx;
mod breach_play;
mod breach_view;
mod free_fly;
mod hot_reload;
mod scene;
mod app;
mod attachment_view;
mod backpack_view;
mod floodlight_glow;
mod bench;
mod bench_v10;
mod blood_marks;
mod bubbles;
mod camp;
mod camp_jobs_play;
mod camp_morale_play; // new: V10 N3 camp morale
mod camp_npcs;
mod campfire_mesh;
mod bike_play;
mod bike_save;
mod bike_visuals;
mod car_lights;
mod car_solid;
mod car_visuals;
mod combat;
mod crash_hook;
mod crash_log;
mod combat_bash;
mod combat_damage;
mod companion_model;
mod companion_view;
mod companion_orders;
mod crates;
mod dev_panel;
mod dog_view;
mod nav_gather;
mod nav_play;
mod horse_care_play;
mod horse_danger;
mod horse_ride;
mod horse_save;
mod horse_tame_play;
mod horse_view;
mod hospital;
mod mall;
mod downed_play;
mod explosion_view;
mod fishing_view;
mod fp_weapon;
mod gadgets;
mod grenade_play;
mod ground_detail;
mod gun_feel_view;
mod gunsmith_play;
mod light;
mod lamp_view;
mod light_underground;
mod heavy_carry_play;
mod profession_play; // new: V10 P2 profession, traits and sandbox
#[cfg(test)]
mod heavy_carry_play_tests;
mod metro_subway;
mod inside_world;
mod bunker;
mod sewers;
mod sweep; // new: V3.1 T2 self-test walk (--sweep)
mod ctl; // new: V3.1 C1 rotctl (text control port, --ctl)
mod mine;
mod hollow; // new: v3 W6-HOLLOW-LITE the Hollow (deepest mine hall: door + heart)
mod bosses; // new: V10 Z4 boss zombies
mod mine_shop;
mod nests;
mod night_chase_play;
mod towers;
mod reclaim; // new: V10 N6 town reclaim
mod livestock; // V10 Z7
mod traps;
mod carts;
#[cfg(test)]
mod metro_subway_tests;
#[cfg(test)]
mod light_underground_tests;
mod boat_lid;
mod boat_river;
mod boat_river_ride;
#[cfg(test)]
mod boat_river_tests;
mod boat_lid_pass;
mod boat_ride;
mod rafts;
mod boat_save;
mod boat_trip;
mod boat_world;
#[cfg(test)]
mod noise_wiring_tests;
mod map_reveal;
mod metro_haze;
mod metro_life;
mod metro_play;
mod metro_radio;
mod metro_render;
mod comfort_play;
mod vehicle_bay; // new: V10 W6 V2 vehicle bay (fit car armor)
mod claims; // new: V10 W4 B4 claim flags and safehouses
mod death_bag; // new: v3.1 K1 the bag of items lost on death
mod fatigue_play; // new: V10 W8 S7 fatigue bar
mod journal_play; // new: V10 P6 the auto journal
mod play;
mod play_metro;
mod player_visual;
mod poi_links;
mod power_play;
mod props;
mod raiders;
mod region_banner;
mod region_play; // new: V3 W1 living region wiring
mod war_hordes; // new: V3 W5 distant marching horde columns
mod war_smoke; // new: V3 W5 distant war smoke columns
mod rot_adapt_play; // new: V3 W4 the Rot adapts (live wiring)
mod rescue_play;
mod distress_play;
#[cfg(test)]
mod distress_play_tests;
#[cfg(test)]
mod job_save_tests;
mod rescue_view;
mod rooftop_npcs;
mod safe_house_play;
mod safe_house_travel;
mod mega_herd_play;
mod world_events;
mod road_events;
mod stadium_horde_play;
mod river_view;
mod session;
mod siege_view;
mod stealth_play;
mod camp_night_view;
mod guild_task_view;
mod swim_view;
mod temperature_play;
mod toxic_cloud_view;
mod weather_play;
mod blizzard; // new: V3 W5 winter blizzards
mod weight_play;
mod shooting;
mod sky_play;
mod streaming;
mod terrain;
mod train_play;
mod handcar;
mod train_save;
mod trunk_play;
#[cfg(test)]
mod r61_checks_tests;
mod storage_hold;
mod storage_play;
mod wildlife;
mod water_view;
mod view_cull;
mod zombies;

pub use rotland_ui::{camp_ui, display, gunsmith_ui, hub_ui, hud, keys_ui, map_ui, menus, settings};

use engine::{EngineArgs, FrameTarget, Game, GameStats, Gpu, Input};

pub use app::{PlayerPose, R0};

impl Game for R0 {
    /// Upscale sharpness (R75) from `data/upscale.json`.
    fn upscale_stops(&self) -> f32 {
        rotland_ui::upscale_look::sharpness_stops()
    }

    fn init(&mut self, gpu: &Gpu, args: &EngineArgs) {
        crate::water_view::init(args);
        app::startup::init(
            gpu,
            args,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &mut self.session,
            &mut self.audio,
        );
    }

    fn script_input(&mut self, input: &mut Input, dt: f32) {
        crate::ctl::script_input(input);
        crate::horse_tame_play::run::script_input(input, dt, &self.ui, &mut self.actors, &self.play);
        crate::scene::bot::script_input(input);
    }

    fn update(&mut self, input: &Input, dt: f32) {
        self.session.last_dt = dt;
        self.session.time += dt;
        crate::ctl::step(&mut self.session, &mut self.render, &mut self.world, &mut self.actors, &mut self.play, &mut self.ui);
        app::bug_snapshot_glue::step(&mut self.session, input, &self.play, &self.actors);
        sweep::step(&mut self.actors, &self.world, &self.play, &self.render.library);
        crate::scene::bot::run(&mut self.session, &self.world, &mut self.actors, &mut self.play, &mut self.ui);
        let save_dir = app::bug_snapshot_glue::save_dir(&self.session);
        let fly_cfg = self.ui.dev_panel.fly_cfg;
        app::free_fly_glue::step(&mut self.ui.dev_panel, &self.render.camera, input, dt, &fly_cfg, &save_dir);
        if input.pressed(winit::keyboard::KeyCode::F6) {
            self.ui.dev_panel.reload_wanted = true;
        }

        if self.session.scene == "play" && !self.session.free_cam {
            let outcome = app::frame_input::process_input(
                input,
                dt,
                &mut self.render,
                &self.world,
                &mut self.actors,
                &mut self.play,
                &mut self.ui,
                &mut self.session,
            );
            let (actions, attack, dead) = match outcome {
                app::frame_input::InputOutcome::MenuOpen => return,
                app::frame_input::InputOutcome::Active {
                    actions,
                    attack,
                    dead,
                } => (actions, attack, dead),
            };

            app::frame_actors::update_actors(
                input,
                dt,
                &actions,
                attack,
                dead,
                &mut self.render,
                &mut self.world,
                &mut self.actors,
                &mut self.play,
                &mut self.ui,
                &mut self.session,
                &mut self.audio.audio,
            );
            app::frame_water::update_water_play(
                dt,
                attack,
                f64::from(self.session.time),
                &mut self.render,
                &mut self.play,
                &mut self.actors,
                &self.world,
            );
        } else {
            app::frame_actors::update_walk_or_free(
                input,
                dt,
                &mut self.render,
                &self.world,
                &mut self.actors,
                &mut self.session,
            );
        }

        app::frame_actors::check_scripted_timers(
            &mut self.session,
            &mut self.render,
            &self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.audio,
        );

        app::frame_world::update_needs(
            dt,
            &mut self.play,
            &mut self.actors,
            &mut self.audio.audio,
        );

        app::frame_warmth::update_weather_and_warmth(dt, &mut self.play, &self.world, &mut self.actors);
        if self.play.blizzard.take_started_notice() {
            self.ui.hud.notify("Blizzard", hud::NotificationKind::Warning);
        }
        app::frame_wet::update_wet_world(dt, &self.play, &mut self.render.wet, &self.world, &self.actors);
        app::frame_fire::update_fire(dt, &self.play, &mut self.render, &self.world, &mut self.actors);

        app::frame_gore::sync_limb_flag(&mut self.actors, &self.ui, &self.session);
        app::frame_world::update_world_interactions(
            input,
            dt,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &self.session,
            &mut self.audio.audio,
        );

        app::frame_audio::update_audio(
            dt,
            &self.render,
            &self.actors,
            &self.play,
            &self.ui,
            &mut self.audio,
        );

        app::frame_camp::update_camp_and_stats(
            dt,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &self.session,
            &mut self.audio,
        );

        app::frame_sim::update_sim(
            dt,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &self.session,
            &mut self.audio,
        );
        // V10 P7: the 60 s flythrough benchmark (scene flag `--bench-v10`)
        app::bench_v10_run::step(dt, &mut self.session, &mut self.actors, &self.world);
        crate::downed_play::tick(
            dt,
            &mut self.actors,
            &mut self.play,
            &self.session,
            &mut self.audio.audio,
        );
    }

    fn render(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder) {
        // V10 P7: a place switch the bench run asked for (needs the GPU, so it runs here)
        if let Some(t) = app::bench_v10_run::take_travel(&mut self.session) {
            app::test_flags::bench_travel(
                gpu,
                &mut self.render,
                &mut self.world,
                &mut self.actors,
                &mut self.play,
                &self.session,
                t.metro,
                t.mine,
            );
        }
        app::render_frame::render_frame(
            gpu,
            target,
            encoder,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &mut self.session,
            &mut self.audio,
        );
    }

    fn ui(&mut self, ctx: &engine::egui::Context) {
        app::frame_ui::draw_ui(
            ctx,
            &mut self.render,
            &mut self.world,
            &mut self.actors,
            &mut self.play,
            &mut self.ui,
            &mut self.session,
        );
    }

    fn display(&self) -> Option<engine::DisplayRequest> {
        app::stats::display(&self.ui)
    }

    fn cursor_grab(&self) -> Option<bool> {
        app::stats::cursor_grab(&self.ui, &self.session)
    }

    fn screenshot_request(&mut self) -> Option<std::path::PathBuf> {
        self.session.snapshot_picture.take()
    }

    fn should_quit(&self) -> bool {
        sweep::finished() || app::stats::should_quit(&self.session)
    }

    fn stats(&self) -> GameStats {
        app::stats::get_stats(
            &self.render,
            &self.world,
            &self.actors,
            &self.play,
            &self.ui,
            &self.session,
            &self.audio,
        )
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    // Checking modes (--golden-check, --bench-summary) exit without a window (R71)
    if let Some(code) = scene::cli_mode(&raw) {
        std::process::exit(code);
    }
    // --scene=<file>.json (R71): the scene file becomes ordinary engine and game options
    let all = match scene::prepare(&raw) {
        Ok((all, setup)) => {
            scene::set_active(setup);
            all
        }
        Err(e) => {
            eprintln!("ROTLAND SCENE FAILED: {e}");
            std::process::exit(2);
        }
    };
    let args = engine::EngineArgs::parse(all);
    bug_snapshot::events::init(bug_snapshot::SnapshotConfig::load().max_event_lines);
    let ring = std::sync::Arc::new(crash_report::SharedLogRing::new(crash_log::log_lines_from_data()));
    crash_log::install(ring.clone()).ok();
    crate::ctl::set_log_ring(ring.clone());
    let save_dir = args
        .value("--save-dir")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(save::default_base_dir);
    crash_hook::install(save_dir, ring.clone());
    engine::run(R0::default(), "Rotland (Rust)", args);
}
