rotland/build.rs

rotland/examples/hud_view.rs

rotland/examples/humanoid_view.rs

rotland/examples/pose_check.rs

rotland/src/app/anim_shot.rs

rotland/src/app/anim_shot/apply.rs
pub fn weapon_hand_change(play: &PlayState, weapon_id: &str) -> Option<HandChange> // Looks up the `HandChange` to equip `--weapon=<id>` (`none`/`unarmed` clears the hand).
pub fn apply_pose(animator: &mut HumanoidAnimator, clip: &Clip, skeleton: Option<&Skeleton>, spec: &PoseSpec,) -> Option<(PoseLayer, f32)> // Applies `spec` to `animator` on the upper-body or full-body layer and advances to the frozen timestamp.
pub fn apply_pending_pose(shot: &mut AnimShotState, pv: &mut PlayerVisual, pack: &ModelPack) // Applies `--pose` once after the player visual and weapon model have been set up.

rotland/src/app/anim_shot/pose.rs
pub struct PoseSpec { clip: String, time: Option<f32> } // Parsed `--pose=<clip>[@<seconds>]` request.
pub enum PoseLayer { UpperAction, FullBody } // Which mask/layer strategy a `--pose` clip uses.

rotland/src/app/anim_shot/state.rs
pub struct AnimShotState { pose: Option<PoseSpec>, pose_applied: bool, pose_frozen: bool, weapon: Option<String>, cam_yaw_rad: Option<f32>, cam_dist: Option<f32>, block: bool, sprint: bool } // Runtime state for animation screenshot dev flags.
AnimShotState::from_args(args: &EngineArgs) -> Self // Parses `--pose`, `--weapon`, `--cam-yaw`, `--block`, and `--sprint` from CLI args.
AnimShotState::is_pose_frozen(&self) -> bool // True once `--pose` has been applied and the animator should stay frozen.
AnimShotState::apply_actions(&self, actions: &mut game::Actions, autowalk: bool) // Applies `--block` (right-mouse aim) and `--sprint` (with `--autowalk`) to player actions.
AnimShotState::orbit_camera_yaw(&self, player_yaw: f32) -> Option<f32> // Returns the orbited camera yaw when `--cam-yaw=<deg>` is set (`0` = behind, `90` = right, `180` = front).

rotland/src/app/bench.rs

rotland/src/app/bench/state.rs
pub struct BenchState { output_path: PathBuf, step: usize, step_time: f32, copies: usize, step_samples: Vec<f64>, step_triangles: Vec<u64>, step_shadow_triangles: Vec<u64>, step_draw_calls: Vec<u64>, results: Vec<BenchStepResult>, fixed_camera: Option<engine::render::Camera>, fixed_player_pos: Option<Vec3>, placed_instances: Vec<props::Placed> }
BenchState::new(output_path: PathBuf) -> Self
BenchState::init_fixed(&mut self, camera: engine::render::Camera, player_pos: Vec3)
BenchState::update_instances(&mut self, gpu: &engine::Gpu, library: &mut props::PropLibrary, pack: Option<&pack::ModelPack>, world: &WorldState,)
BenchState::step_frame(&mut self, dt: f32, counts: &engine::render::FrameCounts, quit: &mut bool)

rotland/src/app/bench/stats.rs
pub fn bench_step_summary(step: usize, copies: usize, mut samples: Vec<f64>, triangles: u64, shadow_triangles: u64, draw_calls: u64,) -> BenchStepResult
pub fn bench_should_stop(steps: &[BenchStepResult], max_steps: usize, threshold_ms: f64) -> bool
pub fn bench_interpolate_or_extrapolate(steps: &[BenchStepResult], target_ms: f64) -> (u64, bool)
pub fn bench_compute_output(steps: Vec<BenchStepResult>) -> BenchOutput

rotland/src/app/bench/types.rs
pub struct BenchStepResult { step: usize, copies: usize, triangles: u64, shadow_triangles: u64, draw_calls: u64, median_frame_ms: f64, p95_frame_ms: f64 }
pub struct BenchOutput { steps: Vec<BenchStepResult>, triangles_at_60: u64, triangles_at_30: u64, extrapolated: bool }

rotland/src/app/bench_v10_run.rs
pub const FPS_FLOOR: f64 // The FPS floor the run is judged against (AGENTS.md: 20 FPS average).
pub struct Travel { metro: Option<&'static str>, mine: Option<&'static str> } // A place switch the render pass applies (it needs the GPU, the update pass does not have it).
pub struct V10Run { out_dir: PathBuf, t: f32, rec: Recorder, last: Option<Section>, pending: Option<Travel>, done: bool } // State of one bench run, kept on the session.
V10Run::new(out_dir: PathBuf) -> Self // A new run that writes its stats into `out_dir`.
pub fn out_dir_from_stats(stats_arg: Option<&str>) -> PathBuf // The folder for the stats: the folder of the engine's `--stats` path, or the current folder.
pub fn take_travel(session: &mut SessionState) -> Option<Travel> // Takes the place switch waiting for the render pass, if any.
pub fn step(dt: f32, session: &mut SessionState, actors: &mut ActorsState, world: &WorldState) // Once per frame (update pass): records the frame, starts each section, ends the run at 60 s.

rotland/src/app/bug_snapshot_glue.rs
pub fn save_dir(session: &SessionState) -> std::path::PathBuf // The save folder the game writes into (the slots' base folder, or the default).
pub fn step(session: &mut SessionState, input: &Input, play: &PlaySide, actors: &ActorsState) // Runs once per frame: writes a snapshot folder when F10 was pressed or the scene's time has come.

rotland/src/app/frame_actors.rs
pub fn camera_follow(camera: &mut engine::render::Camera, player: Vec3, yaw: f32) // Third-person camera like Godot's CameraRig: 4 m spring arm, 0.55 m right shoulder, looking slightly down.
pub fn strike_trees(swung: Option<(game::WeaponDef, Vec3)>, player_pos: Vec3, world: &mut WorldState, play: &mut PlaySide, audio: &mut Option<audio::Audio>,)
pub fn update_actors(input: &Input, dt: f32, actions: &Actions, attack: bool, dead: bool, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState, audio: &mut Option<audio::Audio>,) // Updates player locomotion, camera rigs, ladders, vehicle ride positions, and combat swings.
pub fn update_walk_or_free(input: &Input, dt: f32, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, session: &mut SessionState,) // Fallback update for the scripted benchmark walk or free camera mode.
pub fn check_scripted_timers(session: &mut SessionState, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, audio: &mut super::state::AudioState,) // Checks scripted test timers (`die_at`, `save_at`, and `test_flags`).

rotland/src/app/frame_actors/update.rs

rotland/src/app/frame_actors/update/combat.rs

rotland/src/app/frame_actors/update/rides.rs

rotland/src/app/frame_actors_combat.rs

rotland/src/app/frame_actors_combat/guard.rs

rotland/src/app/frame_actors_combat/melee.rs

rotland/src/app/frame_actors_combat/ranged.rs

rotland/src/app/frame_actors_combat/ranged/phases.rs

rotland/src/app/frame_actors_combat/ranged/projectiles.rs

rotland/src/app/frame_actors_move.rs

rotland/src/app/frame_audio.rs
pub fn footsteps_tick(dt: f32, audio: &mut audio::Audio, step_timer: &mut f32, player_ctrl: &game::Player, alive: bool,)
pub fn update_audio(dt: f32, render: &RenderState, actors: &ActorsState, play: &PlaySide, ui: &UiState, audio: &mut AudioState,) // Updates 3D audio listener, volume levels from settings, day/night sound loops, and footstep audio.

rotland/src/app/frame_boats.rs

rotland/src/app/frame_camp.rs
pub fn update_camp_and_stats(dt: f32, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState, audio: &mut AudioState,) // Updates player hints, profile stats, camp progression, overlays, map reveals, and farm growth.

rotland/src/app/frame_camp/hints.rs

rotland/src/app/frame_camp/progress.rs

rotland/src/app/frame_camp/screens.rs

rotland/src/app/frame_camp/trees.rs

rotland/src/app/frame_camp_guards.rs

rotland/src/app/frame_camp_nights.rs

rotland/src/app/frame_camp_nights/assault.rs

rotland/src/app/frame_camp_nights/phases.rs

rotland/src/app/frame_cars.rs
pub fn car_ramming(dt: f32, cars: &mut game::Cars, open_trunk: Option<&str>, car_input: &game::CarInput, physics: &mut physics::PhysicsWorld, car_solids: &mut crate::car_solid::ParkedCarSolids, solids_scratch: &mut Vec<(String, Mat4, bool)>, targets_scratch: &mut Vec<(u64, Vec3)>, gone_scratch: &mut Vec<glam::IVec2>, streamer: Option<&crate::streaming::Streamer>, zombies: &mut crate::zombies::Zombies, mut wildlife: Option<&mut crate::wildlife::Wildlife>, player_pos: Vec3, hour: f32, audio: &mut Option<audio::Audio>, mut play: Option<&mut crate::play::PlayState>, car_horn_cooldown: &mut f32, car_camera: &mut game::CarCamera, trunk_was_open: &mut bool, noise_out: &mut Vec<game::zombie::Noise>, noise_rings: &mut crate::app::minimap_noise::MinimapRings,)

rotland/src/app/frame_cars/ramming.rs

rotland/src/app/frame_fire.rs
pub fn update_fire(dt: f32, play: &PlaySide, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState,) // Flame particles and damage use the burning cells nearest the player.

rotland/src/app/frame_gore.rs
pub fn sync_limb_flag(actors: &mut ActorsState, ui: &UiState, session: &SessionState) // Copies the Gore setting (and the scene's `setup.gore = low`) to the zombies.

rotland/src/app/frame_guild.rs
pub const ASHFORD_CORE: &str // Explore place names, as written in data/guild.json `place_name`.
pub const THE_LAKE: &str
pub const WATCHTOWER: &str
pub struct GuildTaskPanel { rows: Vec<JobRow>, max_rows: usize, age: f32, refresh: bool, places: Vec<NamedPlace<'static>>, places_built: bool, places_generation: Option<u64> } // Tracker rows and named places, kept between frames so nothing is rebuilt every frame.
GuildTaskPanel::reset(&mut self) // Forgets the rows and the places, so the next frame rebuilds them.
GuildTaskPanel::request_refresh(&mut self) // Forces a row rebuild on the next frame (after a hand-in or other guild change).
pub fn build_places(world: &WorldState) -> Vec<NamedPlace<'static>> // Named places for the explore objectives, built from the real world: the city core, the lake shore
pub fn load_hooks() -> Option<GuildTaskHooks> // Loads the guild task tuning. A failure logs a warning and turns the hooks off (never a crash).
pub fn reset(side: &mut PlaySide) // A new game or a loaded save: the hooks forget their timer and announced tasks, the tracker starts empty.
pub fn clear_hooks(hooks: &mut Option<GuildTaskHooks>) // Death: the hooks forget their timer and announced tasks.
pub fn update(side: &mut PlaySide, world: &WorldState, player: Vec3, dt: f32, hud: &mut Hud) // Once a frame: explore places and clear/ready checks (throttled inside the hooks), then the tracker rows.
pub fn announce(events: &[GuildTaskEvent], hud: &mut Hud) // Shows a notice for each task that just became ready to claim. Ordinary progress shows nothing.
pub fn hand_in(hooks: &mut GuildTaskHooks, manager: &mut GuildManager, bag: &mut Inventory, guild_pos: Vec3, player: Vec3, task_id: &str,) -> (String, Vec<GuildTaskEvent>) // Hands in what one fetch task still needs from the bag. Only that task is served; the items are

rotland/src/app/frame_horses.rs

rotland/src/app/frame_input.rs
pub mod build_mode
pub enum InputOutcome { MenuOpen, Active } // Result of input processing for the frame.

rotland/src/app/frame_input/build.rs

rotland/src/app/frame_input/equipment.rs
pub fn apply_hand(change: play::HandChange, render: &mut RenderState, play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState,) // Puts a weapon in hand (or empties it): the swing uses its numbers, the model shows in the hand.

rotland/src/app/frame_input/hotbar.rs

rotland/src/app/frame_input/keys.rs
pub fn process_input(input: &Input, dt: f32, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState,) -> InputOutcome // Reads hardware inputs, handles hotkeys for hub and menus, and constructs player Actions.

rotland/src/app/frame_pens.rs
pub fn pen_box(place: &PenPlace) -> PenBox // The ground box of one pen, ready for `PenBox::contains`.
pub fn pen_places(world: &WorldState) -> Option<(PenPlace, PenPlace)> // The stable and kennel places at the first camp. None without a world or a camp.
pub fn pen_map_marks(world: &WorldState) -> Vec<(Vec2, &'static str)> // Map labels for the two pens: the centre of each pen in world (x, z) and its name on the map.
pub fn dog_pen_step(attack: bool, in_camp: bool, mode: DogMode, memory: Option<DogMode>) -> (Option<DogMode>, Option<DogMode>) // The dog's pen step for this frame: the mode to set (None = leave it) and the memory to keep.
pub fn horse_pen_step(attack: bool, in_camp: bool, mode: HorseMode, ridden: bool, memory: Option<HorseMode>) -> (Option<HorseMode>, Option<HorseMode>) // The horse's pen step for this frame: the mode to set (None = leave it) and the memory to keep.
pub fn horse_walk_step(from: Vec3, to: Vec3, speed: f32, dt: f32) -> Vec3 // One flat step (x, z) towards `to` at `speed` m/s. Stops on the target. The height follows `to`.
pub fn pen_walk_yaw(dx: f32, dz: f32) -> f32 // Yaw that faces a flat direction, with the game's rule: forward is (-sin yaw, -cos yaw).

rotland/src/app/frame_recruit_revive.rs

rotland/src/app/frame_siege.rs
pub fn load_system() -> Option<SiegeSystem> // Loads `data/siege.json`. A broken or missing file logs a warning and turns the feature off.
pub fn clear(play: &mut PlaySide) // Forgets all siege timers and the alert. Call when the player dies or a save loads.
pub fn start_region_siege(play_state: &mut crate::play::PlayState, day: i32, hour: f32) // Region link hook: forces tonight's camp siege through the camp-nights system.
pub fn update_siege(dt: f32, pack: Option<&pack::ModelPack>, play: &mut PlaySide, physics: &mut PhysicsWorld, zombies: Option<&mut Zombies>, player: Vec3, alive: bool,) // Runs one siege step: zombies that are alive and near the base hit blocking parts.
pub fn aimed_damaged_part(base: &BaseState, config: &BuildConfig, camera: &Camera) -> Option<(String, f32)> // The damaged part the player is looking at (within reach), as `(name, health fraction)`.
pub fn menu_open(ui: &UiState) -> bool // True when a menu screen (other than none) is open, so the in-world labels stay hidden.

rotland/src/app/frame_sim.rs
pub fn update_sim(dt: f32, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState, audio: &mut AudioState,) // Executes entity AI simulations: zombies, POI spawns, voices, guards, wildlife, cars, and dogs.

rotland/src/app/frame_sim/actors.rs

rotland/src/app/frame_sim/input.rs

rotland/src/app/frame_sim_actors.rs

rotland/src/app/frame_sim_player.rs

rotland/src/app/frame_sim_zombies.rs

rotland/src/app/frame_sim_zombies/poi.rs

rotland/src/app/frame_sim_zombies/step.rs

rotland/src/app/frame_sim_zombies/voices.rs

rotland/src/app/frame_squad_keys.rs

rotland/src/app/frame_team.rs
pub struct TeamFigure { draw: CompanionDraw, model: &'static str, order_label: &'static str, anim_role: NpcAnimRole, velocity: Vec3, just_hit: bool, reviving: bool, distance_to_player: f32 } // One teammate as drawn this frame: the runtime snapshot plus its model, role, and motion.
pub struct TeamScratch { key: Option<(Vec<GuildRecruit>, Vec3)>, targets: Vec<CompanionTarget>, names: Vec<(String, Vec3)>, events: Vec<CompanionEvent>, prev_positions: HashMap<String, Vec3>, prev_health: HashMap<String, f32>, anim_tracks: HashMap<String, NpcAnimTrack>, figures: Vec<TeamFigure>, reviver: Option<ReviverState>, reviving_player: bool, recruit_revive: Option<(String, f32)>, player_health_frac: f32, is_night: bool, is_storm: bool, is_rain: bool } // Reused buffers and the guild key the squad was last synced with (kept in PlaySide, so frames do not allocate).
TeamScratch::reset(&mut self) // Forgets the synced state so the next frame rebuilds the squad from the guild.
pub struct TeamFrame { dt: f32, player: Vec3, player_yaw: f32, camp: Option<Vec3>, player_downed: bool, teammate_range: f32 } // What the teammates need to know about the world this frame.
pub fn load_squad() -> Option<CompanionSquad> // Loads the teammate tuning. A failure logs a warning and turns the feature off (never a crash).
pub fn camp_point(world_gen: Option<&world::WorldGenerator>) -> Option<Vec3> // The first settlement's centre: where teammates guard and wait.
pub fn reset(side: &mut PlaySide) // A new world or a loaded save: a fresh squad, synced from the guild (with saved health) on the next frame.
pub fn write_health_back(side: &mut PlaySide) // Before a save: copies each teammate's health onto its recruit. `saved_health` never returns 0.
pub fn on_morning(companions: &mut Option<CompanionSquad>, team: &mut TeamScratch, camp: Option<Vec3>, hud: &mut Hud,) // Morning rollover: downed teammates get back up at camp with part of their health.
pub fn update(frame: &TeamFrame, z: &mut Zombies, physics: &PhysicsWorld, nav: &dyn game::nav::NavQuery, side: &mut PlaySide, hud: &mut Hud, models: Option<&mut CompanionModels>,) // Once a frame from the simulation: sync with the guild, move and fight, zombies hit back, and animate.

rotland/src/app/frame_team/update.rs

rotland/src/app/frame_team_revive.rs

rotland/src/app/frame_team_view.rs
pub fn apply_npc_anim(animator: &mut HumanoidAnimator, plan: &NpcAnimPlan<'_>, dt: f32) // Applies a resolved [`NpcAnimPlan`] to a [`HumanoidAnimator`] using the player's API.
pub fn draw_hud(ctx: &egui::Context, figures: &[TeamFigure], view_proj: Mat4, player: Vec3) // Party panel on the left, and name tags over living teammates in range and in front of the camera.

rotland/src/app/frame_ui.rs
pub mod job_view
pub fn fill_keys(text: &str) -> String // A tip's key names ({interact}, {slot_1}...) as the keys this game uses.
pub fn dog_command(dogs: &mut game::Dogs, cmd: hub_ui::DogCommand, state: &mut hub_ui::HubUiState, bag: &mut game::items::Inventory,) -> Option<String> // A button on the dog's menu or pack screen (Godot DogMenu / DogPackScreen). Returns a status line.
pub fn move_stack(from: &mut game::items::Inventory, to: &mut game::items::Inventory, slot: usize, count: u32,) -> String // Moves `count` (0 = all) of a slot's items into another inventory; what does not fit goes back.
pub fn draw_ui(ctx: &egui::Context, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState,) // Draws all egui user interfaces: speech bubbles, HUD, camp screens, player hub, and pause menus.

rotland/src/app/frame_ui/camp.rs

rotland/src/app/frame_ui/hub.rs

rotland/src/app/frame_ui/hub/actions.rs

rotland/src/app/frame_ui/hub/view.rs

rotland/src/app/frame_ui/hud.rs

rotland/src/app/frame_ui/hud/vehicle.rs

rotland/src/app/frame_ui/job_view.rs
pub fn distress_info(d: &DistressState, max_accepted: usize) -> DistressTabInfo // The Radio tab snapshot: the offers first, then accepted calls that are no longer offered.
pub fn distress_names(d: &DistressState) -> Vec<String> // Names of the accepted calls, in accept order (HUD tracker rows).
pub fn tab_for_flag(flag: JobTabFlag) -> JobTab // Maps the `--job-tab` flag to the tab it names.
pub fn apply_job_tab_flag(flag: JobTabFlag, hub: Option<&mut crate::hub_ui::HubUiState>, camp: &mut Option<crate::camp_ui::CampUiState>,) // Applies `--job-tab` (R60-06, fixed R60-11). With `--hub=` the hub Jobs tab picks the tab;
pub fn job_pins(play: &PlayState, world: &WorldState, player_xz: Vec2) -> (Vec<MapMarker>, Vec<String>) // Map pins and notices for the accepted jobs (R60-07): guild Explore and Clear, and distress calls.
pub fn pins_from_parts(player_xz: Vec2, explore_names: &[String], clear_types: &[String], explore_places: &[(String, Vec3)], found: &[MapBuilding], distress_spots: &[[f32 // Pure: the pins and notices from the parts `job_pins` gathers.

rotland/src/app/frame_warmth.rs
pub fn update_weather_and_warmth(dt: f32, play: &mut PlaySide, world: &WorldState, actors: &mut ActorsState) // Advances weather, then body warmth; applies cold/heat damage through the normal damage path.

rotland/src/app/frame_water.rs
pub struct WaterPlay { fishing_cfg: FishingConfig, swim_cfg: SwimmingConfig, fishing: FishingSession, hands: SwimHands, in_deep: bool, can_fish: bool, has_rod: bool, warning: WaterWarning, stamina_fraction: f32, dirty_water_cooldown: f32, last_health: f32 } // Fishing and swimming state kept between frames.
pub fn update_water_play(dt: f32, attack: bool, time: f64, render: &mut RenderState, play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState,) // Runs the hand stowing, fishing and water HUD state for one frame. Call after the actors update.

rotland/src/app/frame_wet.rs
pub struct WetWorld { puddles: PuddleFx, footprints: FootprintFx, fire: FirePlay, fire_marks: Vec<GroundDisc>, fire_char: Option<GroundDiscs> } // The puddles and footprints of the world, kept in the render state so they can be drawn.
WetWorld::clear(&mut self) // A new world starts dry with no prints.
pub fn fire_char_batch<'a>(renderer: &'a mut Option<GroundDiscs>, marks: &[GroundDisc], color: Option<[u8 // R89: the char-mark batch for drawing (None when nothing has burnt). Borrows only the two
pub fn update_wet_world(dt: f32, play: &PlaySide, wet: &mut WetWorld, world: &WorldState, actors: &ActorsState) // Updates puddles and footprints for this frame. Needs a weather system and the world generator.

rotland/src/app/frame_world.rs
pub fn update_needs(dt: f32, play: &mut PlaySide, actors: &mut ActorsState, audio: &mut Option<audio::Audio>,) // Ticks survival needs (hunger, thirst) and active crafting timers.
pub fn update_world_interactions(input: &Input, dt: f32, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState, audio: &mut Option<audio::Audio>,) // Guns shooting, reload, bash, and world interaction prompts (crates, NPCs, cars, butchering).

rotland/src/app/frame_world/boarding_prompt.rs

rotland/src/app/frame_world/car_interact.rs

rotland/src/app/frame_world/car_interact/prompts.rs

rotland/src/app/frame_world/corpse_fire.rs

rotland/src/app/frame_world/focus.rs

rotland/src/app/frame_world/gun.rs

rotland/src/app/frame_world/horse_interact.rs

rotland/src/app/frame_world/npc_prompts.rs

rotland/src/app/frame_world/npc_prompts/prompts.rs

rotland/src/app/frame_world/recruit_revive_prompt.rs

rotland/src/app/frame_world/wall_repair_prompt.rs

rotland/src/app/frame_world/world_prompts.rs

rotland/src/app/frame_world/world_prompts/interact.rs

rotland/src/app/free_fly_glue.rs
pub const COPY_FILE: &str // File name of the copied camera (in the save folder, never in the game data).
pub fn step(state: &mut DevPanelState, camera: &Camera, input: &Input, dt: f32, cfg: &FlyConfig, save_dir: &Path) // Runs once per frame, from the game's update.
pub fn draw_camera(state: &DevPanelState, scene_pose: Option<&crate::scene::setup::CameraPose>, game: Camera) -> Camera // The camera to draw this frame: the free-fly pose, else the scene's fixed pose, else the game camera.

rotland/src/app/metro_flags.rs

rotland/src/app/metro_flags/geometry.rs
pub struct TopView { pitch: f32, spring: f32 } // Camera settings for the `top` spot: the rig's pitch (radians, negative = down) and spring length.
pub struct MetroPose { pos: Vec2, yaw: f32, top: Option<TopView>, y: Option<f32> } // Where to teleport: world XZ, Godot yaw, optional camera override, and optional roof/lobby Y.
pub fn top_spring(height: f32, eye_height: f32, pitch: f32) -> f32 // Rig spring length that puts the camera `height` metres above the feet when the camera looks
pub fn nearest_avenue(streets: &[MetroStreet], p: Vec2) -> Option<&MetroStreet> // The avenue whose centreline is closest to `p` (site-local). None when the city has no avenue.
pub fn edge_pose(entrance: Vec2, far: Vec2, center: Vec2) -> MetroPose // `EDGE_INSET_M` along the avenue from `entrance` toward `far`, looking at `center`.
pub fn core_pose(center: Vec2, avenue_dir: Vec2) -> MetroPose // The city centre, looking along the avenue direction `avenue_dir` (world XZ).
pub fn point_back_from_end(points: &[Vec2], back: f32) -> Option<(Vec2, Vec2)> // The point `back` metres before the polyline's end, and the travel direction there.
pub fn highway_pose(points: &[Vec2], width: f32) -> Option<MetroPose> // On the highway shoulder `HIGHWAY_BACK_M` before the city, looking along the road at the city.
pub fn town_view_pose(town_center: Vec2, center: Vec2, distance: f32) -> MetroPose // `distance` metres from the town centre on the side facing the city, looking at `center`.
pub fn top_pose(center: Vec2, from: Vec2, eye_height: f32) -> MetroPose // Above the Core centre, looking down `TOP_PITCH_DEG` toward the city from the highway side
pub fn tower_front_dir(yaw: f32) -> Vec2 // World XZ unit direction that a tower's front (its lobby door, Blender +Y / glTF -Z) faces.

rotland/src/app/metro_flags/pose.rs
pub fn metro_pose(spot: MetroSpot, metro: &MetroWorld, town_center: Option<Vec2>, town_distance: f32, eye_height: f32,) -> Option<MetroPose> // The pose for `spot` in the metro city. None when the city lacks what the spot needs

rotland/src/app/metro_flags/spot.rs
pub enum MetroSpot { Edge, Core, Highway, TownView, Top, Lobby, Landmark, Fallen, Leaning, Burnt, Carwall, Camp, Herd, Crows, CrowsUp, Army, Night, Hospital, HospitalIn, Police, PoliceIn, Fire, FireIn, Armyline, ArmylineTop, Climb, ClimbStairs, ClimbFloor, ClimbRoof, RoofPlanks, FireEscape, Radio, SafeHouse, SafeHouseBed, SafeHouseClaimed, SafeHouseStreet, SafeHouseEdge, Park, ParkPond, Stadium, StadiumIn, StadiumNight, RooftopCamp, RooftopTrader, RescueFloor, Subway, SubwayHall, SubwayPlatform, SubwayTrain, SubwayDark, WallBack, Tunnel, TunnelDoor, TunnelWreck, TunnelDark, TunnelMouth } // The twelve places `--metro=<spot>` can teleport to.
MetroSpot::parse(raw: &str) -> Option<Self> // Parses a spot name (any case). None for an unknown name.

rotland/src/app/metro_flags/towers.rs
pub fn lobby_pose(tower: &TowerSpot) -> MetroPose // Inside the ground-floor lobby at `tower.pos`, facing its street door.
pub fn landmark_pose(tower_pos: Vec2, tower_height: f32, ave_a: Vec2, ave_b: Vec2, dist_m: f32, eye_height: f32,) -> MetroPose // On the avenue `(ave_a, ave_b)` `dist_m` from `tower_pos`, facing the tower and aiming at 85% of `tower_height`.
pub fn nearest_tower_of_style(towers: &[TowerSpot], center: Vec2, style: TowerStyle,) -> Option<&TowerSpot> // Nearest tower of `style` to `center`. None when the city has no tower of that style.
pub fn style_pose(tower: &TowerSpot) -> MetroPose // On the street in front of `tower`, facing its facade.

rotland/src/app/metro_flags_r41.rs

rotland/src/app/metro_flags_r42.rs

rotland/src/app/metro_flags_r43.rs

rotland/src/app/metro_flags_r44.rs

rotland/src/app/metro_flags_r45.rs
pub const PARK_VIEW_M: f32 // Park spot: the camera stands this far from the park centre, on the pond side.
pub const PARK_PITCH_DEG: f32 // Park spot: the camera looks down this many degrees over the trees.
pub const PARK_SPRING_M: f32 // Park spot: third-person spring length behind the player.
pub const POND_VIEW_OUT_M: f32 // Pond spot: the player stands this far past the pond edge, facing the water.
pub const STADIUM_DAY_VIEW_M: f32 // Stadium day spot: this far out from the north gate, on the avenue.
pub const STADIUM_NIGHT_VIEW_M: f32 // Stadium night spot: this far out from the north gate, on the avenue.
pub const PITCH_VIEW_M: f32 // Pitch spot: this far from the pitch centre, facing the relief camp.
pub fn spot_hour(spot: MetroSpot) -> Option<f32> // The hour an R45 spot starts at: noon for the day spots, 23:00 for the night spot.

rotland/src/app/metro_flags_r46a.rs
pub fn is_subway_spot(spot: MetroSpot) -> bool // True for the five subway flag spots.
pub fn spot_hour(spot: MetroSpot) -> f32 // The hour a subway spot starts at: 23:00 for the dark hall, noon for the rest.
pub fn spot_flashlight(spot: MetroSpot) -> bool // The flashlight state a subway spot starts with. Only the three lit spots turn it on.

rotland/src/app/metro_flags_r46b.rs
pub struct TunnelPoseNumbers { tunnel_door_view_m: f32, tunnel_wreck_view_m: f32, tunnel_pose_fraction: f32, tunnel_mouth_view_m: f32, tunnel_mouth_in_m: f32 } // The tunnel keys of `flagPoses` in `data/subway.json`.
pub fn tunnel_pose_numbers() -> &'static TunnelPoseNumbers // Reads the tunnel pose numbers from `data/subway.json` (cached). Panics on a missing key.
pub fn is_tunnel_spot(spot: MetroSpot) -> bool // True for the five tunnel flag spots.
pub fn tunnel_spot_hour(spot: MetroSpot) -> f32 // The hour a tunnel spot starts at: 23:00 for the dark spot, noon for the rest.
pub fn tunnel_spot_flashlight(spot: MetroSpot) -> bool // The flashlight state a tunnel spot starts with: only the dark spot turns it off.
pub fn tunnel_stand_fraction(spot: MetroSpot, t: &SubwayTunnel) -> Option<f32> // The path fraction a tunnel spot stands at. `tunnel` and `tunnel_dark` use `tunnelPoseFraction`;
pub fn r46b_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> // The R46b pose for `spot` (the tunnel spots and the mouth view), or None for other spots or when

rotland/src/app/metro_flags_r47.rs
pub struct WallBackNumbers { wall_back_from_wall_m: f32 } // The R47 key of `flagPoses` in `data/subway.json`.
pub fn wall_back_numbers() -> &'static WallBackNumbers // Reads `wallBackFromWallM` from `data/subway.json` (cached). Panics on a missing key.
pub fn wallback_pose(st: &SubwayStation, numbers: &WallBackNumbers) -> MetroPose // Ticket hall: `wallBackFromWallM` in front of the solid +x end wall, facing along the hall.
pub fn open_strip_z(st: &SubwayStation) -> f32 // Station z of the middle of the hall strip that has no kiosk shafts in it.

rotland/src/app/minimap.rs
pub fn draw_minimap_hud(ctx: &egui::Context, world: &WorldState, actors: &ActorsState, play_state: &PlayState, ui: &mut UiState,) // Top-level frame helper called once per frame from `frame_ui::draw_ui`.

rotland/src/app/minimap/overlay.rs

rotland/src/app/minimap_cache.rs
pub struct MinimapStreetsConfig { street_color: egui::Color32, road_color: egui::Color32, blocked_color: egui::Color32, street_min_px: f32, water_color: egui::Color32, dock_color: egui::Color32, dock_width: f32, village_lot_color: egui::Color32, village_lot_outline: egui::Color32, fishing_spot_color: egui::Color32 } // Visual styling configuration for city streets and camp road on the mini-map.
MinimapStreetsConfig::load_default() -> Self
MinimapStreetsConfig::load(path: &Path) -> Self
pub struct MinimapState { config: game::MinimapConfig, streets_cfg: MinimapStreetsConfig, chunk_terrain: HashMap<IVec2, Vec<[u8; 3]>>, patch_rgba_scratch: Vec<u8>, texture: Option<egui::TextureHandle>, texture_bounds: Option<(Vec2, Vec2)>, cached_key: Option<(usize, IVec2, u32, u64)>, camp_sites_scratch: Vec<game::MinimapCampSite>, camps_scratch: Vec<Vec2>, zombies_scratch: Vec<Vec2> } // Persistent mini-map state: data-driven config, cached chunk terrain, cached patch, scratch buffers.

rotland/src/app/minimap_draw.rs

rotland/src/app/minimap_draw/features.rs

rotland/src/app/minimap_draw/markers.rs

rotland/src/app/minimap_draw/streets.rs

rotland/src/app/minimap_metro.rs

rotland/src/app/minimap_noise.rs
pub struct RingColors { gun: [u8; 4], car: [u8; 4], scream: [u8; 4] } // Ring colours (RGBA 0-255), one per kind, from `colors` in `data/noise_rings.json`.
pub fn load_ring_config() -> Result<NoiseRingConfig, String> // Pool limits (`cap`, `lifetimeSeconds`) from `data/noise_rings.json`.
pub fn load_ring_colors() -> Result<RingColors, String> // Ring colours from `colors` in `data/noise_rings.json`.
pub struct MinimapRings { pool: Option<NoiseRings>, colors: Option<RingColors> } // The mini-map's noise rings: the pool and the colours. Loaded once, when the actors state is made.
MinimapRings::pool(&self) -> Option<&NoiseRings>
MinimapRings::tick(&mut self, dt: f32) // Ages the rings. Called once per frame from the gun block (the only per-frame place that owns both `dt` and the actors).
MinimapRings::push(&mut self, kind: NoiseKind, xz: Vec2, radius: f32)
MinimapRings::push_gun(&mut self, position: Vec3, radius: f32) // One gunshot: the ring uses the noise's x and z.
MinimapRings::push_car_events(&mut self, events: &[(Vec3, f32)]) // Engine and horn events of the cars, as `(position, radius)` pairs.
MinimapRings::push_scream(&mut self, position: Vec3, radius: f32) // One zombie scream, with the zombie's scream radius.
MinimapRings::push_demo(&mut self, player_xz: Vec2) // `--noise-demo`: one ring of each kind, placed around the player.
pub fn gun_ring_from(noise_pos: Vec3, radius: f32) -> (Vec2, f32) // The ring for one gunshot: its centre on the ground (x, z) and its radius.
pub fn ring_screen_offset(ring_xz: Vec2, player_xz: Vec2, px_per_metre: f32) -> Vec2 // Where a world point (x, z) sits on the mini-map, relative to the mini-map centre (the player).
pub fn draw_noise_rings(painter: &egui::Painter, centre: Pos2, player_xz: Vec2, pool: &MinimapRings, px_per_metre: f32, disk_r: f32,) // Draws every ring as a thin circle, fading with its age. Parts outside the disk are left out.
pub fn ring_pieces_in_disk(offset: Vec2, r_px: f32, disk_r: f32) -> Vec<(Vec2, Vec2)> // The ring as short straight pieces, cut exactly at the round mini-map edge (`disk_r`).

rotland/src/app/mod.rs
pub mod bug_snapshot_glue
pub mod free_fly_glue
pub mod minimap
pub mod anim_shot
pub mod bench
pub mod bench_v10_run
pub mod frame_actors
pub mod frame_audio
pub mod frame_gore
pub mod frame_camp
pub mod frame_cars
pub mod frame_guild
pub mod frame_input
pub mod frame_water
pub mod frame_sim
pub mod frame_siege
pub mod frame_team
pub mod frame_ui
pub mod frame_warmth
pub mod frame_fire
pub mod frame_wet
pub mod frame_world
pub mod render_frame
pub mod save_load
pub mod spikes
pub mod start_world
pub mod startup
pub mod test_flags
pub mod state
pub mod stats

rotland/src/app/render_frame.rs
pub fn render_frame(gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState, audio: &mut AudioState,) // Renders the 3D scene: updates streamed chunks, prepares skeletal instances, sets lighting, and draws passes.

rotland/src/app/render_frame/actors_pose.rs

rotland/src/app/render_frame/beds.rs

rotland/src/app/render_frame/boat_pose.rs

rotland/src/app/render_frame/boats.rs

rotland/src/app/render_frame/campfire.rs

rotland/src/app/render_frame/cars.rs

rotland/src/app/render_frame/debug_views.rs

rotland/src/app/render_frame/emissive.rs

rotland/src/app/render_frame/graphics.rs

rotland/src/app/render_frame/lighting.rs

rotland/src/app/render_frame/passes.rs

rotland/src/app/render_frame/player_pose.rs

rotland/src/app/render_frame/player_pose/on_foot.rs

rotland/src/app/render_frame/post.rs

rotland/src/app/render_frame/prep.rs

rotland/src/app/render_frame/ride_pose.rs

rotland/src/app/render_frame/setup.rs

rotland/src/app/render_frame/stream.rs

rotland/src/app/render_frame/torches.rs

rotland/src/app/render_frame/train.rs

rotland/src/app/render_frame/vfx_batches.rs

rotland/src/app/render_frame/world_props.rs

rotland/src/app/save_load.rs
pub fn backup_keep_count() -> usize // How many backup copies to keep per slot, from `data/save_backup.json` (`keepCount`).
pub fn read_slot_logged(slots: &save::Slots, slot: usize) -> Result<save::SaveFile, save::SaveError> // Reads a slot. When the main file is broken or missing and a backup copy was used, logs it.
pub fn save_now(session: &mut SessionState, world: &WorldState, actors: &ActorsState, play: &mut PlaySide,) // Writes the game into the active slot (over the file it came from).
pub fn close_menus(ui: &mut UiState) // Closes pause and main menus, returning mouse capture to the game.
pub fn menu_action(action: menus::MenuAction, session: &mut SessionState, world: &WorldState, actors: &ActorsState, play: &mut PlaySide, ui: &mut UiState,) // Does what the player picked in a menu.

rotland/src/app/shield_hold.rs

rotland/src/app/spikes.rs
pub struct SpikeBudgetQueue<T> { queue: VecDeque<T>, max_per_frame: usize } // A per-frame work queue that processes items within a per-frame budget or limit.
SpikeBudgetQueue<T>::new(max_per_frame: usize) -> Self
SpikeBudgetQueue<T>::push(&mut self, item: T)
SpikeBudgetQueue<T>::len(&self) -> usize
SpikeBudgetQueue<T>::is_empty(&self) -> bool
SpikeBudgetQueue<T>::take_frame_budget(&mut self) -> Vec<T> // Takes up to `max_per_frame` items for processing this frame.

rotland/src/app/start_world.rs
pub fn start_world(gpu: &Gpu, save_file: Option<save::SaveFile>, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, _ui: &mut UiState, session: &mut SessionState, audio: &mut AudioState,) // Builds the world for `session.seed` (and restores a save): ground, props, zombies, player, backpack.

rotland/src/app/start_world/camp_setup.rs

rotland/src/app/start_world/entities.rs

rotland/src/app/start_world/finish.rs

rotland/src/app/start_world/reset.rs

rotland/src/app/start_world/restore.rs

rotland/src/app/start_world/stream_start.rs

rotland/src/app/startup.rs
pub fn init(gpu: &Gpu, args: &EngineArgs, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &mut SessionState, audio: &mut AudioState,) // Initializes engine and CLI arguments, sets up save folders, and starts the world.

rotland/src/app/startup/args.rs

rotland/src/app/startup/setup.rs

rotland/src/app/state.rs
pub struct R0 { render: RenderState, world: WorldState, actors: ActorsState, play: PlaySide, ui: UiState, session: SessionState, audio: AudioState } // The top-level Rotland game instance grouping all subsystem states.
R0::player_pose(&self) -> Option<PlayerPose> // Visual hook exposing player state for character models and animations.

rotland/src/app/state/camp.rs
pub struct PlaySide { play: Option<play::PlayState>, clock: world::time::Clock, seasons: world::seasons::SeasonsState, clock_frozen: bool, hour: f32, elapsed_hours: f32, skill_seen: HashMap<String, (u32, f32)>, hint_text: Option<String>, voices_played: u32, pois_cleared: u32, hint_ctx: HintContext, hint_inventory_hash: u64, active_hint_id: Option<String>, build_mode: super::super::frame_input::build_mode::BuildModeState, water: super::super::frame_water::WaterPlay, siege: Option<game::building::siege::SiegeSystem>, breach: crate::breach_play::BreachPlay, companions: Option<game::guild::companion::CompanionSquad>, raiders: Option<game::raiders::Raiders>, team: super::super::frame_team::TeamScratch, guild_hooks: Option<game::guild::GuildTaskHooks>, guild_panel: super::super::frame_guild::GuildTaskPanel, rescue: Option<game::rescue::RescueState>, region_banner: crate::region_banner::RegionBannerTracker, region_play: crate::region_play::RegionPlay, rot_adapt: crate::rot_adapt_play::RotAdaptPlay, weather: Option<crate::weather_play::WeatherPlay>, blizzard: crate::blizzard::BlizzardState, temperature: Option<crate::temperature_play::TemperaturePlay>, sky: Option<crate::sky_play::SkyPlay>, metro: Option<crate::metro_play::MetroPlay>, metro_radio: crate::metro_radio::MetroRadioRuntime, safe_house: crate::safe_house_play::SafeHousePlay, mine_shop: crate::mine_shop::MineShopPlay, subway: crate::metro_subway::SubwayState, power: crate::power_play::PowerPlay, comfort: game::comfort::ComfortState, night_chase: crate::night_chase_play::NightChasePlay, nests: crate::nests::NestPlay, reclaim: crate::reclaim::ReclaimPlay, towers: crate::towers::TowerPlay, livestock: crate::livestock::LivestockPlay, world_aging: crate::world_aging_view::WorldAgingState, traps: crate::traps::TrapPlay, companion_orders: crate::companion_orders::CompanionOrders, endgame: crate::endgame::EndgameTracker } // Backpack, hotbar, camp management, game clock, and survival stats.
pub struct SessionState { snapshot_picture: Option<std::path::PathBuf>, snapshot_after_s: Option<f32>, snapshot_taken: bool, slots: Option<save::Slots>, slot_cards: [menus::SlotSummary; 3], active_slot: u8, loaded_save: Option<save::SaveFile>, pending_world: Option<(i32, Option<save::SaveFile>)>, new_game_setup: Option<game::professions::NewGameSetup>, play_time: f64, quit: bool, time: f32, last_dt: f32, seed: i32, scene: String, walk: bool, walk_time: f32, free_cam: bool, autowalk: bool, autoattack: bool, die_at: Option<f32>, save_at: Option<f32>, forced_zombies: Option<usize>, bench_v10: Option<crate::app::bench_v10_run::V10Run>, start_at: Option<(f32, f32)>, start_yaw: Option<f32>, give: Vec<(String, u32)>, near_animals: Vec<String>, test_campfires: usize, test_climb: bool, test_chop: bool, test_first_person: bool, test_poi: bool, test_backpack: Option<crate::backpack_view::BackpackKind>, test_explosion: bool, test_car_yaw: Option<f32>, anim_shot: super::super::anim_shot::AnimShotState, test_flags: super::super::test_flags::TestFlags, bench: Option<super::super::bench::BenchState> } // Save slots, session timers, and command line test flags.
pub struct AudioState { audio: Option<audio::Audio>, step_timer: f32, car_horn_cooldown: f32, trunk_was_open: bool } // Sound and audio effects.

rotland/src/app/state/player.rs
pub struct PlayerPose { position: Vec3, yaw: f32, horizontal_speed: f32, velocity: Vec3, on_floor: bool, crouching: bool, sprinting: bool, stamina_frac: f32, water_depth: f32, swimming: bool, climbing: bool, on_rungs: bool, first_person: bool } // Visual hook for the player body (to be rendered by another worker).
pub struct KeyMap { movement: game::InputBindings, interact: KeyCode, reload: KeyCode, cycle_ammo: KeyCode, dog_stay: KeyCode, dog_home: (KeyCode, bool), order_wheel: KeyCode, inventory: KeyCode, skills: KeyCode, bounties: KeyCode, profile: KeyCode, map: KeyCode, slots: [KeyCode; 6] } // The keys of the rebindable actions this frame (Godot KeyBindings; Settings > Controls).
KeyMap::from_bindings(kb: &game::KeyBindings) -> Self
pub fn weapon_model_name(def: &game::WeaponDef) -> Option<String> // The pack model name of a weapon ("res://assets/models/weapons/bat.glb" -> "bat").
pub struct ActorsState { player: Vec3, player_ctrl: Option<Player>, player_visual: Option<player_visual::PlayerVisual>, backpack_view: Option<crate::backpack_view::BackpackView>, camera_rig: Option<CameraRig>, mover: physics::CharacterMover, combat: Option<combat::Combat>, zombies: Option<zombies::Zombies>, toxic_clouds: game::zombie::ToxicClouds, wildlife: Option<wildlife::Wildlife>, dogs: Option<dog_view::DogView>, horses: Option<crate::horse_view::HorseView>, team_models: Option<crate::companion_model::CompanionModels>, raider_models: Option<crate::raiders::RaiderModels>, cars: Option<game::Cars>, bikes: Option<game::Bikes>, riding: game::Riding, boats: Option<crate::boat_world::BoatWorld>, rafts: crate::rafts::RaftWorld, carts: Option<crate::carts::CartPlay>, train: Option<crate::train_play::TrainWorld>, handcar: Option<crate::handcar::HandcarWorld>, car_input: game::CarInput, car_camera: game::CarCamera, car_solids: car_solid::ParkedCarSolids, fp_sway: fp_weapon::FpSway, fp_motion: game::FpMotion, vault: game::VaultState, mantle: game::MantleState, slide: game::SlideState, hit_react: game::HitReactState, guard: game::GuardState, shield: Option<crate::shields::HeldShield>, shove_scratch: Vec<(u64, Vec3)>, open_trunk: Option<String>, noise_rings: crate::app::minimap_noise::MinimapRings, camp_guards: Option<game::CampGuards>, camp_npcs: Option<camp_npcs::CampNpcs>, rescue_view: Option<crate::rescue_view::RescueView>, gunsmith_world: crate::gunsmith_play::GunsmithWorld, zombie_voices: Option<game::ZombieVoices>, climb: game::LadderClimb, downed: crate::downed_play::DownedPlay, grenades: crate::grenade_play::GrenadePlay, was_dead: bool, bites_scratch: Vec<f32>, zombie_pos_scratch: Vec<(u64, Vec3)>, voice_zombies_scratch: Vec<VoiceZombie>, guard_posts_scratch: Vec<GuardPost>, guard_targets_scratch: Vec<GuardTarget>, zombie_status_scratch: Vec<(u64, Vec3, bool)>, noises_scratch: Vec<(Vec3, f32)>, heard_scratch: Vec<game::zombie::Noise>, scream_noises: Vec<game::zombie::Noise>, animal_status_scratch: Vec<(u64, Vec3, bool)>, car_solids_scratch: Vec<(String, Mat4, bool)>, car_targets_scratch: Vec<(u64, Vec3)>, car_gone_scratch: Vec<glam::IVec2>, hit_pause: game::HitPause, melee_shake: game::MeleeShake, hit_feel_cfg: game::HitFeelConfig } // Player, combat, zombies, wildlife, companion dogs, and vehicles.
ActorsState::player_pose(&self) -> Option<PlayerPose> // Pose hook exposing player state for visual character models and animations.

rotland/src/app/state/ui.rs
pub struct UiState { menus: Option<menus::Menus>, camp_ui: Option<camp_ui::CampUiState>, hub: Option<hub_ui::HubUiState>, overlays: Option<hub_ui::HubUiState>, gunsmith: Option<crate::gunsmith_play::GunsmithSession>, mine_shop: Option<rotland_ui::shop_ui::MineShopUiState>, vehicle_bay: Option<crate::vehicle_bay::play::VehicleBayPlay>, keys: KeyMap, cursor_captured: bool, e_used: bool, right_held: bool, icons: crate::hud::IconCache, minimap: crate::app::minimap::MinimapState, dev_panel: crate::dev_panel::DevPanelState, hud: crate::hud::Hud } // Menus, camp screens, player hub, HUD toasts, and key state.
UiState::screen_open(&self) -> bool // A camp screen or the hub is open: the mouse is free and the player's hands are busy.

rotland/src/app/state/world.rs
pub struct RenderState { renderer: Option<LitRenderer>, post: Option<engine::render::post::PostPass>, post_options: engine::render::post::PostOptions, camera: Camera, bones: Vec<Mat4>, library: props::PropLibrary, pack: Option<pack::ModelPack>, campfire_meshes: Option<campfire_mesh::CampfireMeshes>, lamp_count: usize, view: rotland_ui::graphics_presets::ViewDistance, lamp_debug: Vec<(glam::Vec3, f32)>, zombie_views: crate::zombies::debug_views::ZombieViews, nav_debug: game::nav::NavDebugSnapshot, pending_weapon_model: Option<Option<String>>, car_markers: crate::car_visuals::CarMarkers, car_emissives: Option<crate::car_visuals::CarEmissiveMeshes>, car_smoke: crate::car_visuals::CarSmokeSystem, fps: f32, flashlight_on: bool, occlusion_disabled: bool, occlusion: crate::view_cull::OcclusionStats, scratch_beds: Vec<props::Placed>, toxic_cloud_view: crate::toxic_cloud_view::ToxicCloudView, toxic_puff_scratch: Vec<crate::toxic_cloud_view::PuffInstance>, ground_detail: crate::ground_detail::GroundDetailLayer, explosion_view: crate::explosion_view::ExplosionView, gun_feel: crate::gun_feel_view::GunFeelView, attachment_view: Option<crate::attachment_view::AttachmentView>, metro_life: crate::metro_life::MetroLife, blood_pool: game::BloodPool, blood_splat: crate::blood_marks::BloodSplatRenderer, blood_scratch: Vec<crate::blood_marks::BloodSplatInstance>, hole_fx: crate::bullet_holes::HoleFx, wet: crate::app::frame_wet::WetWorld, gore_view: crate::gore_view::GoreView, particle_fx: crate::particle_fx::ParticleFx, mine: Option<crate::mine::MineWorld> } // GPU renderer, camera, models, and visual batches.
pub struct WorldState { world_gen: Option<Arc<WorldGenerator>>, streamer: Option<streaming::Streamer>, physics: physics::PhysicsWorld, trees: game::TreeFelling, ore: Option<game::OreNodes>, mine_zombies: Option<crate::mine::zombies::MineZombieRuntime>, bosses: Option<crate::bosses::BossRuntime>, bunker: Option<crate::bunker::BunkerWorld>, bunker_zombies: Option<crate::bunker::zombies::BunkerZombieRuntime>, sewers: Option<crate::sewers::SewersWorld>, sewers_zombies: Option<crate::sewers::zombies::SewerZombieRuntime>, hospital: Option<crate::hospital::HospitalWorld>, mall: Option<crate::mall::MallWorld>, falling: HashMap<String, (glam::IVec2, streaming::TreeSlot)>, poi_markers: HashMap<String, Vec<Vec3>>, poi_zombies: Option<game::PoiZombies>, near_crates_scratch: Vec<LootSpot>, poi_zombie_sites: Vec<PoiZombieSite>, poi_sites_generation: u64, tracked_zombie_scratch: Vec<u64>, cleared_poi_scratch: Vec<String>, army_line_brute_day: Option<i32>, camps: Vec<glam::Vec2>, last_chunk_count: usize, nav: crate::nav_play::NavPlay } // Terrain, streaming chunks, static physics, trees, and POI markers.
WorldState::height(&self, x: f32, z: f32) -> f32

rotland/src/app/stats.rs
pub fn display(ui: &UiState) -> Option<engine::DisplayRequest> // Render scale and V-Sync from Settings, applied while playing (--scale / --vsync still win).
pub fn cursor_grab(ui: &UiState, session: &SessionState) -> Option<bool> // Returns whether the mouse cursor should be captured by the window.
pub fn should_quit(session: &SessionState) -> bool // Returns whether the game loop should terminate.

rotland/src/app/stats/collect.rs
pub fn get_stats(render: &RenderState, world: &WorldState, actors: &ActorsState, play: &PlaySide, _ui: &UiState, session: &SessionState, audio: &AudioState,) -> GameStats // Collects runtime statistics for headless tests, benchmarks, and debug dumps.

rotland/src/app/stats/play.rs
pub fn play_state_stats(play: &PlaySide, world: &WorldState, actors: &ActorsState) -> GameStats // Campfires, the dog and camp car, map progress, hints, and the camp's guards and solids.
pub fn play_camp_stats(actors: &ActorsState, play: &PlaySide) -> GameStats // The player's profile, camp chat bubbles, and lit campfires.

rotland/src/app/stats/world.rs
pub fn world_extra_stats(render: &RenderState, world: &WorldState, actors: &ActorsState, play: &PlaySide,) -> GameStats // Game hour, safe house, subway, hordes, metro density, and the visual effect counters.
pub fn breach_stats(play: &PlaySide) -> GameStats // R84: doors, windows and barricades that broke this run.
pub fn siege_stats(world: &WorldState, actors: &ActorsState, play: &PlaySide) -> GameStats // R83: attackers and targets by wall side, climbers, and the focus side.

rotland/src/app/test_flags/apply.rs

rotland/src/app/test_flags/apply/boat_tp.rs

rotland/src/app/test_flags/apply/care.rs

rotland/src/app/test_flags/apply/danger.rs

rotland/src/app/test_flags/apply/horse_tp.rs

rotland/src/app/test_flags/apply/noise.rs

rotland/src/app/test_flags/apply/startup.rs
pub fn apply_startup(gpu: &Gpu, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState,) // Applies startup dev flags (`--biome`, `--weather`, `--tp-rescue`, `--team`, `--gunsmith*`, `--wear`, `--mods`) after the world is initialized.

rotland/src/app/test_flags/biome_pose.rs
pub fn find_biome_point(camp: Vec2, target: BiomeId, mut sample_fn: impl FnMut(f32, f32) -> BiomeSample,) -> Option<(Vec2, f32)> // Finds a teleport target `(xz, godot_yaw)` for `--biome=<key>`, facing outward from `camp`.

rotland/src/app/test_flags/boat.rs
pub enum BoatFlag { Dock, Rowing, Shore, GetOut, Wade, Trip, MotorWreck, Motor, MotorOut, Island, Wreck, MotorTrip, River, RiverRow } // `--boat=<spot>` picture spots on the first lake dock.
BoatFlag::parse(raw: &str) -> Option<Self> // Parses a `BOAT_FLAG_NAMES` entry (case-insensitive). Anything else is None.
BoatFlag::is_island_spot(self) -> bool // True for the spots placed on the lake island (R50-04).
BoatFlag::key(self) -> &'static str // The flag name as typed on the command line.
pub struct BoatFlagPose { pos: Vec3, yaw: f32 } // Where the player stands for one boat flag.
pub fn boat_flag_pose(lake: &LakeLayout, flag: BoatFlag, ground_y: &dyn Fn(f32, f32) -> f32,) -> Option<BoatFlagPose> // Pose for one boat flag, using the lake's first dock. None when the lake has no dock.

rotland/src/app/test_flags/breach_scene.rs

rotland/src/app/test_flags/broken_loops.rs
pub const PINS_MAP_ZOOM: usize // Map zoom index for the pins pose (the closest step, 1.0 px per m), so both pins read clearly.
pub enum BrokenLoopFlag { Bounty, Water, Cars, Ammo, Pins } // One R56 loop to show in a test pose.
BrokenLoopFlag::parse(raw: &str) -> Option<Self> // Parses a `BROKEN_LOOP_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
BrokenLoopFlag::key(self) -> &'static str // The flag name as typed on the command line.

rotland/src/app/test_flags/bunker.rs

rotland/src/app/test_flags/camp_night.rs
pub enum CampNightFlag { Warn, Probe, Siege, Breach, SiegeView } // Test mode for `--camp-night=<mode>`.
CampNightFlag::parse(raw: &str) -> Option<Self> // Parses a `CAMP_NIGHT_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
CampNightFlag::key(self) -> &'static str // The flag name as typed on the command line.
pub fn start_wall_frac(flag: Option<CampNightFlag>, wall_hp: Option<f32>) -> Option<f32> // Parses `--wall-hp=<0..1>`. Rejects anything outside `0.0..=1.0` or non-numeric.
pub struct CampNightRun { flag: CampNightFlag, elapsed: f32, attack_seen: bool, max_attackers: usize, hp_start: Option<f32>, hp_min: f32, wall_max: f32, repair_asked: bool, repair_done: bool, hp_before_repair: f32, hp_after_repair: f32, breached_seen: bool, traders_closed_seen: bool, reported: bool, done: bool } // Pure per-frame judge for `--camp-night=probe|siege|breach`.
CampNightRun::new(flag: CampNightFlag) -> Option<Self> // Starts a scripted run for `Probe`, `Siege` or `Breach`. Returns `None` for picture-only modes.
CampNightRun::step(&mut self, dt: f32, attack_active: bool, attackers: usize, wall_hp: f32, wall_max: f32, traders_open: bool) // Advances the scripted run by one frame.
CampNightRun::wants_repair(&self) -> bool // True once walls have lost 10% during a siege and repair has not been recorded yet.
CampNightRun::note_repair(&mut self, hp_before: f32, hp_after: f32) // Records the wall HP before and after the scripted repair.
CampNightRun::is_done(&self) -> bool // True once the run reached its goal or hit the 150 s limit.
CampNightRun::verdict(&self) -> Result<(), String> // Checks whether every goal for this mode passed, naming the first missing condition on failure.
CampNightRun::report(&self) -> Vec<String> // Two console lines summarizing the run and its PASS / FAIL verdict.

rotland/src/app/test_flags/camp_pen_pose.rs
pub const PEN_AIM_M: f32 // Look-at height for a pen picture, metres above the camp ground (test aim only).
pub fn pen_pose(pose: CampPose, site_center: Vec2, site_yaw: f32) -> Option<(Vec2, Vec2, f32)> // For a pen pose: `(pen centre, camera spot, godot yaw)` in world XZ. The camera stands `PEN_POSE_M`

rotland/src/app/test_flags/camp_pose.rs
pub const CAMP_CLOSEUP_M: f32
pub const CAMP_CLOSEUP_EYE_M: f32
pub enum CampPose { North, East, South, West, Inside, Overview, Stall, Stall2, Gunsmith, Floodlight, Tower, Stable, Kennel } // One camera spot around the camp for the upgrade pictures.
CampPose::parse(raw: &str) -> Option<Self> // Parses a `CAMP_POSE_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
CampPose::key(self) -> &'static str // The flag name as typed on the command line.
CampPose::is_pen(self) -> bool // True for the pen poses, aimed at the stable or kennel pen (see `camp_pen_pose`).
CampPose::is_closeup(self) -> bool // True for the close-up spots that look at one camp part (see `camp_closeup_target`).
CampPose::closeup_from_outside(self) -> bool // Tower close-ups stand outside the wall: the buildings inside would hide them.
pub fn camp_pose_xz(pose: CampPose, site_center: Vec2, site_yaw: f32, wall_radius: f32) -> Option<(Vec2, f32)> // Player spot `(xz, godot_yaw)` for an outside, inside or overview pose, facing the camp centre.
pub fn camp_closeup_target(pose: CampPose, site_center: Vec2, site_yaw: f32, cfg: &CampLayoutConfigData, levels: CampLevels,) -> Option<(Vec2, f32)> // The part a close-up pose looks at: world XZ and the height to aim at (metres above the camp ground).
pub fn camp_closeup_xz(target: Vec2, site_center: Vec2, from_outside: bool) -> (Vec2, f32) // Close-up spot `(xz, godot_yaw)`: `CAMP_CLOSEUP_M` from the target, facing it. On the camp-centre side
pub fn closeup_pitch(eye_y: f32, aim_y: f32, dist: f32) -> f32 // Camera pitch (radians, up is positive) that looks from `eye_y` at `aim_y`, `dist` metres away.
pub fn camp_pose_label(pose: CampPose, levels: CampLevels) -> String // Notification text: the pose and the five camp levels (W walls, G guards, K workshop, T traders, S gunsmith).

rotland/src/app/test_flags/crash_flags.rs
pub fn crash_test_requested(args: &EngineArgs) -> bool // True when `--crash-test` is given together with `--save-dir=<folder>`.

rotland/src/app/test_flags/from_scene.rs
pub fn apply_scene_setup(flags: &mut TestFlags, s: &SceneSetup) // Copies the scene's setup into the test settings. Call only after `check_scene_setup` passed.

rotland/src/app/test_flags/from_scene/checks.rs
pub fn check_scene_setup(s: &SceneSetup) -> Result<(), String> // Checks every value of a scene `setup`. Returns the first problem as text.

rotland/src/app/test_flags/gear.rs

rotland/src/app/test_flags/graphics.rs
pub fn parse_graphics_flag(raw: Option<&str>) -> Option<Preset> // Parses `--graphics=`. Unknown names are logged and ignored.
pub fn apply_graphics_flag(ui: &mut UiState, flag: Option<Preset>) // Sets the render scale of the flag's preset in memory for this run (the menu's saved value stays on disk).

rotland/src/app/test_flags/hit_feel.rs
pub enum HitFeelFlag { Fight, Gun, Horde20 } // Deterministic flat-plains combat poses for `--hit-feel=<pose>`.
HitFeelFlag::parse(raw: &str) -> Option<Self> // Parses a `HIT_FEEL_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
HitFeelFlag::key(self) -> &'static str // The flag name as typed on the command line.

rotland/src/app/test_flags/horse.rs
pub enum HorseFlag { Herd, Coats, Clips, Approach, Feed, Follow, Stay, Tame, Home, Scare, Ride, Mount, Gaits, Solid, Care, Danger, Hurt, Dead, Fight } // Picture and verification spots for `--horse=<spot>`.
HorseFlag::parse(raw: &str) -> Option<Self> // Parses a `HORSE_FLAG_NAMES` entry (case-insensitive). Anything else is `None`.
HorseFlag::key(self) -> &'static str // The flag name as typed on the command line.
HorseFlag::stand_distance(self) -> f32 // Distance in metres the player stands back from `anchor_xz`.
pub enum HorseGait { Idle, Walk, Trot, Gallop } // Gait for `--horse-gait=idle|walk|trot|gallop` (R52-01 parses only; R52-07 applies it).
HorseGait::parse(raw: &str) -> Option<Self> // Parses a gait name (case-insensitive). Anything else is `None`.
pub enum HorseCam { Side, Front, Back } // Camera side for `--horse-cam=side|front|back` (R52-01 parses only; R52-07 applies it).
HorseCam::parse(raw: &str) -> Option<Self> // Parses a camera side (case-insensitive). Anything else is `None`.
pub enum HorseWeapon { Pistol, Knife, Bat, Spear } // The weapon the rider holds for `--horse-weapon=pistol|knife|bat|spear` (R53-01 parses only; R53-08 draws it).
HorseWeapon::parse(raw: &str) -> Option<Self> // Parses a weapon name (case-insensitive). Anything else is `None`.
pub struct HorseFlagPose { pos: Vec3, yaw: f32, anchor_xz: Vec2 } // Where the player stands for one horse flag, facing `anchor_xz`.
pub fn find_plains_anchor(wgen: &WorldGenerator) -> Option<Vec2> // Scans outward in rings from camp (`120..1200 m`, step `32 m`) for an open flat `BiomeId::Plains`
pub fn test_pose(flag: HorseFlag) -> Option<crate::horse_tame_play::TestPose> // The test pose a flag sets up once the herds exist (`None` for the picture-only spots).
pub fn horse_flag_pose(wgen: &WorldGenerator, flag: HorseFlag, ground_y: &dyn Fn(f32, f32) -> f32,) -> Option<HorseFlagPose> // Computes the player pose for one `--horse=<spot>` flag, facing `anchor_xz`.

rotland/src/app/test_flags/horse_picture_cam.rs
pub const HORSE_PICTURE_CAM_M: f32 // Metres from the horse to the picture camera (close enough to read the horse and the zombies).
pub fn default_horse_picture_cam(flag: Option<HorseFlag>) -> HorseCam // The camera side when `--horse-cam` is not given: the hurt horse is shown from the front (it runs
pub fn uses_horse_picture_cam(flag: Option<HorseFlag>) -> bool // True for the on-foot horse pictures that use the close camera.
pub fn horse_picture_camera(horse: Vec3, yaw: f32, cam: HorseCam) -> (Vec3, Vec3) // `(eye, target)` of the close camera for a horse standing at `horse` (ground height) and facing `yaw`.

rotland/src/app/test_flags/hospital.rs

rotland/src/app/test_flags/job_apply.rs
pub fn apply_job_demo(camp: &mut Camp) // Accepts the first offered call and the first offered Explore and Clear guild tasks.

rotland/src/app/test_flags/job_flags.rs
pub enum JobTabFlag { Quick, Field, Radio } // The Job Board tab a picture run opens on.
pub fn parse_job_tab(raw: &str) -> Option<JobTabFlag> // Parses `quick`, `field` or `radio` (case-insensitive). Anything else is `None`.

rotland/src/app/test_flags/mall.rs

rotland/src/app/test_flags/metro_tp.rs

rotland/src/app/test_flags/mine.rs

rotland/src/app/test_flags/mod.rs
pub fn bench_travel(gpu: &engine::Gpu, render: &mut crate::app::state::RenderState, world: &mut crate::app::state::WorldState, actors: &mut crate::app::state::ActorsState, play: &mut crate::app::state::PlaySide, session: &crate::app::state::SessionState, metro: Option<&str>, mine: Option<&str>,) // V10 P7: the bench flythrough switches place while it runs (New Halden core, then the mine hall).
pub enum TrainFlag { Station, Ride } // R101 train picture spots.
pub enum MineShopFlag { Stand, Open } // MINE-6 `--mine-shop[=stand|open]` picture/test flag.
TrainFlag::parse(raw: &str) -> Option<Self> // Parses `station` or `ride`.
TrainFlag::key(self) -> &'static str // The scene/flag name.
pub struct FireFlag { offset: [f32; 2], radius_m: f32, molotov: bool } // R89 scene fire: where it starts (metres from the player), how wide, and whether it is a molotov.
pub struct TestFlags { down_at: Option<f32>, team: usize, tp_rescue: bool, hold_e: bool, travel: Option<String>, biome: Option<BiomeId>, weather: Option<WeatherKind>, spawn_zombie: Option<String>, town: Option<String>, metro: Option<String>, mine: Option<String>, hospital: Option<String>, mall: Option<String>, bunker: Option<String>, sewers: Option<String>, mine_shop: Option<MineShopFlag>, boat: Option<BoatFlag>, train: Option<TrainFlag>, horse: Option<HorseFlag>, horse_gait: Option<HorseGait>, horse_cam: Option<HorseCam>, horse_hp: Option<f32>, horse_weapon: Option<HorseWeapon>, tower_style: Option<TowerStyle>, map: bool, trailhead: Option<usize>, bridge: Option<usize>, river: Option<usize>, gunsmith: Option<GunsmithTab>, gunsmith_town: Option<String>, wear: Option<(String, f32)>, mods: Option<(String, Vec<String>)>, nvg: bool, graphics: Option<Preset>, hit_feel: Option<HitFeelFlag>, gore_low: bool, wetness: Option<f32>, fire: Option<FireFlag>, wild_spawn: Option<crate::scene::setup::WildSpawnSetup>, broken_loop: Option<BrokenLoopFlag>, broken_loop_wood: Option<u32>, camp_pose: Option<CampPose>, camp_night: Option<CampNightFlag>, wall_hp_frac: Option<f32>, camp_night_run: Option<CampNightRun>, horse_hp_frac: Option<f32>, dog_hp_frac: Option<f32>, downed_recruit: bool, pen_run: Option<PenAnimal>, pen_run_state: Option<PenRun>, job_tab: Option<JobTabFlag>, job_demo: bool, storage: Option<StorageDemo>, noise_demo: bool, crash_test: bool, no_fps: bool, fixed_dt: bool, mega_herd: Option<String>, siege_count: Option<usize>, siege_focus: Option<game::horde_tactics::CampSide>, siege_mode: Option<String>, breach: Option<crate::scene::setup::BreachSetup>, nav_view: bool, nav_door_demo: bool } // Parsed dev-only test flags.
TestFlags::from_args(args: &EngineArgs) -> Self // Reads the dev-only test settings: the active scene's `setup` (R72) plus the command-line

rotland/src/app/test_flags/motor_flags.rs
pub struct IslandPose { xz: Vec2, yaw: f32 } // A picture pose on the island: ground position and Godot yaw.
pub fn island_pose(flag: BoatFlag, island: &Island, dock0_end: Vec2) -> Option<IslandPose> // Pose for an island flag. `dock0_end` is the first dock's water end: it sets the "dock 0 side"

rotland/src/app/test_flags/nav_scene.rs

rotland/src/app/test_flags/pen_run.rs
pub const RUN_LIMIT_S: f32
pub struct PenRun { animal: PenAnimal, elapsed: f32, attack_seen: bool, inside_seen: bool, bitten_inside: bool, out_seen: bool, hp_before: Option<f32>, hp_after: f32, max: f32, last_hp: Option<f32>, reported: bool, done: bool } // The state of one scripted pen run for a horse or a dog.
PenRun::new(animal: PenAnimal) -> Self // A fresh run for `animal`.
PenRun::step(&mut self, dt: f32, attack_active: bool, inside_pen: bool, bitten_while_inside: bool, hp: f32, max: f32,) // Advances the run by one frame. `inside_pen` is true while the animal stands in its pen.
PenRun::is_done(&self) -> bool // True once the animal came out after the attack, or the 150 s limit passed.
PenRun::verdict(&self) -> Result<(), String> // Checks every goal, naming the first one that failed.
PenRun::report(&self) -> Vec<String> // Two console lines: the run summary and its PASS / FAIL verdict.

rotland/src/app/test_flags/pen_run_feed.rs
pub fn pen_bite_seen(last_hp: Option<f32>, hp: f32, inside: bool) -> bool // A bite inside the pen: the health went down since the last frame while the animal stood in its pen.
pub fn feed(run: &mut PenRun, dt: f32, world: &WorldState, actors: &ActorsState, play: &PlaySide) // One frame of the pen run: steps `run` with this frame's state. Does nothing without a camp.

rotland/src/app/test_flags/pen_setup.rs
pub fn spot_in_camp(player: Vec3, centre: Vec3) -> Vec3 // The spot for a test animal: `TEST_SPAWN_M` from the player towards the camp centre (flat).
pub fn pen_picture_xz(pose: Option<CampPose>, pen_run: bool, which: CampPose, pen_xz: Vec2) -> Option<Vec2> // R59-09: where a pen picture's test animal stands. Only for `--camp-pose=stable|kennel` (not a pen

rotland/src/app/test_flags/pose.rs
pub fn tp_rescue_pose(player_pos: Vec3, spots: &[RescueSpot]) -> Option<(Vec3, f32)> // Computes the player position (`6 m` away) and Godot yaw facing the nearest unrescued survivor.
pub fn town_tp_pose(town: &world::towns::TownSite) -> (Vec2, f32) // Computes `(pos_xz, godot_yaw)` 25 m from `town.center` along `-street_dir`, facing the town centre.
pub fn trailhead_tp_pose(trailhead: Vec2, roads: &[world::roads::Road], camp: Vec2) -> (Vec2, f32) // Computes `(pos_xz, godot_yaw)` 25 m before `trailhead`, facing outward along the nearest road.
pub fn river_tp_pose(river: &world::rivers::River) -> Option<(Vec2, f32)> // Computes `(pos_xz, godot_yaw)` on the bank 25 m from river `river`'s midpoint, facing the water.

rotland/src/app/test_flags/recruits.rs
pub fn build_rescued_recruits(count: usize, templates: &[RecruitDef]) -> Vec<GuildRecruit> // Builds `count` free rescued-style recruits from `data/guild.json` recruit templates.

rotland/src/app/test_flags/river_flags.rs

rotland/src/app/test_flags/safehouse.rs

rotland/src/app/test_flags/sewers.rs

rotland/src/app/test_flags/siege_horde.rs

rotland/src/app/test_flags/squad_flags.rs
pub enum PenAnimal { Horse, Dog } // The animal a scripted `--pen-run=` check watches.
PenAnimal::key(self) -> &'static str // The name as typed on the command line and printed in the report.
pub fn parse_pen_run(raw: &str) -> Option<PenAnimal> // Parses `PEN_RUN_NAMES` (case-insensitive). Anything else is `None`.
pub fn parse_hp_frac(raw: &str) -> Option<f32> // Parses a health fraction from `0.0` to `1.0`. Rejects anything outside that range or non-numeric.

rotland/src/app/test_flags/storage_flags.rs
pub enum StorageDemo { Car, Saddlebags, Hold } // The storage screen a picture run opens on, with demo items.
pub fn parse_storage(value: &str) -> Option<StorageDemo> // Parses `car`, `saddlebags` or `hold` (exact lower-case match). Anything else is `None`.

rotland/src/app/test_flags/subway.rs

rotland/src/app/test_flags/tick.rs
pub fn tick_timers(session: &mut SessionState, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, audio: &mut AudioState,) // Runs per-frame dev test flags (`--down-at` and `--hold-e`).

rotland/src/app/test_flags/tp.rs

rotland/src/app/test_flags/tunnel.rs

rotland/src/app/test_flags/wild_spawn.rs
pub fn apply_wild_spawn(actors: &mut ActorsState, world: &WorldState, ws: &WildSpawnSetup) // Spawns every group of `ws` in front of the player (animals as herds when a group has 2+).

rotland/src/app/water_fill.rs

rotland/src/attachment_view.rs
pub fn weapon_light(weapon_id: &str, mods: &[String], reg: &AttachmentRegistry, aiming: bool, position: Vec3, direction: Vec3,) -> Option<SpotLight> // A narrow cone light from a fitted under-barrel weapon light while aiming, or None.
pub struct AttachmentView { mounts: WeaponMounts, meshes: HashMap<String, GpuMesh> } // Cached GPU meshes for weapon attachments and mount-point offsets from `data/weapon_mounts.json`.
AttachmentView::new(device: &wgpu::Device, pack: &ModelPack) -> Self // Loads `data/weapon_mounts.json` and uploads available attachment meshes from `pack`.
AttachmentView::draw_batches<'a>(&'a self, weapon_id: &str, mods: &[String], reg: &AttachmentRegistry, weapon_world: Mat4, main: &mut Vec<SkinnedBatch<'a>>, mut shadow: Option<&mut Vec<SkinnedBatch<'a>>>,) // Appends `SkinnedBatch` draws for every fitted attachment on `weapon_id` at `weapon_world`.

rotland/src/backpack_view.rs
pub enum BackpackKind { Small, Large } // Which backpack model to display on the player's back.
BackpackKind::model_name(self) -> &'static str // Model name inside `ModelPack` (`assets/models/gear/<name>.glb`).
pub struct BackpackAttach { offset: Vec3, rotation_deg: Vec3 } // Bone-local attachment offset and Euler rotation (degrees) for a backpack model.
pub struct BackpackConfig { small: BackpackAttach, large: BackpackAttach } // Attachment offsets loaded from `data/backpack.json`.
BackpackConfig::load_shared() -> Self // Loads `data/backpack.json`, falling back to defaults if missing or invalid.
BackpackConfig::from_json_str(text: &str) -> Result<Self, serde_json::Error>
BackpackConfig::get(&self, kind: BackpackKind) -> BackpackAttach
pub fn backpack_local_matrix(attach: BackpackAttach) -> Mat4 // Computes the local offset matrix from the `chest` bone to the backpack origin.
pub fn backpack_world_matrix(char_world: Mat4, rig: &Rig, skin: &[Mat4], chest_joint: usize, attach: BackpackAttach,) -> Mat4 // Computes the world-space transform of a backpack attached to `chest_joint`.
pub fn select_backpack(inv: &Inventory) -> Option<BackpackKind> // Picks which backpack model to show based on the player's inventory.
pub struct BackpackView { small_mesh: Option<GpuMesh>, large_mesh: Option<GpuMesh>, config: BackpackConfig } // GPU meshes and attachment config for the player's visible backpack.
BackpackView::load(device: &wgpu::Device, pack: &ModelPack) -> Self // Loads `backpack_small` and `backpack_large` meshes from `pack` and offsets from `data/backpack.json`.
BackpackView::draw_batch(&self, pv: &PlayerVisual, kind: Option<BackpackKind>, first_person: bool, char_world: Mat4, bones: &[Mat4], bone_base: usize,) -> Option<SkinnedBatch<'_>> // Returns a `SkinnedBatch` for the equipped backpack in third person, or `None` when hidden/unequipped.

rotland/src/bench.rs
pub const SIDE_SECONDS: f32
pub const TURN_SECONDS: f32
pub const WALK_SPEED: f32
pub fn yaw_at(t: f32) -> f32 // Camera yaw at time `t` after the walk starts (the player always walks forward).

rotland/src/bench_v10.rs
pub const SECTION_SECONDS: f32 // Length of each section in seconds.
pub const STATS_FILE: &str // File name of the stats written by `write_stats`.
pub enum Section { Forest, City, Horde, Mine }
pub const SECTIONS: [Section
Section::key(self) -> &'static str // Key used in the stats file.
pub fn section_at(t: f32) -> Option<Section> // The section running `t` seconds after the start. `None` before the start and from 60 s on.
pub struct Recorder { frames: [Vec<f32>; 4] } // Frame times (seconds) of each section, kept until the run ends.
Recorder::push(&mut self, t: f32, dt: f32) // Adds one frame that started `t` seconds into the run and took `dt` seconds.
Recorder::report(&self, fps_floor: f64) -> Report // The whole run as a report, judged against the FPS floor (average over all frames).
pub struct SectionStats { section: String, frames: u64, avg_fps: f64, one_pct_low_fps: f64, frame_ms_avg: f64 } // Stats of one section.
pub struct Report { sections: Vec<SectionStats>, avg_fps: f64, fps_floor: f64, pass: bool } // The whole run: one entry per section, the overall average and the pass or fail mark.
pub fn section_stats(section: Section, times: &[f32]) -> SectionStats // Stats of one section from its frame times (seconds). Empty input gives zeros.
pub fn summary_line(report: &Report) -> String // One line for the console: every section, then the overall average and PASS or FAIL.
pub fn write_stats(out_dir: &Path, report: &Report) -> Result<PathBuf, String> // Writes `bench_v10.stats.json` into `out_dir` and returns its path.

rotland/src/bike_play.rs
pub fn spawn_bikes(actors: &mut ActorsState, world_gen: &world::WorldGenerator) // Places the starter bikes near the first settlements (`data/motorbike.json` `spawn`).
pub fn bike_prompt(input: &Input, play_state: &mut PlayState, actors: &mut ActorsState, ppos: Vec3, facing: Vec3, pressed: bool, npc_none: bool, mut prompt: Option<String>, mut dist: f32,) -> (Option<String>, f32) // The E prompt for a bike in reach (ride, pour fuel, repair) and getting on.
pub fn drive_or_exit_bike(input: &Input, dt: f32, actions: &game::Actions, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState, session: &SessionState, audio: &mut Option<audio::Audio>,) // The keys while riding: E gets off, W/S throttle, A/D steer, Space brake, V camera.
pub fn camera_target(actors: &ActorsState) -> Option<(Vec3, glam::Quat, f32, u128)> // The camera target of the ridden bike (the same chase camera as the car).
pub fn step_bikes(dt: f32, actors: &mut ActorsState, world: &WorldState, play: &mut PlaySide, audio: &mut AudioState,) // One frame of the bikes (called from the car sim step).
pub fn eject_if_incapacitated(actors: &mut ActorsState, world: &WorldState) // Death or knockdown while riding gets the rider off the bike.

rotland/src/bike_save.rs
pub const KEY: &str // Key in `systems.extra`.
pub fn to_extra(bikes: &game::Bikes) -> Value // The save value for every bike.
pub fn restore(bikes: &mut game::Bikes, extra: Option<&Value>) // Restores bikes from a save value (an old save has none and keeps the spawns).

rotland/src/bike_visuals.rs
pub fn bike_parts(gpu: &Gpu, render: &mut RenderState, actors: &ActorsState, beds: &mut Vec<crate::props::Placed>,) // Adds every motorbike (body + front and rear wheel) to the placed list.

rotland/src/blizzard/config.rs
pub struct BlizzardConfig { snow_intensity_threshold: f32, storm_min_intensity: f32, fog_mult_at_full: f32, ambient_chill_c_at_full: f32, cold_rate_mult_at_full: f32, zombie_notice_scale_at_full: f32, sprint_cost_mult_at_full: f32 } // Tunable parameters for winter blizzards loaded from `data/blizzard.json`.
BlizzardConfig::load() -> Result<Self, String> // Loads `data/blizzard.json` via `paths::repo_path`.
BlizzardConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads blizzard rules from an explicit JSON file path.
BlizzardConfig::from_json(text: &str) -> Result<Self, String> // Parses and validates blizzard rules from a JSON string.
BlizzardConfig::cached() -> &'static Self // Returns the process-wide cached blizzard config from `data/blizzard.json` (or defaults on error).

rotland/src/blizzard/mod.rs
pub fn blizzard_strength(kind: WeatherKind, intensity: f32, season: Season) -> f32 // Returns `0.0..=1.0` blizzard strength for the current weather and season.
pub fn blizzard_strength_with(cfg: &BlizzardConfig, kind: WeatherKind, intensity: f32, season: Season,) -> f32 // Pure blizzard strength evaluation against an explicit [`BlizzardConfig`].
pub fn fog_mult_scale(strength: f32) -> f32 // Factor applied to `WeatherLight::fog_mult` for a given blizzard strength (`0..=1`).
pub fn ambient_chill_c(strength: f32) -> f32 // Extra outdoor ambient chill in degrees Celsius for a given blizzard strength (`0..=1`).
pub fn cold_rate_mult(strength: f32) -> f32 // Cooling rate multiplier (`>= 1.0`) applied outdoors while cooling down in a blizzard.
pub fn zombie_notice_scale(strength: f32) -> f32 // Multiplier (`<= 1.0`) on zombie notice sight visibility during a blizzard.
pub fn sprint_cost_mult(strength: f32) -> f32 // Multiplier (`>= 1.0`) on player sprint stamina cost per second during a blizzard.
pub struct BlizzardState { strength: f32, active: bool, started_notice: bool } // Runtime tracker for current blizzard strength and the one-shot start notice.
BlizzardState::update(&mut self, kind: WeatherKind, intensity: f32, season: Season) // Updates blizzard strength from the current weather and season, queuing a one-shot
BlizzardState::clear(&mut self) // Resets active state when no weather controller is present.
BlizzardState::strength(&self) -> f32 // Current blizzard strength (`0.0` when inactive, up to `1.0`).
BlizzardState::take_started_notice(&mut self) -> bool // Consumes the pending `"Blizzard"` start notice flag, returning `true` once per start.

rotland/src/blood_marks.rs
pub struct BloodSplatInstance { pos: Vec3, normal: Vec3, yaw: f32, radius: f32 } // World-space placement for a single pooled ground blood splat.
pub struct BloodSplatRenderer { mesh: Option<GpuMesh> } // Owns the shared blood splat GPU mesh and builds one instanced batch per frame.
BloodSplatRenderer::new() -> Self
BloodSplatRenderer::init(&mut self, device: &wgpu::Device) // Builds the shared low-poly blood splat GPU mesh once lazily.
BloodSplatRenderer::build_batch<'a>(&'a mut self, device: &wgpu::Device, splats: &[BloodSplatInstance], y_offset: f32,) -> Option<SkinnedBatch<'a>> // Emits a single instanced `SkinnedBatch` for all active blood splats, or `None` when empty.
pub fn fill_splat_instances(marks: &[game::BloodMark], fade_sec: f32, out: &mut Vec<BloodSplatInstance>,) // Converts active pooled blood marks into renderable instances, skipping nearly faded marks.

rotland/src/boat_lid.rs
pub fn lid_triangles_for_scene(boats: Option<&BoatWorld>, lake: Option<&LakeLayout>) -> Vec<Vec3> // Lid triangles for this frame (empty when there is no lake or no boats).
pub fn lid_triangles_for_frame(bw: &BoatWorld, lake: &LakeLayout, shape: &HullShape) -> Vec<Vec3> // Lid triangles (a flat list of positions, three per triangle) for every boat that floats.
pub fn floats_as_lid(is_motor: bool, motor_repaired: bool) -> bool // A rowing boat always floats. The motor boat floats only once it is repaired (a wreck sits on the beach).
pub fn lid_triangles(boats: &[(Vec2, f32)], lid_y: f32, shape: &HullShape) -> Vec<Vec3> // Fan triangles for boats given as (centre on the ground plane, yaw), at height `lid_y`.
pub fn boat_axes(yaw: f32) -> (Vec2, Vec2) // Boat forward (bow) and starboard directions on the ground plane, same convention as the boat code:

rotland/src/boat_lid_pass.rs
pub fn draw(gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, tris: &[Vec3]) // Draws the lid triangles (three positions each) as depth only. Does nothing for an empty list.

rotland/src/boat_ride.rs
pub const EXIT_MAX_SPEED_MPS: f32 // The boat must be nearly still before the rower climbs out.
pub enum RiderEvent { NotRiding, Rowed, GotOut, ExitRefused } // What the rider step did this frame.
pub fn rower_controls(move_x: f32, move_y: f32, busy: bool, two_handed: bool) -> BoatControls // Rowing controls from the player's movement keys. W rows forward, A/D turn (the same signs as the
pub fn riding_after_enter(current: &Riding, boat_id: &str) -> Option<Riding> // The riding state after a get-in request. None when the player already rides something.
pub fn seat_position(boat: &Boat, cfg: &BoatConfig, water_y: f32) -> Vec3 // Where the rower sits: the boat's seat offset (right, up, forward) at the water line.
pub fn rower_yaw(boat: &Boat) -> f32 // The rower faces the stern, so the boat's yaw turned half a turn.
pub fn get_in_allowed(boat: &Boat, motor: &MotorState) -> bool // True when the player may get into this boat. Rowing boats always; the motor boat only once repaired
pub fn nearest_in_reach(boats: &[Boat], lake: &LakeLayout, player_xz: Vec2, cfg: &BoatConfig, motor: &MotorState,) -> Option<usize> // Nearest boat the player can climb into, by index. Uses the same rules as `can_get_in`.
pub fn weapon_blocks_in_boat(riding: &Riding, two_handed: bool) -> bool // True when a two-handed weapon is in hand while rowing: no rowing and no swing.
pub fn exit_position(spot: GetOutSpot, lake: &LakeLayout, ground: &dyn Fn(f32, f32) -> f32) -> Vec3 // Where the player lands on getting out, as a world position.
pub struct RowCommand { controls: BoatControls, want_exit: bool } // What the rower asks for this frame: rowing controls, or getting out.
pub fn step_rider(dt: f32, cmd: RowCommand, lake: &LakeLayout, ground: &dyn Fn(f32, f32) -> f32, boats: &mut BoatWorld, riding: &mut Riding, player: &mut Player,) -> RiderEvent // One frame of riding. Moves the boat with the command, seats the player, or gets the rower out
pub struct RiderInput { dt: f32, move_x: f32, move_y: f32, busy: bool, two_handed: bool, interact: bool } // What the player asked for this frame, from keys and the held weapon.
pub fn frame_rider(input: &RiderInput, lake: Option<&LakeLayout>, ground: &dyn Fn(f32, f32) -> f32, boats: Option<&mut BoatWorld>, riding: &mut Riding, player: &mut Player, env: crate::boat_world::motor_rider::MotorEnv,) -> RiderEvent // Runs one frame of riding: the trip test (`BoatWorld::trip`) steers itself, otherwise the keys do.
pub fn eject(lake: Option<&LakeLayout>, ground: &dyn Fn(f32, f32) -> f32, boats: Option<&BoatWorld>, riding: &mut Riding, player: &mut Player,) // Gets the rower out at once (death or knockdown). Uses the same landing spot as a normal exit.
pub fn chase_camera_for(riding: &Riding, boats: Option<&BoatWorld>, lake: Option<&LakeLayout>,) -> Option<(Vec3, Vec3)> // Chase camera (eye, target) while the player rows; None when not in a boat.

rotland/src/boat_river.rs
pub struct RiverReach { cfg: RiverBoatConfig, points: Vec<Vec2>, arc: Vec<f32>, widths: Vec<f32>, hint: Cell<usize> } // One river stretch: a copy of the river's polyline with its arc length, and the stretch settings.
pub struct RiverHit { dist: f32, arc: f32, width: f32, segment: usize } // The nearest point of the river to a position.
RiverReach::new(river: &River, cfg: RiverBoatConfig) -> Self // Copies the river's polyline. `river` is found by name in `RiverNetwork::rivers()` by the caller.
RiverReach::river_length_m(&self) -> f32 // Total length (m) of the river polyline.
RiverReach::nearest(&self, p: Vec2) -> Option<RiverHit> // The closest river point to `p`. Looks near the last hit first; the whole river only when
RiverReach::in_stretch(&self, p: Vec2) -> bool // True when `p` lies on the stretch: its nearest river point is inside `[startM, endM]` and
RiverReach::point_at_arc(&self, s: f32) -> (Vec2, Vec2) // Centre point and downstream tangent at arc length `s` (clamped to the river).
RiverReach::stretch_arc(&self) -> (f32, f32) // Stretch start and end as arc lengths (m).
pub fn river_water<'a>(wgen: &'a WorldGenerator, min_depth_m: f32,) -> impl Fn(Vec2) -> Option<f32> + 'a // The river water rule: the surface height where the river is deep enough, None elsewhere.
pub fn surface_at(wgen: &WorldGenerator, p: Vec2) -> Option<f32> // The river surface under the boat centre (no depth rule: the boat may be on a bank, in its own
pub fn river_spot(reach: &RiverReach, wgen: &WorldGenerator, cfg: &BoatConfig) -> Boat // The mooring spot: the stretch start plus `spawnNearStartM`, beside the bank with the smaller free
pub fn exit_point(boat: &Boat, wgen: &WorldGenerator, cfg: &RiverBoatConfig, bw: &BoatConfig) -> (Vec2, bool) // Where the player lands when getting out: the nearest dry point on either side of the hull within
pub fn float_height(wgen: &WorldGenerator, boat: &Boat, fallback: f32) -> f32 // The boat's surface height for its floating model (the surface under its centre, or `fallback`).
pub fn reach_for_world(wgen: &WorldGenerator) -> Option<RiverReach> // The river boat's stretch in the world (`data/river_boat.json`, found by river name). None when the

rotland/src/boat_river_ride.rs
pub fn is_river_ride(riding: &Riding) -> bool // True when the player rides the river boat.
pub fn river_exit_position(bw: &BoatWorld, wgen: &WorldGenerator, ground: &dyn Fn(f32, f32) -> f32) -> Option<Vec3> // Where the rower lands when getting out (or when ejected): the dry bank, else the water beside the boat.
pub fn frame_river_rider(input: &RiderInput, wgen: &WorldGenerator, ground: &dyn Fn(f32, f32) -> f32, bw: &mut BoatWorld, riding: &mut Riding, player: &mut Player,) -> RiderEvent // One frame of riding the river boat: rows it, seats the rower, or gets the rower out when `interact`
pub fn eject_river(wgen: &WorldGenerator, ground: &dyn Fn(f32, f32) -> f32, bw: &BoatWorld, riding: &mut Riding, player: &mut Player,) // Gets the river rower out at once (death or knockdown), on the same landing spot as a normal exit.

rotland/src/boat_save.rs
pub const KEY: &str // The key in `systems.extra`.
pub fn to_extra(world: &BoatWorld) -> Value // The save value for the current boats, with the motor boat's repair, fuel, health and found state,
pub const HOLD_KEY: &str // The key of the motor boat hold inside the boats save (only written when not empty).
pub fn hold_extra(hold: &Inventory) -> Option<Value> // The hold contents for the save: `None` when the hold is empty (no key is written).
pub fn hold_restore(extra: Option<&Value>, hold: &mut Inventory) // Replaces the hold contents with the saved ones. Missing key (old save or new game) = empty.

rotland/src/boat_trip.rs
pub mod motor_trip
pub fn trip_target(lake: &LakeLayout) -> Option<Vec2> // The far shore sample nearest the point opposite the first dock's end, through the lake centre.
pub fn trip_controls(boat: &Boat, target: Vec2) -> BoatControls // Rowing input that points the boat at `target`.
pub fn trip_arrived(boat: &Boat, target: Vec2) -> bool // True once the boat is near the far shore.

rotland/src/boat_trip/motor_trip.rs
pub fn motor_trip_target(lake: &LakeLayout) -> Option<Vec2> // The point the motor trip drives to: out from dock 0's end, towards the lake centre.
pub fn motor_trip_input(input: &RiderInput, boat: &Boat, target: Vec2, cfg: &MotorConfig) -> RiderInput // The keys the trip presses this frame, for the boat at `boat` heading for `target`. Throttle
pub fn trip_keys(input: &RiderInput, bw: &BoatWorld, lake: &LakeLayout) -> Option<RiderInput> // The keys the trip presses for the motor boat in `bw`. None when there is no motor boat or target.

rotland/src/boat_world.rs
pub mod motor_repair_ui
pub mod motor_ride
pub mod motor_rider
pub mod motor_hud
pub mod motor_spots
pub mod noise_push
pub mod seated_water
pub mod river_glue

rotland/src/boat_world/boat_state.rs
pub struct BoatWorld { boats: Vec<Boat>, cfg: BoatConfig, trip: bool, motor: MotorState, motor_cfg: MotorConfig, motor_noise_timer: super::motor_ride::NoiseTimer, river: Option<crate::boat_river::RiverReach>, river_level: f32, hold: Inventory, hold_cfg: HoldConfig, e_hold: crate::storage_hold::HoldKey } // All boats in the world: the rowing boats first (dock order), then the motor boat if the lake has an island.
pub struct BoatDraw { pos: Vec3, yaw: f32, model: &'static str } // One boat as the renderer draws it: floor position on the water and yaw, and the model to draw.
BoatWorld::new(lake: &LakeLayout, save_value: Option<&Value>, cfg: BoatConfig) -> Self // Boats from a save value (`systems.extra["boats"]`), or the dock spots when it is missing.
BoatWorld::hold_cfg(&self) -> &HoldConfig // The motor boat hold's size, reach and hold time (`data/motor_boat.json`).
BoatWorld::cfg(&self) -> &BoatConfig // The tuning every rowing boat uses.
BoatWorld::motor_cfg(&self) -> &MotorConfig // The tuning of the motor boat.
BoatWorld::motor_boat(&self) -> Option<&Boat> // The motor boat's `Boat`, when the lake has an island.
BoatWorld::step(&mut self, dt: f32, lake: &LakeLayout, controls: &[(usize, BoatControls)]) // Advances every boat by `dt`. `controls` pairs a boat index with its rowing input;
BoatWorld::place_motor_boat(&mut self, pos: Vec2, yaw: f32) // Puts the motor boat at a spot (used when it is repaired: it floats beside the island).
BoatWorld::update_found(&mut self, player: Vec2) -> bool // Marks the motor boat found once the player is within `foundRadiusM` of it. True on that frame.
BoatWorld::instances(&self, lake: &LakeLayout) -> Vec<BoatDraw> // Where each boat is drawn: floor height (`float_y`, or the beach under a wreck) and yaw.
BoatWorld::motor_marker(&self) -> Option<Vec2> // Where the big map marks the motor boat: its position once found, None before.
BoatWorld::all_spots(&self) -> Vec<(String, Vec2)> // Every boat (rowing, river and motor, found or not) with its id and x, z position. For `near`.
BoatWorld::map_marks(&self) -> Vec<(Vec2, f32)> // Flat (x, z) position and yaw of each boat that the maps show: every rowing boat, and the

rotland/src/boat_world/motor_hud.rs
pub fn motor_hud_info(bw: &BoatWorld) -> MotorHudInfo // The readout for the motor boat, from its state. Always Some: the caller only asks while seated.
pub fn motor_key_names(kb: &KeyBindings) -> MotorKeyNames // The key names for the motor boat's prompts: movement and interact from the player's settings,
pub fn motor_key_help(k: &MotorKeyNames) -> String // The key help bar line while seated in the motor boat.

rotland/src/boat_world/motor_repair_ui.rs
pub struct MotorKeys { interact: bool, repair: bool, fuel: bool } // The keys pressed this frame.
pub struct MotorOutcome { prompt: Option<String>, toast: Option<String>, bag_changed: bool, repaired: bool, distance: f32 } // What the caller does after one frame of the motor boat keys.
pub fn prompt_text(title: &str, lines: &[(String, u32, u32)]) -> String // `"<title>: scrap metal 2/4, car parts 0/1"`: each item with have and need.
pub fn pour_result(state: &mut MotorState, cans: u32, cfg: &MotorConfig) -> Option<f32> // Pours one fuel can into the boat when the tank has room. `Some(litres)` means one can is used;
pub fn motor_interact(bw: &mut BoatWorld, inv: &mut Inventory, names: &dyn Fn(&str) -> String, lake: &world::LakeLayout, xz: Vec2, keys: MotorKeys,) -> MotorOutcome // Handles the motor boat's keys for one frame. `names` gives each item's display name.

rotland/src/boat_world/motor_ride.rs
pub struct NoiseTimer { elapsed: f32 } // Time since the last engine noise. It only moves while the engine runs (see `motor_frame`).
NoiseTimer::tick(&mut self, dt: f32, interval: f32) -> bool // Adds `dt`. True once per `interval` seconds (the spare time carries over).
NoiseTimer::reset(&mut self) // Forgets the time: the next engine noise waits a full interval again.
pub struct MotorInput<'a> { controls: BoatControls, dt: f32, zombies: &'a [Vec2] } // What one frame of driving gets: the controls, the frame time and the zombies (world xz).
pub struct MotorFrame { step: MotorStep, noise: Option<(Vec3, f32)>, zombie_hits: f32, bump: f32, out_of_fuel_notice: bool } // What one frame of driving did, for the game loop.
pub fn motor_frame(boat: &mut Boat, state: &mut MotorState, timer: &mut NoiseTimer, input: MotorInput, lake: &LakeLayout, cfg: &MotorConfig,) -> MotorFrame // Drives the motor boat one frame: the motor rules once, then the bump and zombie damage, then the

rotland/src/boat_world/motor_ride_tests/damage.rs

rotland/src/boat_world/motor_ride_tests/enter.rs

rotland/src/boat_world/motor_ride_tests/motion.rs

rotland/src/boat_world/motor_ride_tests/riding.rs

rotland/src/boat_world/motor_ride_tests/save.rs

rotland/src/boat_world/motor_rider.rs
pub struct MotorEnv<'a> { zombies: &'a [glam::Vec2], noise_out: &'a mut Vec<game::zombie::Noise> } // Where the frame's outside things go: the zombies' positions (world xz) and the list of noise
pub fn motor_controls(move_x: f32, move_y: f32, busy: bool) -> BoatControls // Throttle from the keys: W drives forward, S back, A/D turn. Aiming or swinging cuts the throttle
pub fn seat_and_yaw(boat: &Boat, bw: &BoatWorld, water_y: f32) -> (Vec3, f32) // Where the seated driver sits and which way they face. The motor boat's driver faces the bow; a
pub fn chase_camera(boat: &Boat, bw: &BoatWorld, water_y: f32) -> (Vec3, Vec3) // Chase camera (eye, target) behind the motor boat, a little further and higher than the rowing one.
pub fn seat_for_flag(lake: &LakeLayout, bw: &mut BoatWorld, riding: &mut Riding, player: &mut Player, full_tank: bool,) // Test flags `--boat=motor` (full tank) and `--boat=motorout` (no fuel): the boat is repaired and
pub fn living_zombie_xz(zombies: impl Iterator<Item = (Vec3, bool)>) -> Vec<Vec2> // The zombies that may hit the motor boat: only the living ones (a dead zombie does no damage). Each
pub fn frame_motor_rider(input: &RiderInput, lake: &LakeLayout, ground: &dyn Fn(f32, f32) -> f32, bw: &mut BoatWorld, riding: &mut Riding, player: &mut Player, env: MotorEnv,) -> RiderEvent // One frame of the seated motor driver. The boat is only moved here, so nobody aboard = no motion,

rotland/src/boat_world/motor_spots.rs
pub fn island_beach_spot(lake: &LakeLayout) -> Option<(Vec2, f32)> // The wreck's spot and yaw (bow out to the water). `None` when the lake has no island.
pub fn island_float_spot(lake: &LakeLayout, hull: &BoatConfig) -> Option<(Vec2, f32)> // The repaired boat's float spot and yaw: outside the island, in water deep enough for the whole
pub fn ground_y(lake: &LakeLayout, pos: Vec2) -> f32 // Height of the ground under a point (the island beach, or the water level in the water).
pub fn found_now(player: Vec2, boat: Vec2, found: bool, cfg: &MotorConfig) -> bool // True once the player has been within `foundRadiusM` of the motor boat (or it was found before).

rotland/src/boat_world/noise_push.rs
pub fn push_noise(out: &mut Vec<Noise>, events: &[(Vec3, f32)]) // Adds `(position, radius)` noise events to `out`, as zombie `Noise` values.

rotland/src/boat_world/river_glue.rs
BoatWorld::add_river_boat(&mut self, reach: RiverReach, wgen: &WorldGenerator) // Adds the river boat once (a saved record keeps its place; otherwise it is moored at the stretch).
BoatWorld::river_index(&self) -> Option<usize> // Index of the river boat in `boats`, if it exists.
BoatWorld::step_river(&mut self, dt: f32, wgen: &WorldGenerator, controls: &[(usize, BoatControls)]) // Moves the river boat with the rower's controls (zero when nobody rows) and refreshes its float height.
BoatWorld::float_for(&self, boat: &Boat, lake: &LakeLayout) -> f32 // The float height of a boat's model: the river surface for the river boat, else the lake's.

rotland/src/boat_world/seated_water.rs
pub fn water_for_player(zone: LakeZone, seated: bool, position: Vec3, water_level: f32, stamina: f32, on_platform: bool, swim_cfg: &SwimmingConfig, dt: f32,) -> WaterMovementResult // The water effects for the player this frame. Seated in any boat the player is dry: no swimming,

rotland/src/bosses/abilities.rs
pub enum Running { Charge, Burrow } // An ability that plays out over several frames.
pub fn charge_step(pos: Vec3, player: Vec3, speed: f32, dt: f32) -> (Vec3, bool) // Where one charge step takes the boss: the new position and whether it reached the player.
BossRuntime::tick_abilities(&mut self, z: &mut Zombies, mut combat: Option<&mut Combat>, downed: &mut DownedPlay, now: f64, player: Vec3, dt: f32,) // Advances every spawned boss's abilities for this frame: fires the ones the phase allows,

rotland/src/bosses/draw.rs
pub fn draw(ctx: &egui::Context, world: &WorldState, z: Option<&Zombies>, player: Vec3) // Draws the boss bar of whichever boss is in range.

rotland/src/bosses/mod.rs
pub mod abilities
pub mod draw
pub mod step
pub const SAVE_KEY: &str // Extra-systems save key for the list of killed boss ids (`systems.extra`).
pub const HUD_RANGE_M: f32 // The HUD bar shows a boss only this close (metres). Job spec V10 QA.
pub struct BossRuntime { cfg: BossConfig, states: HashMap<String, BossState>, zombie_ids: HashMap<String, u64>, killed: BTreeSet<String>, running: HashMap<String, Running> } // Live boss runtime: one state per boss, the zombie id each boss is drawn as, and killed ids.
pub fn build(killed: &[String]) -> Option<BossRuntime> // Loads the boss config and builds the runtime with the saved killed ids. None when the data
pub fn build_from_save(value: &serde_json::Value) -> Option<BossRuntime> // Builds the runtime from a saved `bosses` value: the killed ids and each boss's damaged health.
pub fn parse_save(value: &serde_json::Value) -> (Vec<String>, HashMap<String, f32>) // Reads a saved `bosses` value. The old format is a plain id array; the new one is
BossRuntime::new(cfg: BossConfig, killed: &[String]) -> Self // Builds the runtime from the config and the saved killed ids. Killed bosses never spawn.
BossRuntime::killed_list(&self) -> Vec<String> // Killed boss ids, for the save.
BossRuntime::to_save(&self) -> serde_json::Value // The `bosses` save value: killed ids and each boss's current health.
BossRuntime::restore_health(&mut self, health: &HashMap<String, f32>) // Restores each non-killed boss's saved health (clamped; unknown ids are ignored).
BossRuntime::def(&self, boss_id: &str) -> Option<&BossDef> // The data of a boss (unique item, journal id, name).
BossRuntime::spawn(&mut self, z: &mut Zombies, place: &str, at: Vec3) -> Option<u64> // Spawns the boss of `place` at `at` as a zombie of its base kind, with the boss health and
BossRuntime::despawn_place(&mut self, z: &mut Zombies, place: &str) // Removes the boss of `place` from the world (the player left). Its health is kept.
BossRuntime::reconcile(&mut self, z: &mut Zombies) -> Vec<BossDeath> // Syncs each spawned boss with its zombie's health, forgets bosses whose zombie is gone and
BossRuntime::hud_bar(&self, z: &Zombies, place: &str, player: Vec3) -> Option<(&str, f32)> // The HUD health bar for the boss of `place`: (name, health 0..=1), only while the boss is
BossRuntime::spawn_lord(&mut self, z: &mut Zombies, name: &str, strength: f32, at: Vec3) -> Option<u64> // v3 W4-LORDS: spawns a named Horde Lord as a brute boss at `at`, scaled by `strength`
BossRuntime::despawn_lord(&mut self, z: &mut Zombies, name: &str) // v3 W4-LORDS: removes a spawned lord boss from the world (the player left its territory).
BossRuntime::lord_alive(&self, name: &str) -> bool // v3 W4-LORDS: true while the named lord boss is out in the world.
BossRuntime::lord_slain(&self, name: &str) -> bool // v3 W4-LORDS: true when the named lord boss was spawned and its health reached 0.

rotland/src/bosses/step.rs
pub fn step(z: &mut Zombies, world: &mut WorldState, render: &RenderState, play: &mut PlaySide, combat: Option<&mut Combat>, downed: &mut DownedPlay, now: f64, player: Vec3, dt: f32,) // Runs the boss runtime for one frame: spawn or despawn per place, abilities, then deaths.

rotland/src/bow.rs
pub struct CrossbowStep { fired: bool, reload_started: bool, reload_finished: bool } // Result of updating the crossbow for one frame.
pub struct BowState { draw: f32, crossbow_loaded: bool, crossbow_reload_timer: Option<f32> } // Tracks the draw amount of a bow from 0.0 to 1.0, and crossbow loaded/reload state.
BowState::new() -> Self
BowState::update(&mut self, dt: f32, fire_held: bool, draw_time: f32) -> Option<f32> // Advances the bow draw while fire is held, or releases the arrow when released.
BowState::update_crossbow(&mut self, dt: f32, fire_pressed: bool, reload_pressed: bool, has_ammo_in_bag: bool, reload_time: f32,) -> CrossbowStep // Updates crossbow firing (instant when loaded, no draw) and 2.0 s reload state.
BowState::is_crossbow_reloading(&self) -> bool // True while the crossbow is actively reloading.
BowState::cancel(&mut self) // Cancels the bow draw and any in-progress crossbow reload (e.g. on weapon switch or death).
BowState::aim_fov(base_fov: f32, draw: f32, aim_target_fov: f32) -> f32 // Computes the camera FOV narrowing while drawing the bow (slight zoom like aiming).

rotland/src/breach_play.rs
pub struct BreachPlay { cfg: Option<BreachConfig>, job: Option<BoardingJob>, sim_seconds: f32, broken: Vec<(String, f32)>, scene_pushers: Option<usize> } // Breaching state kept in the play side.
BreachPlay::load() -> Self // Loads `data/breaching.json`. A broken file logs a warning and turns breaching off.
BreachPlay::clear_job(&mut self) // Forgets the boarding job (player died, changed scene, or loaded a save).

rotland/src/breach_view.rs
pub fn draw_object_health(ctx: &egui::Context, base: &BaseState, build: &BuildConfig, cfg: Option<&BreachConfig>, player: Vec3,) // Draws the object-health list in the top-left corner of the screen.

rotland/src/bubbles.rs
pub const MAX_BUBBLE_WIDTH: f32 // Maximum bubble width in screen points, matching Godot CampChatBubble.cs Width = 360f.
pub const BUBBLE_FONT_SIZE: f32 // Default font size for speech bubble text.
pub const BUBBLE_PADDING: egui::Vec2 // Padding inside the bubble frame.
pub const BUBBLE_Y_OFFSET: f32 // Offset above the projected world point in screen space.
pub fn world_to_screen(world_pos: Vec3, view_proj: Mat4, screen: (f32, f32)) -> Option<Pos2> // Projects a 3D world position to 2D screen coordinates using the camera's view-projection matrix.
pub fn draw_bubbles(ctx: &egui::Context, view_proj: Mat4, screen: (f32, f32), bubbles: &[(Vec3, &str, f32)],) // Draws floating speech bubbles above 3D world points (Godot: CampChatBubble.cs).

rotland/src/bug_snapshot/events.rs
pub struct TimedLines { cap: usize, lines: Mutex<VecDeque<(Instant, String)>> } // Lines with the moment they were printed, oldest first.
TimedLines::new(cap: usize) -> Self
TimedLines::push_at(&self, at: Instant, line: String) // Adds a line printed at `at`; the oldest lines go once `cap` is reached.
TimedLines::recent(&self, now: Instant, window: Duration) -> Vec<String> // The lines printed in the last `window` before `now`, oldest first.
pub fn recent_since(lines: &[(Instant, String)], now: Instant, window: Duration) -> Vec<String> // Pure filter: the lines at most `window` old at `now`, in the same order.
pub fn init(cap: usize) // Sets up the global ring (called once by `main`, before the logger prints).
pub fn push(line: String) // Records a printed line. Does nothing before `init`.
pub fn recent_now(window: Duration) -> Vec<String> // The lines of the last `window` (empty before `init`).

rotland/src/bug_snapshot/folder.rs
pub struct SnapshotState { taken_at_unix: u64, scene: String, fps: f32, position: [f32; 3], yaw_deg: f32, hour: f32, sim_seconds: f32, active_slot: u8, event_seconds: f32, note: String } // The game state written to `state.json`.
pub fn snapshot_folder_name(unix_secs: u64) -> String // The name of a snapshot folder for a Unix time (UTC), the same form as the crash folders.
pub fn create_snapshot_folder(save_dir: &Path, folder: &str) -> std::io::Result<PathBuf> // Creates `<save_dir>/snapshots/<name>` (adding `-2`, `-3`... when the name is taken).
pub fn create_snapshot_folder_in(base: &Path, folder: &str) -> std::io::Result<PathBuf> // Creates `<base>/<name>` (adding `-2`, `-3`... when the name is taken).
pub fn newest_snapshot(save_dir: &Path) -> Option<PathBuf> // The newest snapshot folder in `<save_dir>/snapshots` (names sort by time), if any.
pub fn summary_line(position: [f32 // One line for `summary.txt` (v3.1 T1): where the player stood and how the game was doing.
pub fn count_errors(events: &[String]) -> usize // How many of the log lines are errors (the logger prints `HH:MM:SS ERROR target: msg`).
pub fn write_summary(dir: &Path, line: &str) -> std::io::Result<()> // Writes `summary.txt` (one line) into `dir`.
pub fn write_text_files(dir: &Path, state: &SnapshotState, events: &[String]) -> std::io::Result<()> // Writes `state.json` and `events.txt` into `dir`.

rotland/src/bug_snapshot/mod.rs
pub mod events
pub mod folder
pub mod note
pub const KEY_LABEL: &str // The key that takes a snapshot (shown in the F1 panel).
pub struct SnapshotConfig { events_seconds: f32, max_event_lines: usize } // Numbers from `data/bug_snapshot.json`.
SnapshotConfig::load() -> Self // Reads `data/bug_snapshot.json`. A broken file falls back to the built-in values and logs why.
pub fn write_snapshot(save_dir: &std::path::Path, state: &SnapshotState, events: &[String], save_copy: Option<PathBuf>,) -> std::io::Result<PathBuf> // Writes one snapshot folder under `save_dir` and returns it. `save_copy` is copied in as `save.json`.

rotland/src/bug_snapshot/note.rs
pub fn open(dir: PathBuf) // Opens the box for the snapshot folder `dir`.
pub fn is_open() -> bool // True while the box is open (the game ignores its input then).
pub fn draw(ctx: &egui::Context) -> Option<String> // Draws the box and saves or closes it. Returns the toast text when the box closed with a save.

rotland/src/build_mode/breach_render.rs
pub fn push_breach_planks(base: &BaseState, build: &BuildConfig, cfg: &BreachConfig, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, out: &mut Vec<Placed>,) // Adds the planks of every breakable base part to `out`: one flat board per board layer, and above

rotland/src/build_mode/colliders.rs
pub fn sync_colliders(state: &mut BuildModeState, physics: &mut PhysicsWorld, pack: &pack::ModelPack,) // Synchronizes physics colliders for all placed base parts with the physics world.
pub fn door_leaf_hull_points() -> Vec<[f32 // Box hull points spanning the closed door leaf inside `base_wall_door` (`X: -0.46..0.46, Y: 0..2.15`).

rotland/src/build_mode/logic.rs
pub fn aim_floor(hit_y: Option<f32>, ground_y: f32, floor_height: f32) -> u32 // Floor index for the aimed point. Only a real hit above the ground counts; a miss is floor 0.
pub fn update_raycast(state: &mut BuildModeState, camera: &Camera, physics: &PhysicsWorld,) // Updates the ghost preview snap position and validation for the current frame.
pub fn try_place(state: &mut BuildModeState, inventory: Option<&mut Inventory>) -> bool // Attempts to place the currently selected building part, deducting cost from inventory.
pub fn try_remove(state: &mut BuildModeState, inventory: Option<&mut Inventory>) -> bool // Attempts to remove the aimed building part, refunding materials back to inventory.
pub fn try_toggle_door(state: &mut BuildModeState) -> bool // Attempts to toggle the door of the aimed building part.
pub fn try_upgrade(state: &mut BuildModeState, inventory: Option<&mut Inventory>) -> bool // Attempts to upgrade the aimed building part to the next material tier,

rotland/src/build_mode/mod.rs

rotland/src/build_mode/render.rs
pub fn render_placed_and_ghost(state: &mut BuildModeState, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, placed_out: &mut Vec<Placed>, physics: &mut PhysicsWorld, breach: Option<&BreachConfig>,) // Gathers all placed building parts and the ghost preview instance into the render list,

rotland/src/build_mode/state.rs
pub struct BuildModeState { active: bool, selected_index: usize, rotation: u8, base: BaseState, config: BuildConfig, current_placement: Option<Placement>, last_error: Option<Invalid>, aimed_part_id: Option<u32>, part_colliders: HashMap<u32, ColliderHandle>, door_leaf_colliders: HashMap<u32, ColliderHandle>, build_test_initialized: bool, save_loaded: bool, toast: Option<String>, new_dock: Option<(glam::Vec3, f32)>, removed_dock: Option<glam::Vec3>, ctl_place_frames: u32 } // In-memory state of build mode, containing part selection, rotation, and player's base parts.
BuildModeState::new() -> Self // Creates a new BuildModeState, loading the default configuration from data/build_parts.json.
BuildModeState::reset(&mut self) // Resets the build mode state (e.g. on new game or load).
BuildModeState::to_save(&self) -> save::BaseSaveData // Serializes placed base parts to save format.
BuildModeState::load_from_save(&mut self, save_data: &save::BaseSaveData) // Loads placed base parts from save format.
BuildModeState::check_build_test_flag(&mut self, inventory: Option<&mut game::Inventory>) // Checks the `--build-test` command-line argument:
BuildModeState::request_ctl_place(&mut self, part: &str) -> bool // rotctl `build <part>`: selects the part and asks for one free placement at the aimed spot.
BuildModeState::ctl_place_ready(&mut self) -> bool // True on a frame when a rotctl placement can happen (valid aim); counts the request down.
BuildModeState::clear_ctl_place(&mut self) // Ends a rotctl placement request (done or given up).
BuildModeState::toggle(&mut self) -> bool // Toggles build mode on or off.
BuildModeState::set_active(&mut self, active: bool) // Sets whether build mode is active.
BuildModeState::selected_part(&self) -> &'static str // Returns the currently selected part ID.
BuildModeState::cycle_next(&mut self) // Cycles to the next available building part.
BuildModeState::cycle_prev(&mut self) // Cycles to the previous available building part.
BuildModeState::select_slot(&mut self, slot: usize) // Selects a specific slot index (e.g. from number keys 1..9).
BuildModeState::rotate_90(&mut self) // Rotates the active build part by 90 degrees clockwise (0..4).

rotland/src/build_mode/types.rs
pub const PARTS_ORDER: &[&str] // Ordered list of placeable part IDs: the base parts of `data/build_parts.json`, then the traps.
pub fn part_model_name(part_id: &str) -> String // Returns the pack model name for a building part (e.g. "floor" -> "base_floor").
pub fn part_display_name(part_id: &str) -> String // Human-readable display name for the part.

rotland/src/build_mode/ui.rs
pub fn draw_build_mode_ui(ctx: &egui::Context, state: &BuildModeState, inventory: Option<&Inventory>, camera: &Camera,) // Draws the build mode egui UI: part picker, costs, status panel, and projected ghost tint overlay.

rotland/src/bullet_holes/mod.rs
pub struct HoleFx { holes: BulletHoles, lift_m: f32, radius_m: f32, renderer: HoleRenderer } // The hole pool plus its renderer.
HoleFx::new() -> Self // Loads `data/impact_marks.json`; a broken file panics at start, like the other data files.
HoleFx::push_impacts(&mut self, impacts: &[ShotImpact]) // Adds a hole for every shot that hit the world this frame.
HoleFx::clear(&mut self) // Removes every hole (a new world starts clean, R86).
HoleFx::tick(&mut self, dt: f32) // Ages the holes by `dt` seconds.
HoleFx::visible_count(&self) -> usize // Holes still on screen (for stats and tests).
HoleFx::batch<'a>(&'a mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'a>> // The batch for this frame's visible holes, or None when there are none.

rotland/src/bullet_holes/render.rs
pub struct HoleRenderer { mesh: Option<GpuMesh> } // Owns the shared hole disc mesh.
HoleRenderer::new() -> Self
HoleRenderer::build_batch<'a>(&'a mut self, device: &wgpu::Device, holes: impl Iterator<Item = (BulletHole, f32)>, lift_m: f32, radius_m: f32,) -> Option<SkinnedBatch<'a>> // One batch of instances for the visible holes (scaled by their fade), or None when empty.
pub fn disc_vertices() -> Vec<PackVertex> // A flat dark disc on the XZ plane, counter-clockwise seen from +Y (triangle fan of `DISC_SIDES`).

rotland/src/bunker/build.rs
pub fn build_blocks(cfg: &BunkerConfig, layout: &BunkerLayout, site: BunkerSite) -> Vec<BunkerBlock> // One block per space of the layout, in world metres.

rotland/src/bunker/draw.rs
BunkerWorld::draw_items(&self, info: &BunkerFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> // Draw items for the blocks drawn this frame (plain vertex colours, lit by the bunker lamps).
pub fn to_vertices(m: &BunkerBlockMesh) -> Vec<ColorVertex> // Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal

rotland/src/bunker/inside.rs
BunkerWorld::view_state(&self, camera: Vec3) -> BunkerView // Where the camera is in the bunker.
BunkerWorld::zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) // Bunker zombie activation: whether `at` (the player) is in inside mode and the graph hops from
BunkerWorld::frame_info(&self, camera: Vec3, time: f32) -> BunkerFrameInfo // The frame's bunker answer: inside mode, visible blocks, lamps and dark numbers. Flickering
BunkerWorld::note_frame(&mut self, info: &BunkerFrameInfo, player: Vec3) // Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.
BunkerWorld::frame(&self) -> &BunkerStats // The last frame's bunker stats.

rotland/src/bunker/lamps.rs
pub struct BunkerLamp { light: SpotLight, flicker: bool } // One lamp in the world, and whether it blinks.
pub fn world_lamps(cfg: &BunkerConfig, site: &BunkerSite, settings: &InsideLampSettings) -> Vec<BunkerLamp> // Every bunker lamp in world metres, in data order.
pub fn nearest(lamps: &[BunkerLamp], at: Vec3, count: usize, time: f32) -> Vec<SpotLight> // The `count` lamps nearest to `at` (ties keep their order), nearest first, with flickering lamps

rotland/src/bunker/mod.rs
pub mod zombies
pub struct BunkerGame { draw_range_m: f32, solid_range_m: f32, solid_off_extra_m: f32, uploads_per_frame: usize, entrance_spot_m: f32, hall_space: String, hall_facing: [f32; 3], floor_ray_m: f32, outside_parts: Vec<String>, visible_hops: usize, inside_sdf_m: f32, actor_keep_m: f32, dynamic_lamps: usize } // The `game` block of data/bunker.json: draw and solid ranges, upload rate and spot numbers.
BunkerGame::load() -> Result<Self, String> // Reads the `game` block of data/bunker.json.
pub struct BunkerBlock { bounds: (Vec3, Vec3), parts: Vec<usize>, render: Option<BunkerBlockMesh>, gpu: Option<GpuMesh>, collider_pos: Vec<[f32; 3]>, collider_tris: Vec<[u32; 3]>, handle: Option<ColliderHandle> } // One concrete block: its world box, the render mesh until it is uploaded, the GPU mesh, and the
pub struct BunkerWorld { game: BunkerGame, inside: crate::inside_world::InsideWorld, cfg: BunkerConfig, layout: Arc<BunkerLayout>, site: BunkerSite, blocks: Vec<BunkerBlock>, lamps: Vec<lamps::BunkerLamp>, dark: Option<Arc<crate::light_underground::SubwayDarkConfig>>, props: props::BunkerProps, frame: BunkerStats, loot: Vec<LootSpot> } // The bunker of this world: its layout, blocks, lamps, furniture and game numbers.
BunkerWorld::start(world_gen: &WorldGenerator) -> Option<Self> // Builds this world's bunker. None when the world has no bunker or its data cannot be read.
BunkerWorld::blocks(&self) -> &[BunkerBlock] // The finished blocks (for tests and checks).
BunkerWorld::game(&self) -> &BunkerGame // The game numbers in use.
BunkerWorld::inside(&self) -> &crate::inside_world::InsideWorld // The bunker's inside world (entry #3 of data/inside_worlds.json).
BunkerWorld::layout(&self) -> &BunkerLayout // The layout graph.
BunkerWorld::site(&self) -> BunkerSite // Where the hatch stands in the world.
BunkerWorld::local_to_world(&self, local: Vec3) -> Vec3 // Bunker-local metres to world metres.
BunkerWorld::near_crates(&self, at: Vec3, reach: f32) -> Vec<LootSpot> // Loot containers within `reach` of the player (for the crate interaction).
BunkerWorld::pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) // Takes in the finished blocks: uploads the nearest ones and updates the colliders near the
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 // Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.

rotland/src/bunker/props.rs
pub struct BunkerProps { props: Vec<Furniture>, ready: bool } // The whole bunker's furniture, built once from the data prop list.
BunkerProps::build(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, cfg: &BunkerConfig, site: &BunkerSite, layout: &world::bunker::BunkerLayout,) // Turns the data list into world props once: the model of each from the pack, its colliders
BunkerProps::visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a // The props drawn this frame: every one inside the bunker, outside only those of the parts
BunkerProps::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool // Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
BunkerWorld::ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary) // Builds the furniture once (the first frame the pack and the library are ready).
BunkerWorld::visible_props<'a>(&'a self, info: &BunkerFrameInfo) -> impl Iterator<Item = &'a Placed> + 'a // The furniture drawn this frame (all of it inside the bunker, the outside parts outside).

rotland/src/bunker/solid.rs
pub enum SolidAction { Add, Remove, Keep } // What to do with a block's collider this frame.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction // Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
BunkerWorld::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) // Adds and removes the block and furniture colliders around `player` (one broad-phase refresh
BunkerWorld::floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> // The floor under `at` (the first solid surface straight down, within `floorRayM`), or None.

rotland/src/bunker/spot.rs
pub enum BunkerSpot { Hatch, Hall } // A spot in the bunker's picture set. Parsed from `--bunker=`.
BunkerSpot::parse(raw: &str) -> Option<Self>
pub struct BunkerSpotPose { xz: Vec2, yaw: f32, probe: Option<Vec3> } // Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
BunkerWorld::spot_pose(&self, spot: BunkerSpot) -> Option<BunkerSpotPose> // The pose of a spot in the world.
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 // The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).

rotland/src/bunker/zombies.rs
pub const BUNKER_ZOMBIES_SAVE_ID: &str // Extra-systems save id for the bunker zombie dead map.
pub struct BunkerSpawnPoint { id: String, part: usize, local: Vec3, kind: String } // One spawn point in world terms: stable id, layout part, place and zombie kind.
pub struct BunkerZombieRuntime { points: Vec<BunkerSpawnPoint>, max_awake: u32, respawn_days: u32, site: BunkerSite, spawned: HashMap<String, u64>, dead: HashMap<String, u32> } // The bunker's zombie runtime: spawn points, the live point->zombie map and killed days.
BunkerZombieRuntime::to_save(&self) -> serde_json::Value // Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
BunkerZombieRuntime::load_save(&mut self, value: &serde_json::Value) // Restores the dead map from [`Self::to_save`]. Missing or malformed entries are skipped.
pub fn build(world_gen: &WorldGenerator) -> Option<BunkerZombieRuntime> // Builds the runtime for a world generator. None when the world has no bunker or its data is bad.
pub fn step(z: &mut Zombies, world: &mut WorldState, play: &mut PlaySide, player: Vec3) // Per-frame hook called from the POI/subway zombie step. Lazily builds the runtime on first use.

rotland/src/camp.rs
pub mod guild_play
pub mod camp_upgrade_view
pub struct Camp { economy: EconomyConfigData, wallet: Wallet, bank: Bank, trader: TraderStock, gunsmith_config: game::GunsmithConfig, gunsmith: game::GunsmithStock, skills: SkillSystem, bounties: BountyManager, difficulty_config: DifficultyConfigData, difficulty: DifficultySettings, profession: game::professions::ProfessionState, recipes: RecipeRegistry, crafting: CraftingSystem, farm: FarmManager, campfires: game::CampfireManager, workstations: game::workstations::WorkstationManager, settlements: game::SettlementWatcher, upgrades: CampUpgradeState, upgrades_config: CampUpgradesConfig, upgrade_view: CampUpgradeView, nights: game::camp_nights::CampNights, guild: GuildPlay, player_at: Vec3, distress: game::distress::DistressState, distress_config: game::distress::DistressConfig, factions: game::factions::FactionState, factions_config: game::factions::FactionsConfig, living: game::LivingWorld, living_cfg: game::LivingConfig, threat_cfg: game::ThreatConfig, living_note: Option<String> }
Camp::new(seed: i32, items: Arc<ItemRegistry>) -> Result<Self, String>
Camp::tick(&mut self, day: i32, hour: f32) -> bool // Once a frame: the trader restocks and the bounty board refreshes on new days.
Camp::accept_distress(&mut self, id: &str) -> String // Accepts a Radio Distress call from the Job Board. Returns the status line.
Camp::abandon_distress(&mut self, id: &str) -> String // Drops an accepted Radio Distress call. Returns the status line.
Camp::on_zombie_killed(&mut self, kind: &str, night: bool, in_city: bool) // A zombie of this type died by the player's hand.
Camp::award_combat_kill_xp(&mut self, base_xp: f32, headshot: bool) // Awards Combat XP for a zombie kill using `combat_xp_for_kill`.
Camp::on_death(&mut self, bag: &mut Inventory, seed: u64) -> String // The death penalty (Godot DeathPenalty): the wallet empties and the backpack follows the

rotland/src/camp/actions.rs
Camp::apply(&mut self, action: CampAction, bag: &mut Inventory, items: &ItemRegistry, dead: bool) -> Option<String> // Applies a button press from a camp screen. Returns a line for the screen's status bar.
Camp::craft_tick(&mut self, dt: f32, bag: &mut Inventory, dead: bool, journal: &mut game::journal::Journal) -> Option<String> // A running craft moves on; finished crafts give their items and skill XP. Returns a toast.
Camp::workstation_interact(&mut self, player: Vec3, facing: Vec3, bag: &mut Inventory, pressed: bool,) -> Option<(String, Option<String>)> // What E does at a placed workstation (V10-W3 B5): collect ready goods or start a recipe.
Camp::bed_in_front(&self, player: Vec3, facing: Vec3) -> Option<String> // The bed in front of the player within reach, if any (Godot aims a ray at the bed's collider).
Camp::bed_takes_press(&self, player: Vec3, facing: Vec3, bag: &Inventory) -> bool // True when the bed in front has an action for E now (an empty prompt means E falls through to other targets).
Camp::farm_interact(&mut self, player: Vec3, facing: Vec3, bag: &mut Inventory, pressed: bool, ground: impl Fn(Vec3) -> Option<(Vec3, Vec3)>,) -> Option<(String, Option<String>)> // What E does for farming this frame: use the bed in front, or till the ground in front with a hoe

rotland/src/camp/nights.rs
Camp::repair_walls_from_bag(&mut self, bag: &mut Inventory) -> Option<(f32, Vec<(String, u32)>)> // Repairs camp walls using wood and scrap metal from `bag`.
Camp::night_look(&self) -> world::CampNightLook // Current visual wall state and siege-warning red smoke flag for the camp.

rotland/src/camp/persist.rs
Camp::save_into(&self, sys: &mut save::Systems) // Writes every camp system under its Godot save id.
Camp::load_from(&mut self, sys: &save::Systems) -> Vec<String> // Reads back whatever a save has (Godot saves have all of them).

rotland/src/camp/upgrades.rs
Camp::effects(&self) -> CampEffects
Camp::tick_upgrades(&mut self, game_hours: f32) -> Option<(UpgradeLine, u8)>
Camp::levels(&self) -> world::CampLevels
Camp::upgrade_name(&self, line: UpgradeLine, level: u8) -> String
Camp::upgrades_to_save(&self) -> save::CampUpgradesSaveData
Camp::load_upgrades_from_save(&mut self, data: &save::CampUpgradesSaveData)
Camp::upgrades_view(&self, bag: &Inventory, items: &ItemRegistry) -> Option<crate::camp_ui::CampUpgradesView>

rotland/src/camp_jobs_play.rs
pub fn update(play: &mut PlaySide, actors: &mut ActorsState) // Pays one game hour of camp jobs into the camp bank and the camp walls.
pub fn view(actors: &ActorsState) -> Option<CampJobsView> // The Workers panel snapshot from the camp director, or `None` before a camp exists.
pub fn apply(worker: &str, job: Option<&str>, actors: &mut ActorsState) -> Option<String> // Gives or clears a camp member's job; returns the line for the panel status bar.
pub fn farm_boost(actors: &ActorsState) -> f32 // Crop growth multiplier from the camp farmers (1.0 with no camp or no farmers).
pub fn to_save(actors: &ActorsState) -> Option<serde_json::Value> // The camp jobs as a save value, or `None` before a camp exists.

rotland/src/camp_morale_play.rs
pub fn update(dt: f32, play: &mut PlaySide, actors: &mut ActorsState) // Runs once per frame while a camp exists.

rotland/src/camp_night_view.rs
pub fn panel_edge(danger: bool) -> Color32 // Returns the panel edge/accent colour (`DANGER` when in danger, else `ACCENT`).
pub fn bar_fraction(f: Option<f32>) -> Option<f32> // Sanitizes an optional wall fraction: `None` stays `None`, `NaN` becomes `Some(0.0)`, else clamped `0..=1`.
pub fn panel_top_right_offset(scale: f32) -> egui::Vec2 // Panel anchor offset from the top-right corner: right margin and top (both scaled).
pub fn draw_camp_night_panel(ctx: &egui::Context, text: &str, wall_fraction: Option<f32>, danger: bool, hint: Option<&str>,) -> Option<f32> // Draws the camp-night panel top right, under the clock. Draws nothing when `text` is empty.

rotland/src/camp_npcs.rs
pub struct CampNpcs { director: CampLifeDirector, aim: HashMap<String, f32>, looks: Vec<Look>, look_index: HashMap<String, usize>, clocks: HashMap<String, (String, f32)>, rooftop: Vec<RooftopFigure> }
CampNpcs::new(device: &wgpu::Device, pack: &pack::ModelPack, director: CampLifeDirector, rooftop: Vec<RooftopFigure>,) -> Self
CampNpcs::update(&mut self, dt: f32, hour: f32, player: Option<Vec3>) // Runs the camp's routine and advances every person's animation clock.
CampNpcs::update_with_nav(&mut self, dt: f32, hour: f32, player: Option<Vec3>, nav: Option<&dyn game::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) // Runs the camp's routine with optional navmesh pathing when residents encounter walls or doors.
CampNpcs::pose(&self, player: Option<Vec3>, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every person's skin matrices to `bones` and returns one batch per model.
CampNpcs::facing(&self, player: Vec3, facing: Vec3) -> Option<(String, String, String)> // The person or board the player faces within reach: (id, role, prompt).

rotland/src/camp_upgrade_view.rs

rotland/src/camp_upgrade_view/cli_levels.rs
pub fn parse_camp_levels(s: &str) -> Option<CampLevels> // Parses `--camp-levels=W,G,K,T` (or `W,G,K,T,S`) into `CampLevels`.
pub fn set_override_levels(levels: Option<CampLevels>) // Sets the CLI override levels in-memory.
pub fn override_levels() -> Option<CampLevels> // Returns the active override levels: the in-memory override, else the scene's `camp_levels`.

rotland/src/camp_upgrade_view/view.rs
pub struct CampUpgradeView { current_levels: Option<CampLevels>, current_look: Option<CampNightLook>, props: Vec<PropInstance>, placed: Vec<Placed>, colliders: Vec<ColliderHandle>, layout: Option<CampLayoutConfigData>, settlement: Option<SettlementConfigData>, glow: Option<GpuMesh> } // Holds the current prop list and placed instances for the camp upgrade levels.
CampUpgradeView::new() -> Self
CampUpgradeView::guard_inputs(&mut self) -> Option<(&CampLayoutConfigData, &SettlementConfigData)> // Layout and settlement data, loaded on first use and reused after that.
CampUpgradeView::layout_ref(&self) -> Option<&CampLayoutConfigData> // The cached layout, once `guard_inputs` has loaded it.
CampUpgradeView::floodlight_glow(&self) -> Option<&GpuMesh> // The floodlight lens mesh, once an update has built it.
CampUpgradeView::props(&self) -> &[PropInstance]
CampUpgradeView::current_levels(&self) -> Option<CampLevels>
CampUpgradeView::placed(&self) -> &[Placed]
CampUpgradeView::colliders(&self) -> &[ColliderHandle]
CampUpgradeView::sync_props(&mut self, site: &SettlementSite, levels: CampLevels) -> bool // Pure prop synchronization: rebuilds prop list only if levels changed.
CampUpgradeView::sync_props_night(&mut self, site: &SettlementSite, levels: CampLevels, look: CampNightLook,) -> bool // Pure prop synchronization with camp-night wall look and red smoke.
CampUpgradeView::sync_colliders(&mut self, physics: &mut PhysicsWorld, shapes_for_model: impl Fn(&str) -> Vec<Vec<[f32 // Synchronizes physics colliders using a shape lookup function.
CampUpgradeView::clear_colliders(&mut self, physics: &mut PhysicsWorld) // Clears any physics colliders currently registered.
CampUpgradeView::update(&mut self, device: &wgpu::Device, pack: &ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld, site: &SettlementSite, levels: CampLevels, look: CampNightLook,) -> bool // Updates prop list, colliders, and visual placed instances when levels or night look change.

rotland/src/campfire_mesh.rs
pub struct CampfireMeshes { base: GpuMesh, flame: GpuMesh }
CampfireMeshes::new(device: &wgpu::Device) -> Self

rotland/src/car_lights.rs
pub const HEADLIGHT_RANGE: f32 // Headlight range in metres (off-road night visibility; upgraded from CarLights.cs Range = 25f).
pub const HEADLIGHT_CONE_DEG: f32 // Headlight cone half-angle in degrees (upgraded from CarLights.cs ConeDegrees = 30f).
pub const HEADLIGHT_ENERGY: f32 // Headlight light energy / brightness (upgraded from CarLights.cs Energy = 2.5f).
pub const HEADLIGHT_COLOR: Vec3 // Warm white light colour (sRGB) for vehicle headlights.
pub const DEFAULT_HEADLIGHT_L: Vec3 // Default contract position for headlight_L on hatchback model (docs/VEHICLE_CONTRACT.md).
pub const DEFAULT_HEADLIGHT_R: Vec3 // Default contract position for headlight_R on hatchback model (docs/VEHICLE_CONTRACT.md).
pub fn headlight_spots(world: Mat4, left_marker: Vec3, right_marker: Vec3, lights_on: bool, _cfg: &VehicleConfigData,) -> [Option<SpotLight> // Computes the left and right spot lights for car headlights in world space.

rotland/src/car_solid.rs
pub fn default_car_box() -> Vec<[f32 // Model-space box collider vertices for a car when models.pack is not available.
pub struct ParkedCarSolids { colliders: Vec<Vec<[f32; 3]>>, entries: HashMap<String, CarSolidEntry> } // Manages static box colliders for parked (non-driven) cars in the PhysicsWorld.
ParkedCarSolids::new() -> Self // Creates a new manager with the default car box collider shape.
ParkedCarSolids::with_colliders(colliders: Vec<Vec<[f32 // Creates a new manager with custom convex collider shapes.
ParkedCarSolids::from_pack(pack: &pack::ModelPack) -> Self // Creates a manager by reading the collider shapes from the model pack
ParkedCarSolids::sync(&mut self, physics: &mut PhysicsWorld, cars: &[(String, Mat4, bool)]) // Synchronizes static colliders with the current cars list.
ParkedCarSolids::count(&self) -> usize // Returns the number of currently active parked car colliders.
ParkedCarSolids::contains(&self, id: &str) -> bool // True if a parked collider is active for the car with `id`.
ParkedCarSolids::positions_iter(&self) -> impl Iterator<Item = (&str, Vec3, f32)> + '_ // Iterates `(id, position, yaw)` of active parked car colliders for nav tile invalidation.

rotland/src/car_visuals.rs

rotland/src/car_visuals/markers.rs
pub enum SmokeKind { Light, Dark, Ember } // Smoke kinds, kept in one list so the draw pass stays order-stable (light, dark, ember).
pub struct CarMarkers { trunk: Vec3, headlight_l: Vec3, headlight_r: Vec3, taillight_l: Vec3, taillight_r: Vec3, lightbar: Vec3, exhaust: Vec3, hood_smoke: Vec3, door_hinge_l: Vec3, tailgate_hinge: Vec3 } // Local-space markers of the car (Godot coordinates), taken from the body
CarMarkers::from_pack(pack: &pack::ModelPack) -> Self // Reads the markers from the red (or blue) hatchback body model in the pack,

rotland/src/car_visuals/mesh.rs
pub struct CarEmissiveMeshes { headlights: GpuMesh, taillights: GpuMesh, brakelights: GpuMesh, reverselights: GpuMesh, smoke_light: GpuMesh, smoke_dark: GpuMesh, ember: GpuMesh } // Emissive meshes for the car's lamps and the smoke/ember effect, built once at start.
CarEmissiveMeshes::new(device: &wgpu::Device, markers: &CarMarkers) -> Self

rotland/src/car_visuals/smoke.rs
pub struct CarSmokeSystem { puffs: Vec<Puff>, emit: std::collections::HashMap<String, EmitAcc>, rng: Rng } // Pooled exhaust and damage smoke for all cars (capped, no per-frame allocation growth).
CarSmokeSystem::clear(&mut self)
CarSmokeSystem::is_active(&self) -> bool
CarSmokeSystem::update(&mut self, dt: f32, cars: &[game::CarDrawState], markers: &CarMarkers)
CarSmokeSystem::instances(&self) -> (Vec<SkinInstance>, Vec<SkinInstance>, Vec<SkinInstance>) // Instances for the three smoke/ember meshes (bone 0), grouped light / dark / ember.

rotland/src/carts/interact.rs
pub fn interact(input: &Input, dt: f32, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState,) // Steps the cart prompt and its E press.

rotland/src/carts/mod.rs

rotland/src/carts/play.rs
pub struct CartPlay { cfg: CartConfig, carts: Carts, hold: HoldKey, hold_id: Option<String>, solids: CartSolids } // The carts in the running game.
CartPlay::new(saved: Option<&Value>, spawn: Vec3, ground: &dyn Fn(f32, f32) -> f32) -> Self // Builds the carts: loaded from `data/carts.json`, placed beside `spawn` on a new game, or
CartPlay::config(&self) -> &CartConfig
CartPlay::carts(&self) -> &Carts
CartPlay::carts_mut(&mut self) -> &mut Carts
CartPlay::to_save(&self) -> Value // The save value stored under `carts`.
CartPlay::walk_mul(&self) -> Option<f32> // The walk speed multiplier while the hand cart is pulled, or `None`.
CartPlay::follow(&mut self, dt: f32, player: Option<(Vec2, f32)>, cars: Option<&game::Cars>, ground: &dyn Fn(f32, f32) -> f32,) // One frame of following: the grabbed hand cart trails the player, a hitched trailer trails
CartPlay::hand_goals(&self, pos: Vec3, yaw: f32) -> Option<humanoid::hand_goals::HandGoals> // Where the player's hands go while pulling the hand cart (Issue 014): the two grips, in the
CartPlay::sync_solids(&mut self, physics: &mut physics::PhysicsWorld) // Keeps each cart's solid box in the physics world where the cart is.
CartPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The drawn cart models this frame.
CartPlay::step_hold(&mut self, id: &str, held: bool, dt: f32, seconds: f32) -> HoldEvent // Steps the E hold of the cart in reach (tap = grab/hitch, hold = storage).
CartPlay::reset_hold(&mut self) // Forgets a half-done E press.

rotland/src/carts/solid.rs
pub const CART_TAG: u128 // Collider tag of every cart box. The cart's own ground ray skips it: otherwise the box top is
pub fn ground_without_carts(physics: &PhysicsWorld, x: f32, z: f32) -> Option<f32> // The ground under (x, z) with the cart boxes ignored (None = no ground hit).
pub struct CartSolids { hand: Vec<Vec<[f32; 3]>>, trailer: Vec<Vec<[f32; 3]>>, entries: HashMap<String, SolidEntry> } // The static cart colliders in the physics world, by cart id.
CartSolids::sync(&mut self, physics: &mut PhysicsWorld, carts: &[Cart]) // Adds, moves or removes the cart boxes so they match `carts`.

rotland/src/carts/step.rs
pub fn step(dt: f32, world: &mut WorldState, actors: &mut ActorsState) // Steps the cart follow for this frame.

rotland/src/character_lod.rs
pub struct CharacterLodConfig { character_lod1_m: f32, character_lod2_m: f32, shadow_lod: u8, character_shadow_max_m: f32 } // The character settings of `data/mesh_lod.json`.
CharacterLodConfig::scaled(&self, scale: f32) -> CharacterLodConfig // The same settings with every distance multiplied by `scale` (V22-T3). Scaling the distances
pub fn config() -> &'static CharacterLodConfig // The settings from `data/mesh_lod.json`, read once.
pub fn lod_for_distance(dist: f32, cfg: &CharacterLodConfig) -> u8 // The level for a character at `dist` metres: 0 near, 1 mid, 2 far.
pub fn casts_shadow(dist: f32, cfg: &CharacterLodConfig) -> bool // Whether a character at `dist` metres still casts a shadow.
pub fn group_by_lod<T>(items: impl IntoIterator<Item = (T, f32)>, cfg: &CharacterLodConfig) -> [Vec<T> // Puts each item into the bucket of its level. Item `i` is `(value, distance to camera)`.
pub fn instance_distance(inst: &SkinInstance, camera: Vec3) -> f32 // The distance of a skinned instance from the camera (its model matrix holds the world position).
pub fn split_by_lod<'a>(batch: SkinnedBatch<'a>, camera: Vec3, cfg: &CharacterLodConfig) -> Vec<SkinnedBatch<'a>> // Splits a batch into one batch per level, each with its level set. Empty levels are dropped.
pub fn shadow_batch<'a>(batch: &SkinnedBatch<'a>, camera: Vec3, cfg: &CharacterLodConfig) -> Option<SkinnedBatch<'a>> // The shadow batch of a character batch: only the instances close enough to cast a shadow, at

rotland/src/claims/interact.rs
ClaimsPlay::interact_tick(&mut self, dt: f32, player: Vec3, pressed: bool, shift: bool, boards: BoardRules, inventory: &mut Inventory, hotbar: &mut Hotbar,) -> Option<ClaimPrompt> // Shows the nearest safehouse prompt and handles E (or Shift+E for boards).

rotland/src/claims/mod.rs
pub enum ClaimEffect { Slept, OpenStorage } // What an interaction at a claim asks the frame to do besides the prompt.
pub struct ClaimPrompt { text: String, distance: f32, effect: Option<ClaimEffect>, consumed: bool } // One frame's claim prompt.
pub struct ClaimsPlay { cfg: Option<ClaimsConfig>, state: Claims, job: Option<BoardingJob>, pending_save: bool } // Claim state kept in the play state.
ClaimsPlay::load() -> Self // Loads `data/claims.json`. A broken file logs a warning and turns claims off.
ClaimsPlay::config(&self) -> Option<&ClaimsConfig> // The loaded claim settings, if any.
ClaimsPlay::inside_any(&self, at: Vec3) -> bool // True when `at` lies inside a claimed safehouse.

rotland/src/claims/place.rs
ClaimsPlay::try_claim(&mut self, at: Vec3, indoors: bool, zombies_near: usize) -> String // The Claim Flag was used at `at`: claim the building, or release the claim there.

rotland/src/claims/props.rs
ClaimsPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // Placed props for every claim: a flag pole at the flag, a chest beside it and a bed.

rotland/src/claims/save.rs
pub const CLAIMS_SAVE_ID: &str // Save key of the claim list (`systems.extra`).
ClaimsPlay::to_save(&self) -> serde_json::Value // The save value of the claim list.
ClaimsPlay::save_into(&self, extra: &mut std::collections::HashMap<String, serde_json::Value>) // Writes the claim list into `systems.extra`.
ClaimsPlay::restore(&mut self, value: Option<&serde_json::Value>) // Restores the claim list (a missing key keeps an empty list, old saves load).

rotland/src/combat.rs
pub mod bow
pub mod projectiles_view
pub struct Combat { health: Health, swing: MeleeSwing, combo: game::MeleeComboState, weapon: Option<WeaponDef>, bash_weapon: Option<WeaponDef>, pending_swing_started: Option<String>, charge_held: f32, dead_for: Option<f32>, kills: u32, shots: u32, noises: Vec<Noise>, hits: u32, hit_ids: Vec<u64>, projectiles: ProjectileSim, bow: BowState }
pub struct CombatEvents { swing_started: Option<String>, swing_speed: f32, bitten: bool, died: bool, downed_now: bool, respawn: bool, swung: Option<(WeaponDef, Vec3)> } // What the game should do after a combat frame.
Combat::new(weapon_id: &str) -> Self
Combat::set_weapon(&mut self, weapon: Option<WeaponDef>) // The weapon in hand changes (hotbar). None: nothing to swing.
Combat::weapon_def(&self) -> Option<&WeaponDef> // The melee weapon in hand (first-person view model).
Combat::weapon_id(&self) -> Option<&str> // The melee weapon in hand (for its swing sound).
Combat::is_dead(&self) -> bool
Combat::swing_busy(&self) -> bool // True while a melee swing or bash is winding up.
Combat::swing_state(&self) -> SwingState // Current state of the melee / bash swing.
Combat::update(&mut self, dt: f32, attack_pressed: bool, player: &mut Player, zombies: &mut impl MeleeWorld, physics: &PhysicsWorld) -> CombatEvents // One frame: start a swing if asked, resolve hits on zombies, take bites, count down a death.
Combat::update_with_wear(&mut self, dt: f32, attack_pressed: bool, player: &mut Player, zombies: &mut impl MeleeWorld, physics: &PhysicsWorld, melee_dmg_mult: f32) -> CombatEvents // One frame with melee damage scaled by weapon condition (`melee_dmg_mult`).
Combat::set_aim_pitch(&mut self, pitch: f32) // Aims the swing up or down the target body (camera pitch in radians): down hits legs, up hits heads.
Combat::update_with_charge(&mut self, dt: f32, attack_pressed: bool, attack_held: bool, player: &mut Player, zombies: &mut impl MeleeWorld, physics: &PhysicsWorld, melee_dmg_mult: f32) -> CombatEvents // One frame with the attack button's held state: holding past the charge threshold turns
Combat::set_bleed_chance(&mut self, chance: f32) // Sets the melee bleed chance (0..1) from the equipped weapon's mods (nail wrap).
pub trait MeleeWorld // What a swing can hit (zombies alone, or zombies and animals: wildlife::Prey).
MeleeWorld::melee_targets(&self) -> Vec<game::melee::MeleeTarget>
MeleeWorld::melee_hit(&mut self, id: u64, damage: game::DamageInfo, knockback: Vec3) -> bool

rotland/src/combat_bash.rs
Combat::bash(&mut self, gun: &WeaponDef, stamina: &mut Stamina) -> bool // Swings an empty gun as a club when out of ammo (GunBash.cs).
Combat::is_bashing(&self) -> bool // True if a gun bash is active (winding up or cooling down).

rotland/src/combat_damage.rs
Combat::kill(&mut self) -> bool // Kills the player now (test option --die-at, bleed-out, or drowning). Returns true if they were alive.
Combat::take_bites(&mut self, damage: &[f32]) -> CombatEvents // Bites from this frame's zombies. Returns events (bitten / died) with instant death.
Combat::take_damage_with_downed(&mut self, damage: &[f32], downed: &mut game::Downed, now: f64, bite_when_down: bool,) -> CombatEvents // Applies damage that knocks the player down at 0 HP unless within the re-down window.

rotland/src/comfort_play.rs
pub const COMFORT_SAVE_ID: &str // Save key of the comfort state (`systems.extra`).
pub fn config() -> Option<&'static ComfortConfig> // `data/comfort.json`, read once. None (comfort off) if the file is broken; the game runs on.
pub fn update(dt: f32, library: &PropLibrary, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide,) // Once a frame: score the camp spot, tick rest and the buff, and pass the multipliers on
pub fn to_save(state: &ComfortState) -> serde_json::Value // The save value of the comfort state.
pub fn from_save(state: &mut ComfortState, value: &serde_json::Value) // Restores the comfort state from a save value (a missing key keeps a fresh state).

rotland/src/companion_model.rs
pub fn model_for_role(role: RecruitRole) -> &'static str // Which person model a recruit role is drawn with.
pub struct CompanionModels { looks: Vec<Look>, look_index: HashMap<&'static str, usize>, clocks: HashMap<String, (&'static str, f32)> }
CompanionModels::new(device: &wgpu::Device, pack: &pack::ModelPack) -> Self
CompanionModels::advance(&mut self, dt: f32, figures: &[TeamFigure]) // Moves each teammate's clip clock on by `dt`, restarting it when the clip changes.
CompanionModels::pose(&self, figures: &[TeamFigure], bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every teammate's skin matrices to `bones` and returns one batch per model.

rotland/src/companion_orders/mod.rs
pub struct CompanionOrders { wheel: OrderWheel, members: HashMap<String, MemberOrder> } // The player's order state: the wheel and one order per hired companion.
CompanionOrders::new() -> Self
pub fn config() -> &'static OrdersConfig // The shared order numbers from `data/orders.json`.
pub fn on_order_input(input: &Input, keys: &KeyMap, dt: f32, blocked: bool, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide,) // One frame of the wheel: update it, apply the pick, keep the orders fresh.

rotland/src/companion_view.rs
pub struct PartyMember<'a> { name: &'a str, health_fraction: f32, downed: bool, order_label: &'a str } // View model for one row in [`draw_party_panel`].
pub fn draw_party_panel(ctx: &egui::Context, members: &[PartyMember<'_>]) // Draws a compact list of hired teammates on the left side above the food/water bars.
pub fn draw_name_tag(ctx: &egui::Context, screen_pos: Pos2, name: &str, health_fraction: f32) // Draws a tiny overhead name and thin health bar anchored above `screen_pos`.

rotland/src/crash_hook.rs
pub fn install(save_dir: PathBuf, ring: Arc<SharedLogRing>) // Installs the hook. `save_dir` is the same folder the saves use (`--save-dir` or the default).

rotland/src/crash_log.rs
pub struct RingLogger { inner: env_logger::Logger, ring: Arc<SharedLogRing> } // Wraps env_logger: filters and prints as before, and copies each printed line to the ring.
pub fn log_lines_from_data() -> usize // Ring size from `data/crash.json` (`logLines`). Logs a warning and returns 0 when it cannot be read.
pub fn install(ring: Arc<SharedLogRing>) -> Result<(), log::SetLoggerError> // Installs the logger. Call once, first thing in `main`.

rotland/src/crates.rs
pub const CRATE_MODEL: &str // Model name for loot crates in the asset pack.
pub const STORY_CRATE_PREFIX: &str // Prefix of the main story note spots (V10 P3 RB): `mq:<note id>`.
pub fn story_note_id(crate_id: &str) -> Option<&str> // The note id of a story spot, if `crate_id` is one.
pub fn crate_model(spot: &LootSpot) -> Option<&str> // Model id to draw for `spot`: `spot.model` when set, `CRATE_MODEL` when `None`, or `None` when `Some("")`.
pub fn crate_table<'a>(spot: &LootSpot, loot_tables: &'a LootTableRegistry) -> &'a game::LootTableData // Loot table to roll for `spot`: `spot.table` when set and present, else the biome table.
pub const INTERACT_RANGE: f32 // Maximum reach distance in meters from player to interactable (scripts/Player/PlayerInteractor.cs:16).
pub const HALF_CONE_DEGREES: f32 // Half-cone angle in degrees for interaction targeting (scripts/Player/PlayerInteractor.cs:18).
pub const DROP_DISTANCE: f32 // Distance beside the crate where non-fitting items drop (scripts/World/LootCrate.cs:21).
pub const DROP_LIFT: f32 // Half a world item box height, so the dropped box sits on the ground (scripts/World/LootCrate.cs:23).
pub const SEARCH_CRATE_PROMPT: &str
pub const EMPTY_CRATE_PROMPT: &str
pub enum InteractResult { None, OpenedCrate, PickedUpItem } // Result of player interaction with a crate or world item.
pub enum InteractTarget<'a> { Crate, WorldItem } // Identifies an interactable in reach of the player.
pub fn crate_prompt(looted: bool) -> &'static str // Prompt text for a crate HUD interaction.
pub fn world_item_prompt(item_name: &str, count: u32) -> String // Prompt text for picking up a world item.
pub fn find_target<'a>(player_pos: Vec3, facing: Vec3, crates: &'a [LootSpot], world_items: &'a WorldItems,) -> Option<InteractTarget<'a>> // Finds the best interactable target in front of the player within cone and range.
pub fn interact_prompt(player_pos: Vec3, facing: Vec3, crates: &[LootSpot], world_items: &WorldItems, loot_state: &LootState, items: Option<&ItemRegistry>,) -> Option<String> // Prompt text for the best interactable in front of the player, or None if nothing in reach.
pub fn interact(player_pos: Vec3, facing: Vec3, inventory: &mut Inventory, loot_state: &mut LootState, crates: &[LootSpot], world_items: &mut WorldItems, world_seed: i32, loot_tables: &LootTableRegistry, items: &ItemRegistry, loot_multiplier: f32, fuel_loot_mult: f32, fresh_food_chance: f32,) -> InteractResult // Opens the nearest unlooted crate or picks up the nearest world item in reach.

rotland/src/ctl/cmd_act.rs
pub fn act(ctx: &mut Ctx, frames: u32) -> String // `OK act <prompt>` when the game offers something to use now (the key is queued), else `ERR nothing to use`.

rotland/src/ctl/cmd_check.rs
pub fn checks(ctx: &mut Ctx) -> String // Runs every sweeper check on the current state. `OK checks: 0 problems` when all pass.

rotland/src/ctl/cmd_click.rs
pub fn click(x: f32, y: f32, right: bool) -> String // Queues the move and the click at window pixel (x, y), the same space as `shot` pictures. Returns the reply text.
pub fn script_input(input: &mut Input) // Once per frame, before update: sends the next queued pointer step to the UI.

rotland/src/ctl/cmd_face.rs
pub fn face(ctx: &mut Ctx, id: &str) -> String // Turns the player and the camera toward `id` without moving, and tilts the camera to its chest, so

rotland/src/ctl/cmd_get.rs
pub fn player(ctx: &Ctx) -> String // `get player`: position, yaw (degrees), health, stamina, food, water, weapon, riding, territory.
pub fn camera(ctx: &Ctx) -> String // `get camera`: the `cam` line, then the eye position in world metres.
pub fn entity(ctx: &Ctx, id: &str) -> String // `get entity <id>`: one line like `near` prints the thing, with health and state where it has them.
pub fn ground(ctx: &Ctx, x: f32, z: f32) -> String // `ground <x> <z>`: terrain height and physics ground height (the ray hit, `none` if no collider).

rotland/src/ctl/cmd_goto.rs
pub fn goto(ctx: &mut Ctx, id: &str) -> String // Teleports next to `id`, facing it. `ERR` when no loaded thing has that id.

rotland/src/ctl/cmd_mount.rs
pub fn ride(ctx: &mut Ctx, kind: &str) -> String // `ride bike|motorbike|horse|cart`: the bike is the only motorbike in the game.
pub fn dismount(ctx: &mut Ctx) -> String // `dismount`: gets off the bike or the horse, the same as E.

rotland/src/ctl/cmd_move.rs
pub fn press(key: &str, frames: u32) -> String // Queues one key or mouse press (`frames` at 60 per second; 0 = a tap). Returns the reply text.
pub fn walk(dir: &str, seconds: f32) -> String // Queues a walk: `fwd`, `back`, `left` or `right` for `seconds`.
pub fn script_input(input: &mut Input) // Once per frame, before update: starts the queued keys and ends the holds that are over.

rotland/src/ctl/cmd_near.rs
pub fn near(ctx: &Ctx, radius: f32, kind: Option<&str>) -> String // Nearest things within `radius` m: `OK near <n> (r <radius> m)` then `kind id dist height`.

rotland/src/ctl/cmd_pose.rs
pub fn pose(ctx: &mut Ctx) -> String // The activity (bike, horse, car, boat, on foot), the item in hand, and each hand's distance to its goal.

rotland/src/ctl/cmd_region.rs
pub fn region(ctx: &Ctx) -> String // `OK region <n> territories, day <d>` then `id owner pop food defence horde threat focus` per line.

rotland/src/ctl/cmd_set.rs
pub fn player_health(ctx: &mut Ctx, value: f32) -> String // Sets the player's health, clamped to 0..max. Lowering it is a hit; raising it heals.
pub fn world_time(ctx: &mut Ctx, hour: f32) -> String // Sets the hour of day, the same as `time`.

rotland/src/ctl/cmd_shot.rs
pub struct ShotOpts { name: Option<String>, small: bool, crop: Option<[u32; 4]> } // What `shot` asks for.
pub fn parse_shot(rest: &[&str]) -> Result<ShotOpts, String> // Reads `[name] [small] [crop x y w h]`: the name first, then `small` and `crop` in any order.
pub fn shot(ctx: &mut Ctx, opts: ShotOpts) -> String // Asks the engine for the next frame; the reply is the path of the final picture.
pub fn finish() // Once per frame, before the commands: cuts the waiting picture once its raw frame is on disk.

rotland/src/ctl/cmd_state.rs
pub fn state(ctx: &Ctx) -> String // Player position, facing, health, hour, weapon in hand, nearest territory.
pub fn log(n: usize) -> String // The last `n` WARN and ERROR lines of the game log.
pub fn cam(ctx: &Ctx) -> String // The camera: distance and height from the player, pitch, yaw (degrees), field of view.

rotland/src/ctl/cmd_ui.rs
pub fn ui(_ctx: &mut Ctx) -> String // `OK ui <n> panels, overlaps: a/b, ...; off-screen: ...` (`none` when a list is empty).

rotland/src/ctl/cmd_world.rs
pub fn territories() -> Vec<(String, Vec2)> // The territory centres from `data/region.json` as (id, centre in metres x,z).
pub fn nearest_territory(p: Vec3) -> Option<String> // The id of the territory whose centre is nearest to `p`.
pub fn tp(ctx: &mut Ctx, target: TpTarget) -> String
pub fn time(ctx: &mut Ctx, hour: f32) -> String
pub fn give(ctx: &mut Ctx, item: &str, count: u32) -> String
pub fn drop_item(ctx: &mut Ctx, item: &str, count: u32) -> String // Removes items from the bag (all or nothing). Test helper: frees bag room for a `give`.
pub fn build(ctx: &mut Ctx, part: &str) -> String // Queues one free base placement (`floor`, `wall`, `wall_door`, `door`, ...) at the aimed spot; `on` and `off` toggle build mode.
pub fn spawn_zombies(ctx: &mut Ctx, n: u32) -> String
pub fn equip(ctx: &mut Ctx, item: &str) -> String // Takes the first bag item with this id into hand (the hotbar slot picks it up).

rotland/src/ctl/commands.rs
pub struct Ctx<'a> { session: &'a mut SessionState, render: &'a mut RenderState, world: &'a mut WorldState, actors: &'a mut ActorsState, play: &'a mut PlaySide, ui: &'a mut UiState } // Everything a command may read or change, borrowed from the game for one frame.
pub fn run(line: &str, ctx: &mut Ctx) -> String // Runs one line and returns the reply (`OK ...` or `ERR ...`), without a newline.

rotland/src/ctl/mod.rs
pub const DEFAULT_PORT: u16 // The port when `--ctl` is given without a number.
pub fn push_event(text: &str) // Records one game event line for `log`. A repeat of the newest line is skipped (toasts can repeat per frame).
pub fn enable_from_args(args: &EngineArgs) // Turns the port on when the game has `--ctl` or `--ctl=<port>`.
pub fn set_log_ring(ring: Arc<crash_report::SharedLogRing>) // Gives the port the game's log ring, so `log` can read the WARN and ERROR lines.
pub fn step(session: &mut SessionState, render: &mut RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState,) // Once per frame, before the game's update: serves the waiting commands.
pub fn script_input(input: &mut Input) // Once per frame, before the game's input: sends the queued `press` and `move` keys.

rotland/src/ctl/parse.rs
pub enum TpTarget { Xz, Territory, Town, Mine, Metro } // Where `tp` sends the player.
pub enum GetWhat { Player, Camera, Entity } // What `get` reads.
pub enum SetWhat { PlayerHealth, WorldTime } // What `set` changes.
pub enum Cmd { Help, Get, Set, Ground, State, Log, Tp, Time, Give, Drop, Build, SpawnZombie, Ride, Dismount, Near, Goto, Face, Act, Pose, Ui, Checks, Equip, Click, Region, Press, Move, Cam, Shot, Save, Quit } // One parsed command line.
pub fn parse(line: &str) -> Result<Cmd, String> // Parses one line. `Err` holds the text after `ERR ` (for example `unknown: xyz (try help)`).

rotland/src/ctl/server.rs
pub fn bind(port: u16) // Starts listening on 127.0.0.1:`port`. Logs a warning and stays off when the port is taken.
pub fn poll(handle: &mut dyn FnMut(&str) -> String) // Serves the waiting connections. `handle` turns one line into the reply text.

rotland/src/death_bag/mod.rs
pub const TAKE_PROMPT: &str // The E prompt when the player stands within reach of the bag.
pub fn on_death(ps: &mut PlayState, seed: u64, at: Vec3) -> String // Death: the items the death rule takes go into one bag at `at`. The newest bag replaces the old one.
pub fn prompt(ps: &PlayState, ppos: Vec3) -> Option<&'static str> // The take prompt when the bag is within reach of `ppos`.
pub fn take(ps: &mut PlayState) -> Option<String> // E at the bag: items go back into the inventory as far as they fit. The bag is gone when empty.

rotland/src/death_bag/props.rs
pub fn placed(bag: Option<&game::difficulty::DeathBag>, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The drawn bag, or nothing when there is no bag or the model is missing from the pack.

rotland/src/dev_panel/actions.rs
pub enum DevAction { Teleport, TeleportPose, RiverRow, SetTime, SetFreezeTime, SetGodMode, SpawnZombie, KillZombiesNear, GiveItem } // Commands emitted by the developer panel UI for application this frame.
pub fn apply_dev_actions(actions: &[DevAction], state: &mut DevPanelState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, session: &mut SessionState,) // Applies all developer actions queued by the UI this frame.
pub fn maintain_god_mode(god_mode: bool, actors: &mut ActorsState, play: &mut PlaySide) // Keeps player health, stamina, hunger, and thirst topped up every frame while god mode is on.
pub fn maintain_landing(state: &mut DevPanelState, world: &WorldState, actors: &mut ActorsState) // Keeps a teleported player hovering at the target until the physics ground below exists,

rotland/src/dev_panel/boat_spots.rs
pub const LAKE_BOAT_BUTTONS: &[(&str, &str)] // Button label -> `--boat=` spot name, in the order the buttons appear.
pub struct BoatSpot { label: &'static str, pos: Vec3, yaw: f32, seat: bool } // One boat teleport target, ready for the teleport action.
pub fn boat_spots(world: &WorldState, actors: &ActorsState) -> Vec<BoatSpot> // Builds the boat buttons from the current world: the lake row, then the river row (when the world
pub fn seat_in_river_boat(actors: &mut ActorsState) // Seats the player in the river boat at its own place (after the teleport to it), as `--boat=riverrow`.
pub fn draw_row(ui: &mut egui::Ui, spots: &[BoatSpot], actions: &mut Vec<DevAction>) // Draws the row of boat buttons. Draws nothing when there are none.

rotland/src/dev_panel/draw.rs
pub fn draw_dev_panel(ctx: &egui::Context, state: &mut DevPanelState, view: &DevPanelView<'_>,) -> Vec<DevAction> // Draws the floating "Dev Panel" window and returns any actions triggered this frame.

rotland/src/dev_panel/horse_spots.rs
pub const HORSE_BUTTONS: &[(&str, &str)] // Button label -> `--horse=` spot name.
pub struct HorseSpot { label: &'static str, pos: Vec3, yaw: f32 } // One horse teleport target, ready for `DevAction::TeleportPose`.
pub fn horse_spots(world: &WorldState) -> Vec<HorseSpot> // Builds the F1 horse buttons from the current world. Empty while the world is not loaded.
pub fn draw_row(ui: &mut egui::Ui, spots: &[HorseSpot], actions: &mut Vec<DevAction>) // Draws the row of horse buttons. Draws nothing when there are none.

rotland/src/dev_panel/light_radii.rs
pub fn draw(ctx: &egui::Context, render: &RenderState) // Draws one ring per light: the centre dot and the circle the light reaches (its range on the ground plane).

rotland/src/dev_panel/metro_spots.rs
pub const NEW_HALDEN_BUTTONS: &[(&str, &str)] // Button label -> `--metro=` spot name, in the order the buttons appear.
pub struct NewHaldenSpot { label: &'static str, pos: Vec3, yaw: f32, y: Option<f32> } // One New Halden teleport target, ready for the teleport action.
pub fn new_halden_spots(world: &WorldState, eye_height: f32) -> Option<Vec<NewHaldenSpot>> // Builds the New Halden buttons from the current world. None while the world is not loaded yet
pub fn draw_row(ui: &mut egui::Ui, spots: &[NewHaldenSpot], actions: &mut Vec<DevAction>) // Draws the "New Halden" title and the wrapped row of buttons. Draws nothing when there are none.

rotland/src/dev_panel/mod.rs
pub mod actions
pub mod boat_spots
pub mod draw
pub mod horse_spots
pub mod light_radii
pub mod nav_view
pub mod zombie_views
pub mod metro_spots
pub struct DevPanelState { open: bool, history: FpsHistory, custom_x: String, custom_z: String, selected_zombie_type: String, item_search: String, give_count: u32, god_mode: bool, status_msg: Option<String>, fly_wanted: bool, light_radii: bool, zombie_colliders: bool, zombie_flow: bool, zombie_lod: bool, zombie_influence: bool, zombie_herd_routes: bool, zombie_tactics: bool, object_health: bool, nav_paths: bool, fly: Option<crate::free_fly::FlyPose>, copy_wanted: bool, fly_cfg: crate::free_fly::FlyConfig, reload_wanted: bool, data_store: crate::hot_reload::DataStore, stats_timer: f32, shown_fps: f32, shown_ms: f32, wants_keyboard_input: bool, cached_poi_chunk: Option<IVec2>, cached_poi: Option<(String, Vec3)>, landing: Option<Vec3>, landing_keep_y: bool, metro_spots: Option<Vec<metro_spots::NewHaldenSpot>>, horse_spots: Option<Vec<horse_spots::HorseSpot>> } // Persistent state for the F1 developer overlay.
DevPanelState::new() -> Self // Creates a closed developer panel with default selections.
pub struct DevPanelView<'a> { player_pos: Vec3, player_yaw: f32, shown_fps: f32, shown_ms: f32, draws: u32, triangles: u64, shadow_draws: u32, shadow_triangles: u64, current_hour: f32, clock_frozen: bool, all_item_ids: &'a [String], zombie_types: &'a [&'static str], nearest_poi: Option<(String, Vec3)>, camp_spawn: Option<Vec3>, city_spots: Vec<(&'static str, Vec3)>, metro_spots: Vec<metro_spots::NewHaldenSpot>, boat_spots: Vec<boat_spots::BoatSpot>, horse_spots: Vec<horse_spots::HorseSpot> } // Read-only snapshot gathered each frame for rendering the developer overlay.
pub fn update_dev_panel(ctx: &egui::Context, state: &mut DevPanelState, render: &RenderState, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide, session: &mut SessionState,) -> bool // Ticks frame-time history, renders the dev window when open, applies actions,

rotland/src/dev_panel/nav_view.rs
pub fn draw(ctx: &egui::Context, render: &RenderState, state: &DevPanelState) // Draws `render.nav_debug` polylines over the 3D frame when F1 `nav_paths` is active.

rotland/src/dev_panel/zombie_views.rs
DevPanelState::turn_on_zombie_view(&mut self, name: &str) // Switches on the zombie F1 view called `name` ("influence", "flow", "colliders", "lod", "herd_routes", or "tactics"). Other names
pub fn draw(ctx: &egui::Context, render: &RenderState, state: &DevPanelState)

rotland/src/distress_play.rs
pub fn sync(camp: &mut Camp, rescue: Option<&RescueState>, morning: bool, day: i32) -> Vec<String> // Once a frame. Refreshes the offers on a morning, or when no call is offered or accepted and
pub fn route_for_role(role: &str) -> Option<(CampScreen, JobTab)> // The Job Board screen and tab a world NPC opens: the guild on Field Contracts,

rotland/src/dog_view.rs
pub struct DogView { sim: Dogs, looks: Vec<Look>, look_index: HashMap<String, usize>, clocks: HashMap<u64, (String, f32)>, draws: Vec<DogDrawState> }
DogView::new(device: &wgpu::Device, pack: &pack::ModelPack) -> Result<Self, String>
DogView::update(&mut self, dt: f32, ctx: &DogUpdateContext, physics: &PhysicsWorld) -> DogFrame
DogView::own_dog_in_front(&self, player: Vec3, facing: Vec3) -> Option<(u64, String)> // The player's own dog within reach in front: (id, name).
DogView::pose(&self, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every dog's skin matrices to `bones` and returns one batch per model.

rotland/src/downed_play.rs
pub struct DownedPlay { machine: Downed, self_revive_held: bool, was_down: bool, last_play_time: f64 } // Runtime state for the player's knocked-down state machine and animation edge tracking.
DownedPlay::is_down(&self) -> bool // True while the player is knocked down (crawling, waiting for revive or bleed-out).
DownedPlay::crawl_speed_mul(&self) -> f32 // Movement speed multiplier while downed (`data/downed.json` `crawlSpeedMul`).
DownedPlay::teammate_range(&self) -> f32 // Maximum distance in metres for a `Follow` teammate to come revive (`data/downed.json` `teammateRange`).
DownedPlay::reset(&mut self) // Clears downed state and re-down history (new world, load, respawn, or drowning).
DownedPlay::set_frame_input(&mut self, self_revive_held: bool, play_time: f64) // Records whether the interact key is held for self-revive and caches world play time.
DownedPlay::last_play_time(&self) -> f64 // Latest cached session play time in seconds.
pub fn on_knocked_down(render: &mut RenderState, play: &mut PlaySide, downed: &mut DownedPlay, combat: &mut combat::Combat, player_visual: Option<&mut player_visual::PlayerVisual>, pose_frozen: bool, audio: &mut Option<audio::Audio>,) // Applies instant weapon holstering and starts the `downed_crawl` loop on knockdown.
pub fn sync_downed_visual(downed: &mut DownedPlay, render: &mut RenderState, play: &mut PlaySide, combat: Option<&mut combat::Combat>, player_visual: Option<&mut player_visual::PlayerVisual>, pose_frozen: bool,) // Keeps `downed_crawl` active while downed and stops it when standing back up.
pub fn tick(dt: f32, actors: &mut ActorsState, play: &mut PlaySide, session: &SessionState, audio: &mut Option<audio::Audio>,) // Advances the downed timer, self-bandage, teammate revive, and bleed-out death transition.
pub fn take_drowning(combat: &mut combat::Combat, downed: &mut DownedPlay, drowning_damage: f32, in_deep_water: bool,) -> combat::CombatEvents // Applies drowning or deep-water death immediately (never enters downed).
pub fn restore_health(combat: &mut combat::Combat, downed: &mut DownedPlay, saved_health: f32) // Restores saved health: a downed player who quit at 0 HP loads as `Up` with `revive_health` (25).
pub fn hud_info(downed: &DownedPlay, play: &play::PlayState) -> Option<hud::DownedHudInfo> // Builds the HUD snapshot while the player is downed (`None` while standing or dead).

rotland/src/endgame/mod.rs
pub mod wire
pub struct EndgameTracker { cfg: Option<EndgameConfig>, state: EndgameState, legacy: Legacy, legacy_path: PathBuf, queue: VecDeque<EndingScreen>, last_hour: Option<i64>, next_boon: Option<String> }
EndgameTracker::new(legacy_path: PathBuf) -> Self // `legacy_path` is the legacy file in the save folder (the caller picks it).
EndgameTracker::use_save_dir(&mut self, dir: &std::path::Path) // Points the legacy file at the save folder and reads it (called when a world starts).
EndgameTracker::new_hour(&mut self, hour: i64) -> bool // True once per game hour: the first call with a new hour value returns true.
EndgameTracker::load(&mut self, value: Option<&Value>) // Restores the endings from the `endgame` save entry (None for old saves).
EndgameTracker::save_value(&self) -> Value
EndgameTracker::check(&mut self, progress: &EndgameProgress, stats: &EndgameStats) // Checks the progress. Each new ending queues its screen and unlocks its boon.
EndgameTracker::current(&self) -> Option<&EndingScreen> // The ending screen to show now, if one is waiting.
EndgameTracker::dismiss(&mut self) // Closes the shown ending screen ("Keep playing").
EndgameTracker::boon_offers(&self) -> Vec<BoonDef> // Boons the player can pick on the next New Game.
EndgameTracker::set_next_boon(&mut self, id: Option<String>) // Remembers the boon picked on the New Game screen until the world starts.
EndgameTracker::take_next_boon(&mut self) -> Option<String> // The picked boon, once (world start applies it).
pub fn boons_in_save_dir(save_dir: &std::path::Path) -> Vec<BoonDef> // The unlocked legacy boons in `save_dir`, for the New Game picker (no world needed yet).

rotland/src/endgame/wire.rs
pub fn gather(play: &PlaySide, world: &WorldState) -> (EndgameProgress, EndgameStats) // Gathers the victory numbers now: main quest choice, reclaimed towns, camp tier, nests, bosses,
pub fn step(play: &mut PlaySide, world: &WorldState) // Once per game hour: gather the numbers and check the endings. Wired in `app/frame_sim.rs`.
pub fn open_choice(play: &mut PlaySide, world: &WorldState) // The Hollow's heart opens the ending choice now (V3 W6): gathers the numbers and checks the endings.
pub fn draw(ctx: &egui::Context, play: &mut PlaySide) // Shows the next ending screen, if one waits. "Keep playing" closes it. Wired in `app/frame_ui/hud.rs`.
pub fn on_world_start(play: &mut PlaySide, save_dir: &Path, new_game: bool) -> bool // Once a world starts: reads the legacy file from the save folder. On a new game, the unlocked

rotland/src/explosion_view.rs
pub const MAX_ACTIVE: usize // Maximum simultaneous active explosions in the fixed pool. // data: data/effects.json maxActive

rotland/src/explosion_view/config.rs
pub struct ExplosionConfig { flash_duration_sec: f32, flash_radius_mul: f32, flash_energy: f32, flash_color: [f32; 3], fireball_grow_sec: f32, fireball_radius_mul: f32, smoke_duration_sec: f32, smoke_rise_speed: f32, scorch_duration_sec: f32, scorch_radius_mul: f32, shake_radius_mul: f32, shake_max_trauma: f32, shake_decay_per_sec: f32, shake_max_offset_m: f32, max_active: usize } // Data-driven explosion visual and camera-shake parameters (`data/effects.json`).
ExplosionConfig::load_from_file(path: impl AsRef<Path>) -> Self // Loads `explosion` from `data/effects.json`, falling back to defaults if missing/invalid.

rotland/src/explosion_view/mesh.rs

rotland/src/explosion_view/view.rs
pub struct ExplosionView { config: ExplosionConfig, slots: [ExplosionSlot; MAX_ACTIVE], meshes: Option<ExplosionMeshes>, trauma: f32, shake_phase: f32, rng: u64 } // Pooled explosion visual effects and camera shake trauma.
ExplosionView::new() -> Self // Creates an `ExplosionView` loading tuning from `data/effects.json`.
ExplosionView::with_config(config: ExplosionConfig) -> Self // Creates an `ExplosionView` with an explicit config (useful for tests).
ExplosionView::spawn(&mut self, pos: Vec3, radius: f32) // Spawns an explosion at `pos` with blast `radius`.
ExplosionView::update(&mut self, dt: f32, player_pos: Vec3) // Advances all active explosions, applies distance-based trauma for new spawns, and decays shake.
ExplosionView::camera_shake_offset(&self) -> Vec3 // Current camera position shake offset in metres.
ExplosionView::flash_light(&self) -> Option<SpotLight> // Brightest active explosion flash light, if any explosion is within its flash window.
ExplosionView::active_count(&self) -> usize // Number of currently active explosions (at most `MAX_ACTIVE`).
ExplosionView::draw<'a>(&'a mut self, device: &wgpu::Device, main: &mut Vec<SkinnedBatch<'a>>) // Appends fireball, smoke, and scorch batches to `main` (zero work when idle).

rotland/src/fatigue_play.rs
pub const FATIGUE_SAVE_ID: &str // Save key of the fatigue value (`systems.extra`).
pub struct FatiguePlay { cfg: FatigueConfig, state: FatigueState } // Fatigue state kept in the play state.
FatiguePlay::load() -> Self // Loads `data/fatigue.json`; a broken file logs a warning and uses the defaults.
FatiguePlay::add_work(&mut self, amount: f32) // Adds the fatigue of one piece of work (melee swing, mine hit) from data/fatigue.json.
FatiguePlay::regen_multiplier(&self) -> f32 // Stamina regen multiplier from the current fatigue.
FatiguePlay::save_into(&self, extra: &mut std::collections::HashMap<String, serde_json::Value>) // Writes the fatigue value into `systems.extra`.
FatiguePlay::restore(&mut self, value: Option<&serde_json::Value>) // Restores the value (old saves have no key: starts at 0).

rotland/src/fire_play/mod.rs
pub struct FirePlay { cfg: Option<FireConfig>, grid: Option<FireGrid> } // The fire of the world. Empty (no fire at all) when `data/fire.json` does not load.
FirePlay::new() -> Self // Loads `data/fire.json`. A broken file turns fire off instead of stopping the game.
FirePlay::clear(&mut self) // A new world (or a load) starts with no fire: saves do not keep fire.
FirePlay::char_color(&self) -> Option<[u8 // Colour of the char marks, if fire is on.
FirePlay::grid(&self) -> Option<&FireGrid> // The fire grid, if fire is on.
FirePlay::counts(&self) -> FireCounts // Fire counts for the stats (zero when fire is off).
FirePlay::ignite_molotov(&mut self, pos: Vec3, wg: &WorldGenerator) -> usize // A molotov bursts at `pos`: dry cells in the molotov radius catch fire, bare ground gets a
FirePlay::ignite_blast(&mut self, pos: Vec3, wg: &WorldGenerator) -> usize // A frag grenade blast at `pos` lights the dry cells near it (no pool).
FirePlay::ignite(&mut self, pos: Vec3, radius: f32, pool_s: f32, wg: &WorldGenerator) -> usize // Lights the dry cells within `radius` of `pos` (no flame pool). Used by scenes and blasts.
FirePlay::update(&mut self, dt: f32, env: FireEnv, player: Vec3, wg: &WorldGenerator) // Advances the fire by `dt` game seconds with the weather and the player's position.

rotland/src/fire_play/sample.rs
pub fn camp_xz(wg: &WorldGenerator) -> Option<Vec2> // The camp centre (the first settlement), where the ground is kept clear of fire.
pub fn fuel_at(wg: &WorldGenerator, road_half_m: f32, p: Vec2) -> FuelKind // The fuel under a world point (x, z): road (within `road_half_m` of a road), town (bare),

rotland/src/fishing_view.rs
pub fn draw_fishing_hint(ctx: &egui::Context) // Draws a quiet "Click to cast" prompt when the player holds a fishing rod facing water.
pub fn draw_fishing_bar(ctx: &egui::Context, machine: &FishingMachine) // Draws the fishing status panel and bite timing bar low in the centre of the screen.

rotland/src/floodlight_glow.rs
pub const FLOODLIGHT_MODEL: &str // The floodlight mast model name (`world/src/camp_layout/buildings.rs`).
pub fn lens_mesh(device: &wgpu::Device) -> GpuMesh // The lens fan in lamp space (centre at the origin, facing +Z and tilted down).
pub fn glow_is_night(hour: f32) -> bool // Camp night for the lamp glow: 20:00 to 05:00, the same night as the camp director.
pub fn lens_matrices(props: &[PropInstance], layout: &CampLayoutConfigData, is_night: bool) -> Vec<Mat4> // One matrix per lamp glass: every floodlight mast in `props`, two lamps each.

rotland/src/footprints/mod.rs
pub struct FootprintFx { cfg: FootprintConfig, pool: FootprintPool, trail: StepTrail, discs: GroundDiscs } // The prints on the ground and their drawing.
FootprintFx::new() -> Self // Loads `data/footprints.json`; a broken file panics at start, like the other data files.
FootprintFx::clear(&mut self) // Removes every print and the step tracker (a new world starts clean).
FootprintFx::tick(&mut self, dt: f32) // Ages the prints by `dt` seconds.
FootprintFx::count(&self) -> usize // Prints still held (for stats and tests).
FootprintFx::surface_for(&self, biome_key: &str, wetness: f32) -> Option<Surface> // The rule for this ground (see `FootprintConfig::surface_for`).
FootprintFx::walk(&mut self, feet: Vec2, ground_y: f32, yaw: f32, sprint: bool, surface: Option<Surface>) // Feeds one walking player: a print is left every stride, feet alternating. `feet` is the
FootprintFx::batch(&mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'_>> // The batch of prints to draw, or None when there are none.

rotland/src/fp_weapon.rs
pub const FIRST_PERSON_MOUNT: Vec3 // Default first-person mount position relative to camera from Godot `WeaponMounts.FirstPersonMount`.
pub const FIRST_PERSON_REST_POSE_DEG: Vec3 // Default first-person rest pose rotation in degrees from Godot `MeleeHandler.RestPose`.
pub const BOB_AMPLITUDE_X: f32 // Horizontal bob amplitude while walking in metres.
pub const BOB_AMPLITUDE_Y: f32 // Vertical bob amplitude while walking in metres.
pub const BOB_SPEED: f32 // Bobbing cycle frequency (radians per second at normal walk speed).
pub const GUN_KICK_OFFSET: Vec3 // Gun shot kick in camera space: moves up 0.01m, back 0.04m (Godot `GunEffects.ViewKick`).
pub const SWING_KICK_ROT_DEG: Vec3 // Melee swing kick rotation in degrees: winds back pitch by 20 deg, turns yaw by -15 deg.
pub const SWING_KICK_OFFSET: Vec3 // Melee swing kick translation offset in camera space.
pub const MIN_CAMERA_DISTANCE: f32 // Minimum camera-space distance along -Z so the model does not penetrate the near clipping plane.
pub struct FpSway { bob_phase: f32, move_speed: f32, kick_offset: Vec3, kick_rot_deg: Vec3, wall_pull: f32, motion_offset: Vec3, motion_rot_deg: Vec3, fp_kick: (f32, f32) } // First-person weapon sway and animation state.
FpSway::trigger_shot(&mut self) // Triggers weapon kick for a gun shot (moves up 0.01m, back 0.04m, matching Godot `GunEffects.ViewKick`).
FpSway::trigger_swing(&mut self) // Triggers weapon kick / swing pose for a melee attack.
FpSway::update(&mut self, dt: f32, horizontal_speed: f32) // Updates sway over time: advances bobbing when moving and recovers kicks toward zero.
FpSway::bob_offset(&self) -> Vec3 // Computes the current walking bob translation offset in camera space.
pub fn weapon_reach(def: &WeaponDef) -> f32 // Forward reach of the weapon model from the camera in metres.
pub fn compute_wall_pull(camera: &Camera, def: &WeaponDef, physics: &PhysicsWorld,) -> f32 // Computes the wall-pull distance (in metres) to pull the weapon toward the camera
pub fn fp_weapon_matrix(camera: &Camera, def: &WeaponDef, sway: FpSway,) -> Mat4 // Computes the weapon model's world matrix placed in front of the camera from `fpHold`
pub fn fp_weapon_matrix_with_physics(camera: &Camera, def: &WeaponDef, mut sway: FpSway, physics: &PhysicsWorld,) -> Mat4 // Convenience function to compute wall pull via raycast against `PhysicsWorld`,

rotland/src/free_fly.rs
pub struct FlyConfig { speed: f32, fast_multiplier: f32, look_rad_per_pixel: f32, max_pitch: f32 } // Tuning from `data/free_fly.json`.
FlyConfig::load() -> Self // Reads the data file; on a missing or broken file, logs it and uses the same numbers as the file.
pub struct FlyPose { position: Vec3, yaw: f32, pitch: f32 } // The free camera's position and view angles.
pub struct FlyInput { forward: f32, right: f32, up: f32, fast: bool, turn_px: (f32, f32) } // One frame of input: `forward`, `right` and `up` each -1..1; the mouse turn in pixels.
FlyPose::from_camera(cam: &Camera) -> Self
FlyPose::forward(&self) -> Vec3 // The view direction (same maths as `Camera::forward`: yaw 0 looks toward -Z).
FlyPose::step(&mut self, input: FlyInput, dt: f32, cfg: &FlyConfig) // Moves and turns the pose for `dt` seconds.
FlyPose::to_camera(self, base: &Camera) -> Camera // The engine camera for this pose; the lens (field of view, near plane) comes from `base`.
pub fn scene_snippet(pose: &FlyPose) -> serde_json::Value // The pose as a scene-file fragment, the text "copy camera to scene file" writes.

rotland/src/gadgets/effects.rs
GadgetsPlay::fill_render_instances(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, out: &mut Vec<Placed>,) // Emits `Placed` instances for the gadgets in the world and the throwables in flight.

rotland/src/gadgets/mod.rs

rotland/src/gadgets/play.rs
pub struct GadgetsPlay { gadgets: Gadgets, lights: Vec<SpotLight>, aiming: bool, arc_points: Vec<Vec3>, cfg: Option<GadgetsConfigData>, pending_throw: Option<String>, pending_place: Option<String>, pending_detonate: bool, smoke_on_player: bool } // The gadget runtime: the pure gadget state, the loaded numbers, the throw aim and the lights.
GadgetsPlay::config(&mut self) -> Option<&GadgetsConfigData> // The gadget numbers, read once from data/gadgets.json.
GadgetsPlay::begin_use(&mut self, item: &str, inventory: &mut game::Inventory) -> Option<String> // An item was used from the bag or hotbar. Starts a throw, a placement or a detonation.
GadgetsPlay::sight_factor(&self) -> f32 // How much the smoke hides the player this frame (0 = blind in smoke, 1 = clear).
GadgetsPlay::update(&mut self, input: &Input, dt: f32, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, audio: &mut Option<audio::Audio>,) // Steps the gadgets: places, throws, flies and applies the effects.

rotland/src/gore_view/mesh.rs
pub const FRESH_COLOR: [u8
pub const DRIED_COLOR: [u8
pub const STUMP_COLOR: [u8
pub const PIECE_COLOR: [u8
pub const ACID_COLOR: [u8

rotland/src/gore_view/mod.rs

rotland/src/grenade_play.rs
pub struct GrenadePlay { aiming: bool, arc_points: Vec<Vec3>, active: Vec<game::grenade::ActiveGrenade>, molotovs: Vec<game::grenade::ActiveGrenade> } // Manages grenade aiming arc preview and active thrown grenades in flight.
GrenadePlay::update(&mut self, input: &Input, dt: f32, dead: bool, downed: bool, in_car: bool, captured: bool, render: &mut RenderState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, audio: &mut Option<audio::Audio>,) // Updates grenade aiming, throwing, flight physics, and explosions.
GrenadePlay::fill_render_instances(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, out: &mut Vec<Placed>,) // Emits `Placed` instances for flying grenades and the dotted aiming arc preview.

rotland/src/ground_detail.rs
pub struct GroundDetailLayer { loaded: bool, config: Option<GroundDetailConfigData>, cells: HashMap<IVec2, Vec<DetailItem>>, active_placed: Vec<Placed>, cell_order: Vec<IVec2>, buildings: Vec<BuildingFootprint>, buildings_generation: Option<u64>, density_scale: Option<f32> }
GroundDetailLayer::set_density_scale(&mut self, scale: f32) // Sets the clutter density from the graphics preset (R54-01). A change drops the made cells.
GroundDetailLayer::update(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, world_gen: &WorldGenerator, streamer: &Streamer, player_pos: Vec3,)
GroundDetailLayer::placed(&self) -> &[Placed]

rotland/src/ground_detail/buildings.rs
pub struct BuildingFootprint { poi: PoiInstance, half_w: f32, half_d: f32 } // One building's floor outline: its lot (`lot` in data/poi.json), turned by the building's yaw.
pub fn footprints<'a>(pois: impl Iterator<Item = &'a PoiInstance>, config: &PoiConfigData,) -> Vec<BuildingFootprint> // The outlines of the POI buildings that have a config entry. Called when the loaded chunks change,
pub fn inside_any(footprints: &[BuildingFootprint], p: Vec2) -> bool // True when the ground point `p` (world x, z) lies inside one building's floor outline.
pub fn changed(old: &[BuildingFootprint], new: &[BuildingFootprint]) -> Vec<BuildingFootprint> // The outlines that came in (in `new`, not `old`) or went out (in `old`, not `new`).
pub fn near_any(outlines: &[BuildingFootprint], min: Vec2, size: f32) -> bool // True when the square `min .. min + size` may touch one of the outlines (a circle around each

rotland/src/ground_detail/update.rs

rotland/src/ground_discs/mod.rs
pub struct GroundDisc { pos: Vec3, radius: f32 } // One disc to draw: centre on the ground, radius in metres, and the lift above the ground.
pub struct GroundDiscs { color: [u8; 4], label: &'static str, mesh: Option<GpuMesh> } // A disc mesh in one colour, built on first use.
GroundDiscs::new(label: &'static str, color: [u8 // A renderer for discs of this colour.
GroundDiscs::batch<'a>(&'a mut self, device: &wgpu::Device, discs: impl Iterator<Item = GroundDisc>, lift_m: f32,) -> Option<SkinnedBatch<'a>> // One batch for `discs`, lifted by `lift_m`, or None when there are none.
pub fn disc_vertices(color: [u8 // A flat disc on the XZ plane, counter-clockwise seen from +Y (a triangle fan of `DISC_SIDES`).

rotland/src/guild_play.rs
pub struct GuildPlay { manager: GuildManager } // High-level guild gameplay controller attached to the game session/camp.
GuildPlay::new(seed: i32) -> Self // Creates a guild controller from the world seed, loading configuration from repo.
GuildPlay::manager(&self) -> &GuildManager // Read-only reference to the underlying guild manager.
GuildPlay::manager_mut(&mut self) -> &mut GuildManager // Mutable reference to the underlying guild manager.
GuildPlay::refresh_morning(&mut self, day: i32, hour: f32, funds: Option<&mut i32>,) -> Option<MorningReport> // Refreshes the guild each morning at reset hour (rolls tasks, pays wages, restocks shop).
GuildPlay::on_kill(&mut self, kind: &str, in_city: bool) -> usize // Hook for zombie kill events. Returns count of advanced active tasks.
GuildPlay::on_place_reached(&mut self, name: &str) -> usize // Hook for reaching named places/regions. Returns count of advanced active tasks.
GuildPlay::on_item_delivered(&mut self, item_id: &str, count: u32) -> usize // Hook for item deliveries. Returns count of advanced active tasks.
GuildPlay::on_poi_cleared(&mut self, poi_id: &str) -> usize // Hook for cleared POIs. Returns count of advanced active tasks.
GuildPlay::accept_task(&mut self, task_id: &str) -> Result<GuildTask, String> // Accepts an offered task onto the active list.
GuildPlay::abandon_task(&mut self, task_id: &str) -> bool // Abandons an active task without penalty.
GuildPlay::claim_task(&mut self, task_id: &str) -> Result<GuildReward, String> // Claims rewards for a completed task and increases reputation.
GuildPlay::hire_recruit(&mut self, recruit_id: &str, funds: &mut i32) -> Result<(), String> // Hires an available recruit teammate using player funds.
GuildPlay::dismiss_recruit(&mut self, recruit_id: &str) -> Result<(), String> // Dismisses a hired recruit.
GuildPlay::set_recruit_order(&mut self, recruit_id: &str, order: RecruitOrder) -> Result<(), String> // Sets standing order for a teammate.
GuildPlay::buy_shop_item(&mut self, item_id: &str, count: u32, funds: &mut i32,) -> Result<u32, ShopBuyError> // Purchases an item from the guild shop.
GuildPlay::to_state(&self) -> GuildState // Serializes guild state for saving.
GuildPlay::from_state(state: GuildState) -> Self // Restores guild controller from a saved state.
GuildPlay::from_seed_and_state(seed: i32, state: GuildState) -> Self // Restores guild controller from a world seed and saved state.
GuildPlay::apply_state(&mut self, state: GuildState) // Restores guild manager state in-place from a saved state.

rotland/src/guild_task_view.rs
pub fn tracker_top_y(below: Option<f32>, scale: f32) -> f32 // Top edge (screen points) of the tracker: under the clock, or under the camp-night panel when it is
pub fn draw_task_tracker(ctx: &egui::Context, rows: &[JobRow], max_rows: usize, below: Option<f32>) // Draws the job tracker. Draws nothing when `rows` is empty. At most `max_rows` rows are shown.

rotland/src/gun_feel_view.rs
pub struct GunFeelView { config: GunFeelConfig, springs: game::springs::SpringConfig, state: GunFeelState, active_weapon: Option<String>, aiming: bool, kick_mult: f32, flash_timer: f32, flash_pos: Vec3, flash_dir: Vec3, flash_radius: f32, flash_mesh: Option<GpuMesh> } // Manages per-frame gun recoil view offsets, FP weapon kick, and the muzzle flash quad + light.
GunFeelView::new() -> Self
GunFeelView::init(&mut self, device: &wgpu::Device) // Lazily creates the 2-crossed-quad star-shaped muzzle flash mesh on the GPU.
GunFeelView::on_shot(&mut self, weapon_id: &str) // Records a shot fired by `weapon_id`, applying recoil kick and triggering muzzle flash.
GunFeelView::set_muzzle(&mut self, pos: Vec3, dir: Vec3) // Sets the world-space muzzle position and forward direction for the flash quad and light.
GunFeelView::set_context(&mut self, weapon_id: Option<&str>, aiming: bool) // Updates the active weapon id and aiming state used for kick recovery and aim multiplier.
GunFeelView::set_kick_mult(&mut self, kick_mult: f32) // Sets the attachment kick multiplier applied to subsequent shots.
GunFeelView::update(&mut self, dt: f32) // Advances recoil recovery and muzzle flash timer by `dt` seconds.
GunFeelView::just_fired(&self) -> bool // True for the short time after a shot while the muzzle flash shows (R53-08 saddle pose).
GunFeelView::view_kick_deg(&self) -> (f32, f32) // Current camera recoil offset `(pitch_deg, yaw_deg)`.
GunFeelView::fp_kick(&self) -> (f32, f32) // Current first-person weapon kick `(fp_back_m, fp_tilt_deg)`.
GunFeelView::flash_light(&self) -> Option<SpotLight> // Short-lived muzzle flash light when active.
GunFeelView::draw_flash<'a>(&'a self, batches: &mut Vec<SkinnedBatch<'a>>) // Appends the muzzle flash star mesh to `batches` when the flash is active and initialized.

rotland/src/gunsmith_play.rs
pub struct GunsmithSession { screen: GunsmithScreen, kind: ShopKind, anchor: Option<Vec3> } // Active open gunsmith shop UI session.
GunsmithSession::new(tab: GunsmithTab, kind: ShopKind, anchor: Option<Vec3>) -> Self
pub fn build_view(kind: &ShopKind, play: &PlayState) -> GunsmithView // Builds the UI snapshot for `GunsmithScreen`.
pub fn apply_action(action: GunsmithAction, kind: &ShopKind, play: &mut PlayState, combat: Option<&mut crate::combat::Combat>, hud: &mut Hud,) -> Option<String> // Applies one UI action against inventory and gunsmith stock. Returns status text (`None` on close).

rotland/src/gunsmith_play/scenery.rs
pub struct DealerProp { model: String, right: f32, forward: f32, yaw: f32 } // One existing prop around the dealer: `right` and `forward` in metres from the dealer's spot,
pub fn dealer_props() -> &'static [DealerProp] // The dealer's props, read once from `data/horse_care.json`. A broken file gives none (logged).
pub fn dealer_figure_shapes(figure: Option<&pack::Model>) -> Vec<Vec<[f32 // The collider points of a dealer figure: its model's colliders, or one person-sized box at the
pub fn dealer_prop_place(dealer: &HorseDealerPlace, prop: &DealerProp) -> (Vec3, f32) // The world position and yaw of a dealer prop: `right` and `forward` in the dealer's frame, where
pub struct Scenery { queued: Vec<(String, Vec3, f32)>, placed: Vec<Placed>, colliders: Vec<ColliderHandle> } // Queued and placed props with their colliders.
Scenery::queue(&mut self, model: &str, pos: Vec3, yaw: f32) // Queues a prop of the pack model `model` at `pos` (ground height) with yaw `yaw`.
Scenery::flush(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld) // Gives every queued prop its collider and its drawn instance. A model missing from the pack is
Scenery::placed(&self) -> &[Placed] // The drawn instances of the placed props.

rotland/src/gunsmith_play/world.rs
pub struct GunsmithWorld { bench_pos: Option<(Vec3, f32)>, bench_placed: Option<Placed>, bench_collider: Option<ColliderHandle>, shopkeepers: Vec<TownShopkeeper>, dealers: Vec<HorseDealerPlace>, scenery: Scenery, keeper_look: Option<KeeperLook>, keeper_time: f32 } // World visuals and colliders for the camp `gunsmith_bench` and the 4 town `shopkeeper_<key>` NPCs.
GunsmithWorld::new(device: &wgpu::Device, pack: &pack::ModelPack, world_gen: &WorldGenerator, physics: &mut PhysicsWorld,) -> Self
GunsmithWorld::ensure_bench_placed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) // Lazily resolves the camp `gunsmith_bench` prop slot.
GunsmithWorld::bench_placed(&self) -> Option<&Placed> // Returns the camp `gunsmith_bench` prop instance for rendering.
GunsmithWorld::update(&mut self, dt: f32)
GunsmithWorld::queue_scenery(&mut self, model: &str, pos: Vec3, yaw: f32) // Queues a prop of the pack model `model` at `pos` (test scenes and the dealer, R52-10).
GunsmithWorld::flush_scenery(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld) // Gives the queued props their colliders and drawn instances (called once a frame by the renderer).
GunsmithWorld::scenery_placed(&self) -> &[Placed] // The drawn props of the dealers and the test scenes.
GunsmithWorld::dealers(&self) -> &[HorseDealerPlace] // The horse dealers' stands in the world (R52-10).
GunsmithWorld::pose_shopkeepers(&self, player: Vec3, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Poses town gun shopkeepers and horse dealers within `SHOPKEEPER_VIEW_DIST` of `player`.
GunsmithWorld::facing_shopkeeper(&self, player: Vec3, facing: Vec3, range: f32,) -> Option<(&TownShopkeeper, f32)> // Returns the nearest town shopkeeper in front of the player within `range` metres.

rotland/src/handcar/hud.rs
pub fn draw_hud(ctx: &egui::Context, actors: &ActorsState) // Draws the handcar lines. Nothing shows when there is no handcar to talk about.

rotland/src/handcar/mod.rs
pub struct HandcarWorld { state: HandcarState, ups: CarUpgrades, cfg: HandcarConfig, note: Option<(String, f32)> } // The handcar on the rail loop, the upgrades bought, and a short message for the HUD.
HandcarWorld::new(saved: Option<&serde_json::Value>, rail: &RailLine) -> Self // A new or restored handcar. A missing save value parks it just past the first station.

rotland/src/handcar/step.rs
pub fn step_frame(dt: f32, input: &Input, interact: KeyCode, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide,) // One frame of the handcar. Runs after the train, so the train's distance is current.

rotland/src/handcar/upgrade.rs
pub fn next_upgrade(ups: &CarUpgrades) -> Option<CarUpgrade> // The next upgrade the train does not have yet, in the buying order.
pub fn buy_at_station(input: &Input, hc: &mut HandcarWorld, player_xz: Vec2, line: &RailLine, inventory: Option<&mut Inventory>,) // U at a station buys the next car upgrade. Sets `hc.note` with what happened.

rotland/src/heavy_carry_play.rs
pub fn heavy_mul_for_player(inv: &Inventory, items: &ItemRegistry, cfg: &HeavyCarryConfig) -> f32 // The walking multiplier from the bag: `heavySpeedMul` when a heavy item is carried, else 1.0.
pub fn load_config_from(text: &str) -> Result<HeavyCarryConfig, String> // Parses and checks the text of `data/carry.json`. Returns the error text when it is bad.
pub fn config_or_no_slowdown(loaded: Result<HeavyCarryConfig, String>) -> HeavyCarryConfig // A bad config never hides: it is logged and the walk gets no slowdown (multiplier 1.0).
pub fn load_config() -> HeavyCarryConfig // The config from `data/carry.json`, read once per run.
pub fn walk_mul_with_heavy(base_mul: f32, heavy_mul: f32) -> f32 // Walking multiplier after the water and crawl multipliers, with the heavy multiplier applied.

rotland/src/hollow/config.rs
pub struct HollowConfig { keycard_item: String, fragments_needed: usize, door_no_keycard: String, door_missing: String, heart_line: String, fade_seconds: f32, chambers: u32, lamp: HollowLamp, models: HollowModels }
pub struct HollowLamp { rgb: [f32; 3], pulse_hz: f32 }
pub struct HollowModels { heart: String, growth: Vec<String>, symbol_stone: String, lab_desk: String, door: Option<String> }
HollowModels::door(&self) -> &str
HollowConfig::from_json(raw: &str) -> Result<Self, String> // Parses and checks the JSON text.
HollowConfig::from_repo() -> Result<Self, String> // Reads the repo's `data/hollow.json`.

rotland/src/hollow/door.rs
pub enum DoorCheck { Open, NoKeycard, MissingFragments }
pub fn door_check(has_keycard: bool, fragments: usize, needed: usize) -> DoorCheck // The door rule. Pure: the caller counts the keycard and the fragments.
pub fn door_message(check: DoorCheck, cfg: &HollowConfig) -> Option<&str> // The line E shows at the door, or None when the door opens.

rotland/src/hollow/heart.rs
pub fn reach(mystery: &mut MysteryState) // Sets the mystery flag. Called once when E is pressed at the heart.
pub struct HeartFade { elapsed: f32, fade_s: f32, active: bool } // The white fade after the heart. `tick` returns the overlay alpha (0 to 1) and `done` turns
HeartFade::start(&mut self, fade_s: f32)
HeartFade::tick(&mut self, dt: f32) -> f32 // Steps the fade by `dt` seconds and returns the white alpha for this frame.
HeartFade::done(&self) -> bool
HeartFade::alpha(&self) -> f32 // The white alpha now (0 to 1) without stepping the fade.

rotland/src/hollow/mod.rs
pub mod config
pub mod door
pub mod heart
pub mod place
pub mod play

rotland/src/hollow/place.rs
pub struct HollowLayout { props: Vec<MineProp>, door: Vec3, heart: Vec3 } // The Hollow's props and its two spots, in mine-local metres (floor at y 0 at the mouth).
pub fn deepest_hall(cfg: &MineConfig) -> Option<usize> // Index of the hall or cavern with the lowest floor, or None when the mine has none.
pub fn layout(cfg: &MineConfig, models: &HollowModels) -> Option<HollowLayout> // The Hollow's layout in the deepest hall. None when the mine has no hall or no tunnel into it.

rotland/src/hollow/play.rs
pub enum DoorAction { Opened, AlreadyOpen, Refused } // What E at the door did.
pub struct HollowPlay { opened: bool, heart_touched: bool, ending_offered: bool, fade: HeartFade } // The Hollow's saved and running state. `opened` is saved with serde defaults.
HollowPlay::try_door(&mut self, cfg: &HollowConfig, has_keycard: bool, fragments: usize) -> DoorAction // E at the sealed door. `fragments` is the count of mystery fragments found.
HollowPlay::touch_heart(&mut self, cfg: &HollowConfig, mystery: &mut MysteryState) -> Option<String> // E at the heart. Returns the heart line the first time only (starts the white fade).
HollowPlay::tick_fade(&mut self, dt: f32) -> f32 // Steps the white fade by `dt` seconds; returns the overlay alpha (0 to 1).
HollowPlay::fade_done(&self) -> bool // True when the fade is over and the ending choice may open (once per touch).

rotland/src/horse_care_play.rs
pub mod heal
pub const HUNGRY_TOAST: &str // The toast when a gallop is refused for hunger (R52-10). Shown once per hungry spell.
pub struct HorseGround<'a> { wgen: &'a WorldGenerator, physics: &'a PhysicsWorld, ground: &'a dyn Fn(f32, f32) -> f32 } // The ground and the solids a bought horse must fit on (`purchase_spot`).
pub const DEALER_HORSE_ID: u64 // The bought horse's id: one below the wild horse ids, so it never meets a wild herd horse.
pub enum TamedAction { Feed, Bandage, Dead, Saddle, Saddling, Barding, Mount, Toggle } // What E does next to the tamed horse (R52-08 order: feed, saddle, mount, then follow/stay; R52-10
pub fn tamed_action(in_reach: bool, food_in_bag: bool, fed: f32, feed_max: f32, saddle_in_bag: bool, saddled: bool, saddling: bool) -> TamedAction // The E choice next to the tamed horse. (a) feed when food is in the bag, the horse is in reach
pub fn heal_action(in_reach: bool, food_in_bag: bool, bandage_in_bag: bool, hurt: bool, fed_has_room: bool) -> Option<TamedAction> // The heal part of E (R53-09), before the saddle rules: feed when food is in reach and the horse
pub fn tamed_e(sim: &mut HorseSim, inventory: &mut Inventory, dist: f32, feed_range: f32, press: bool) -> (TamedAction, Option<String>) // The E press next to the tamed horse (R52-10): the one function the game calls for E (feed,
pub fn tamed_prompt_for(action: TamedAction, sim: &HorseSim) -> String // The prompt for what E does next to the tamed horse.
pub fn food_in_bag(bag: &Inventory, cfg: &CareConfig) -> bool // True when the bag holds any food the horse eats (`feedRestore` ids).
pub fn horse_map_mark(sim: &HorseSim) -> Option<(Vec2, f32)> // The owned horse's marker for the maps: its position (x, z) and yaw. `None` without a horse.
pub fn dealer_prompt(has_horse: bool, has_saddle: bool, cfg: &CareConfig) -> String // The prompt at the dealer: what E buys now.
pub fn buy_dealer_horse(sim: &mut HorseSim, wallet: &mut Wallet, cand: Vec3, yaw: f32, seed: u64, ground: &HorseGround) -> Result<String, String> // Buys a horse at the dealer (R52-10). The spot is the first free one near `cand` (`purchase_spot`:
pub fn buy_dealer_saddle(sim: &HorseSim, wallet: &mut Wallet, bag: &mut Inventory) -> Result<String, String> // Buys a saddle at the dealer (a `saddle` item for the bag). Needs a horse; refusals come back as text.
pub fn whistle(sim: &mut HorseSim) -> String // The H key: the tamed horse comes to the player (Follow). Once per `whistleCooldownSec`.
pub fn dealer_places(wgen: &WorldGenerator) -> Vec<HorseDealerPlace> // Every town's horse dealer stand, on the ground of the world (one per town with a gun shop).
pub fn has_living_horse(sim: &HorseSim) -> bool // True when the player has a horse that is alive (a dead horse's body does not count: R53-09).
pub fn dealer_in_front(places: &[HorseDealerPlace], player: Vec3, facing: Vec3, range: f32,) -> Option<(&HorseDealerPlace, f32)> // The dealer stand the player faces: the nearest within `range` m, in front (the shopkeeper rule).

rotland/src/horse_care_play/heal.rs
pub const DEAD_TEXT: &str // The refusal for any heal or feed when the horse is dead.
pub fn try_bandage(hp_full: bool, has_item: bool) -> Result<(), &'static str> // A bandage needs a hurt horse and one bandage in the bag. Returns the refusal text otherwise.
pub fn feed(sim: &mut HorseSim, inventory: &mut Inventory) -> Result<String, String> // Feeds the horse. Hungry horses use `try_feed` as before. A full horse that is hurt eats one food
pub fn bandage(sim: &mut HorseSim, inventory: &mut Inventory) -> Result<String, String> // Bandages the horse: one bandage from the bag, `bandageHealHp` back. Returns the toast text.

rotland/src/horse_danger.rs
pub mod notice
pub mod react
pub mod zombie_pass

rotland/src/horse_danger/notice.rs
pub struct NoticeText { hit: String, badly_hurt: String, thrown: String, flee_start: String, flee_end: String, died: String, body_gone: String, fed_heal: String, bandage_heal: String } // The toast texts, one per event. An empty text means no toast.
NoticeText::from_repo() -> Result<Self, String> // Reads the `notices` block of `data/horse_danger.json`. A missing block gives the defaults.
pub fn notices() -> &'static NoticeText // The notice texts, read once. A file that cannot be read falls back to the built-in texts.
pub fn notice_for(event: HorseEvent, cfg: &NoticeText) -> Option<&str> // The toast text for one event, or None when the event has no toast (a hit is too noisy).
pub fn take_notices(events: &mut Vec<HorseEvent>) -> Vec<String> // Empties the event list and returns the toast texts for it, in order.

rotland/src/horse_danger/react.rs
pub fn run(sim: &mut HorseSim, dt: f32, zombies_xz: &[[f32 // Advances the horse's health by `dt`: the flee and body timers, the get-up timer, the throw flag and
pub fn push_events(sim: &mut HorseSim, events: Vec<HorseEvent>) // Appends events to the list, dropping the oldest beyond `MAX_EVENTS`.
pub fn flee_target(horse_xz: [f32 // The point `dist_m` away from the horse, in the direction away from the centre of the zombies
pub fn flee_move(sim: &mut HorseSim, f: &HorseFrame, zombies_xz: &[[f32 // Moves a fleeing horse at gallop speed, turning towards its flee point (`flee_target`). With no
pub fn throw_off(sim: &mut HorseSim, ground: &dyn Fn(f32, f32) -> f32) -> Option<Vec3> // The horse threw its rider (R53-07): the riding phase ends at once (no speed check) and the rider

rotland/src/horse_danger/zombie_pass.rs
pub struct ZombieRead { xz: [f32; 2], dead: bool, attack_damage: f32, attack_cooldown: f32 } // The zombie facts the pass reads (copied out of `Zombie`, so the rule can be tested alone).
pub struct Decision { target: ZombieTarget, damage: f32, near_horse: bool } // What one zombie does about the horse this frame.
pub struct Tally { damage: f32, clear: bool } // Sum of all zombie decisions for one frame.
Tally::add(&mut self, d: Decision)
pub struct Frame { horse_xz: [f32; 2], player_xz: [f32; 2], horse_in_camp: bool, horse_active: bool, dt: f32 } // Inputs that are the same for every zombie this frame.
pub fn decide(z: &ZombieRead, f: &Frame, danger: &DangerConfig, cfg: &TargetConfig) -> Decision // One zombie's decision. The horse is ignored (target Player, no damage) when it is not active.
pub fn apply(danger: &mut HorseHealth, dcfg: &DangerConfig, tally: &Tally, ridden: bool) -> Vec<HorseEvent> // Applies the frame's total damage once (no call when it is 0). Returns the events to queue.
pub fn run(sim: &mut HorseSim, zombies: &mut Zombies, player_xz: [f32 // Runs the pass for this frame: sets every zombie's lure (or clears it), sums the hits, and

rotland/src/horse_ride/breed.rs
pub fn gear() -> &'static HorseGearConfig // The breed numbers, loaded once from `data/horse_gear.json`.
pub fn speed_mul(breed: Breed) -> f32 // Ride speed multiplier of a breed.
pub fn carry_mul(breed: Breed) -> f32 // Saddlebag weight multiplier of a breed.
pub fn apply_carry(sim: &mut HorseSim) // Applies the tamed horse's breed carry to its saddlebags. Safe with no horse (mustang, 1x).

rotland/src/horse_ride/camera.rs
pub fn chase_camera(sim: &HorseSim, riding: &Riding) -> Option<(Vec3, Vec3)> // `(eye, target)` of the chase camera while the player rides the horse, else `None`. A ride picture
pub fn picture_camera(pos: Vec3, yaw: f32, cfg: &RideConfig, cam: CamSide) -> (Vec3, Vec3) // The picture camera for a horse at `pos` facing `yaw`: the same distances as the chase camera,
pub fn chase_for(pos: Vec3, yaw: f32, cfg: &RideConfig) -> (Vec3, Vec3) // The chase camera for a horse at `pos` facing `yaw`.

rotland/src/horse_ride/controls.rs
pub struct RideControls { forward: bool, sprint: bool, walk: bool, turn: f32 } // The keys held this frame, as the riding rules read them.
RideControls::wanted_gait(&self) -> Gait // The gait the held keys ask for (before stamina and hunger).
pub fn read(input: &Input, keys: &game::InputBindings) -> RideControls // Reads the riding keys from the input, with the bindings in `keys`.

rotland/src/horse_ride/drive.rs
pub fn place_setup(dt: f32, view: &mut HorseView, player: Vec3, inventory: &mut Inventory, world: &WorldState) -> Option<(Vec3, f32)> // Runs the setup while it is pending. Returns where the player stands and the yaw to face the horse,
pub fn finish_picture_setup(view: &mut HorseView, riding: &mut Riding) -> bool // After the setup of a ride picture (R52-07b): no scripted run; the rider is on the horse (gaits),
pub fn keep_alive(actors: &mut ActorsState) // Test only: while the scripted run is active, a knocked-down player is got back up at full health,
pub fn script_input(input: &mut Input, ui: &UiState, actors: &ActorsState) -> bool // Holds the run's keys for this frame (before the game update). Returns true while a run is active.

rotland/src/horse_ride/frame.rs
pub fn step_frame(dt: f32, input: &Input, keys: &InputBindings, world: &WorldState, horses: Option<&mut HorseView>, riding: &mut Riding, player: &mut Player,) -> RideEvent // One frame of riding. Does nothing when there is no horse view or no world yet.

rotland/src/horse_ride/mod.rs
pub mod breed
pub mod controls
pub mod drive
pub mod mount
pub mod picture
pub mod rider
pub mod solid_scene
pub mod run
pub mod weapon
pub fn is_busy(riding: &Riding, phase: RidePhase) -> bool // True while the player is on the horse or climbing on or off it. Weapons are locked and the

rotland/src/horse_ride/motion.rs
pub struct RideWorld<'a> { wgen: &'a WorldGenerator, physics: &'a PhysicsWorld, ground: &'a dyn Fn(f32, f32) -> f32 } // The world the ridden horse moves in.
pub enum RideEvent { None, Mounted, GotOff } // What the ride step did this frame.
pub fn frame_ride(dt: f32, controls: RideControls, w: &RideWorld, sim: &mut HorseSim, riding: &mut Riding, player: &mut Player,) -> RideEvent // One frame of riding. Runs the mount or dismount timer, or moves the ridden horse and seats the
pub fn walk(physics: &PhysicsWorld, start: Vec3, velocity: Vec3, dt: f32, blocked: &dyn Fn(Vec2) -> bool, ground: &dyn Fn(f32, f32) -> f32) -> Vec3 // Walks the horse by `velocity * dt` through the physics mover, in sub-steps of at most
pub fn flat_forward(yaw: f32) -> Vec3 // Flat forward of a yaw, in the game's convention: `(-sin yaw, 0, -cos yaw)`.
pub fn flat_right(yaw: f32) -> Vec3 // Flat right of a yaw: forward crossed with up, so a yaw of 0 faces -Z with +X on the right.
pub fn water_depth(wgen: &WorldGenerator, x: f32, z: f32, ground_y: f32) -> f32 // Metres of water over the ground at `(x, z)` (0 on dry land). Lakes first, then rivers.
pub fn terrain_blocked(wgen: &WorldGenerator, p: Vec2, ground_y: f32, max_wade_m: f32) -> bool // The terrain rule for the ridden horse at `p` (ground height `ground_y`), shared with the scripted

rotland/src/horse_ride/mount.rs
pub enum RidePhase { Off, Mounting, Dismounting } // The mount or dismount in progress. `Off` means the rider is steady (on the horse or on foot).
RidePhase::is_busy(self) -> bool // True while the rider is climbing on or off: the controls are locked.
pub fn request_mount(sim: &mut HorseSim, dist_m: f32) -> Result<(), &'static str> // Starts a mount when E is pressed beside a saddled, stopped horse. Returns the refusal text otherwise.
pub fn request_dismount(sim: &mut HorseSim) -> Result<(), &'static str> // Starts getting off when E is pressed on the horse. Returns the refusal text when it is too fast.

rotland/src/horse_ride/picture.rs
pub enum CamSide { Side, Front, Back } // Camera side for a ride picture: beside the horse, in front of it or behind it.
pub struct RidePicture { gait: Gait, cam: CamSide, mid_mount: bool, solid: bool } // The pose a picture holds: the gait the horse keeps, the camera side, and whether the rider is
pub fn controls_for(gait: Gait) -> RideControls // The keys a gait is ridden with (W, W + Shift, W + C), as the real controls would read them.

rotland/src/horse_ride/rider.rs
pub fn saddle_world(model: Mat4, skin_joint: Mat4, rest_joint: Mat4) -> Mat4 // World matrix of the saddle frame for one frame. `model` is the horse's transform, `skin_joint` the
pub fn rider_world(saddle: Mat4, cfg: &RideConfig) -> Mat4 // World matrix of the rider's body (its root, at the feet) for a saddle frame from `saddle_world`.

rotland/src/horse_ride/route_plan.rs
pub struct Terrain<'a> { blocked: &'a dyn Fn(Vec2) -> bool, ground: &'a dyn Fn(Vec2) -> f32 } // The terrain the planner reads: where the horse may not stand, and the ground height.
pub fn edge_ok(a: Vec2, b: Vec2, max_grade: f32, t: &Terrain) -> bool // True when the straight walk from `a` to `b` is legal for the horse.
pub fn plan_route(from: Vec2, to: Vec2, max_slope_deg: f32, t: &Terrain) -> Option<Vec<Vec2>> // A route from `from` to within `GOAL_M` of `to`, as waypoints (the first is near `from`). `None`

rotland/src/horse_ride/run.rs
pub enum RunPhase { Mount, Ride, GetOff, Done } // What the run is doing now.
pub struct Plan { forward: bool, sprint: bool, walk: bool, turn_left: bool, turn_right: bool, press_e: bool } // The keys the run holds this frame.
pub struct RideRun { phase: RunPhase, elapsed: f32, phase_elapsed: f32, town: Vec2, stats: RideStats, fail: Option<String>, reported: bool, plan: Plan, last_pos: Option<Vec3>, best_dist: f32, best_at: f32, press_timer: f32, stall_from: Option<Vec3>, stall_at: f32, avoid_left_s: f32, avoid_left: bool, avoids: u32, limit_s: f32, route: Option<Vec<Vec2>>, wp: usize, route_tried: bool } // One scripted ride run.
RideRun::new(town: Vec2) -> Self // A run that starts with the mount, towards `town`.
RideRun::failed(reason: &str) -> Self // A run that ends at once with `reason` (the setup could not start it).
RideRun::is_done(&self) -> bool // True once the run has ended (passed or failed).
RideRun::ensure_route(&mut self, from: Vec2, plan: &dyn Fn(Vec2, Vec2) -> Option<Vec<Vec2>>) // Plans the route once, from the horse's position on the first frame. No route ends the run.
RideRun::step(&mut self, dt: f32, sim: &HorseSim, mounted: bool, cfg: &RideConfig, wet: &dyn Fn(Vec3) -> (bool, bool)) -> Plan // One frame of the route: updates the stats from the horse's state, moves the phase on, and
RideRun::report(&self) -> Vec<String> // The result lines for the console: the stats line, then `horse ride: PASS` or `horse ride: FAIL: why`.

rotland/src/horse_ride/run_route.rs
pub struct Steer { turn_left: bool, turn_right: bool } // The run's keys for one frame: what to hold, not what was pressed.
pub fn steer(pos: Vec3, yaw: f32, target: Vec2, offset_rad: f32, dead_rad: f32) -> Steer // Sets the turn keys so the horse faces `target` plus `offset_rad` (a positive offset is a left
pub fn route_keys(stamina: f32, now: Gait, walk_below: f32, gallop_at: f32) -> (bool, bool) // The gait the route asks for, from the stamina and the gait it is in now. Walk while the
pub fn wrap_angle(a: f32) -> f32 // An angle in -PI..PI.
pub fn wet_state(wgen: &world::WorldGenerator, pos: Vec3, wade_m: f32) -> (bool, bool) // The building and water state at a horse position, for the stats: (indoors, standing in water
pub fn plan_for(wgen: &world::WorldGenerator, from: Vec2, to: Vec2, cfg: &RideConfig) -> Option<Vec<Vec2>> // The run's route from `from` to `to` over the ridden horse's terrain rules (R52-11).
pub fn nearest_town(wgen: &world::WorldGenerator, from: Vec2) -> Option<Vec2> // The nearest town centre to `from` (the run's goal), if the world has any towns.
pub fn dead_rad(cfg: &RideConfig) -> f32 // The dead zone for steering, in radians, from the config.

rotland/src/horse_ride/run_stats.rs
pub struct RideStats { teleports: u32, building_frames: u32, water_frames: u32, min_stamina: f32, dismounted: bool, reached: bool } // The numbers the run reports.
pub fn verdict(s: &RideStats, seconds: f32, limit_s: f32, fail: Option<&str>) -> Result<(), String> // The verdict on a finished run: `Err` names the first rule that failed.

rotland/src/horse_ride/solid_scene.rs
pub fn solid_scenery(horse: Vec3, yaw: f32, ground: &dyn Fn(f32, f32) -> f32) -> Vec<(&'static str, Vec3, f32)> // The props of the solid scene as (pack model, position, yaw). The fence is two `fence_wood_section`s

rotland/src/horse_ride/tests_care.rs

rotland/src/horse_ride/tests_run.rs

rotland/src/horse_ride/tests_solid.rs

rotland/src/horse_ride/tests_wade.rs

rotland/src/horse_ride/weapon.rs
pub fn saddle_text() -> &'static RidingWeaponText // The notice texts, loaded once from `data/riding_weapons.json` (defaults if the file is missing).
pub fn saddle_refusal_for(riding_horse: bool, kind: &str, two_handed: bool, text: &RidingWeaponText) -> Option<String> // The notice to show when the rider tries `kind` from the saddle, or `None` when it is allowed.
pub fn saddle_notice(riding_horse: bool, def: Option<&WeaponDef>) -> Option<String> // The saddle notice for the equipped weapon (`None` when no weapon, or when it is allowed).
pub fn upper_action(kind: &str, is_gun: bool, fired_or_swing: bool) -> RideUpperAction // The upper-body action from the saddle: a gun while it fires or aims, a melee weapon while it swings.
pub fn mounted_cfg() -> &'static MountedSwingConfig // The mounted swing numbers, loaded once from `data/horse_gear.json`.
pub fn mounted_swing(riding_horse: bool, weapon: Option<&WeaponDef>, rider: glam::Vec3, already_hit: &[u64], zombies: &mut crate::zombies::Zombies,) -> u32 // The mounted melee swing (V10 V7): left click while riding with a one-handed melee weapon hits
pub fn upper_active(is_gun: bool, aimed: bool, just_fired: bool, swinging: bool) -> bool // Whether the upper-body action is active this frame (R53-08 fix). A gun counts only while it is aimed

rotland/src/horse_save.rs
pub const KEY: &str // The key in `systems.extra`.
pub const BAGS_KEY: &str // The key of the saddlebag contents inside the horse save (only written when not empty).
pub fn bags_extra(bags: &Inventory) -> Option<Value> // The saddlebag contents for the save: `None` when the bags are empty (no key is written).
pub fn bags_restore(extra: Option<&Value>, bags: &mut Inventory) // Replaces the saddlebag contents with the saved ones. Missing key (old save or new game) = empty.
pub fn to_extra(sim: &HorseSim) -> Value // The save value: the tamed horse (none, or one) and the wild uids of tamed horses.
pub fn restore(sim: &mut HorseSim, extra: Option<&Value>, ground: &dyn Fn(f32, f32) -> f32) // Replaces every horse state with the saved one (or with none when `extra` is missing: an old save

rotland/src/horse_tame_play.rs
pub mod follow
pub mod prompt
pub mod run
pub mod scare_drive
pub mod scare_run
pub enum TestPose { Approach, Feed, Follow, Stay, Tame, Scare } // Horse-test poses the flags set up once the herds exist (`--horse=approach|feed|follow|stay|tame`).
pub struct TameSession { states: HashMap<u64, WildTameState>, approached: Option<u64>, scared_now: HashSet<u64>, scare_src: Vec<(u64, Vec3)>, run: Option<run::TameRun>, scare: Option<scare_run::ScareRun>, pending_pose: Option<TestPose>, pending_wait: f32 } // Taming progress and the scripted run (R51-06b). Lives inside `HorseSim` (`sim.tame`).
pub fn scare_seen(sim: &HorseSim, blocked: &dyn Fn(f32, f32) -> bool) -> Vec<scare_run::Seen> // Planar distance (the horses and the player share the ground).
pub fn flat_dist(a: Vec3, b: Vec3) -> f32
pub fn nearest_wild(sim: &HorseSim, player: Vec3, range: f32) -> Option<(u64, f32)> // The nearest live wild horse within `range` of `player`: its id and distance.
pub fn horse_name(coat_idx: u8) -> String // Name of a tamed horse until R52 adds names: its coat, e.g. "Bay horse".
pub fn pre_step(sim: &mut HorseSim, f: &HorseFrame) -> Option<u64> // Runs the taming rules before the herd step. Returns the wild id of a horse tamed this frame,
pub fn taming_pre(sim: &mut HorseSim, player: Vec3, pc: PlayerHorseState, dt: f32) -> Option<u64> // The taming rules before the herd step, with plain inputs (the tests use this).
pub fn post_step(sim: &mut HorseSim, player: Vec3) // Runs after the herd step: a herd scared this frame scares its horses that have a taming state
pub fn feed_nearest(sim: &mut HorseSim, player: Vec3, bag: &mut Inventory) -> Option<Result<String, &'static str>> // What a press of E does to a wild horse in feed range: `None` when no horse is in range,

rotland/src/horse_tame_play/follow.rs
pub fn tamed_blocked(wgen: &WorldGenerator, x: f32, z: f32) -> bool // True where the tamed horse must not walk: inside a lake or river, or in a building.
pub fn surface_ok(player_y: f32, ground_y: f32, indoors: bool, in_boat: bool) -> bool // True when the player stands where a horse may come: outdoors, in no boat, and at ground level.
pub fn free_spot(f: &HorseFrame, cand: Vec3) -> Option<Vec3> // A ground point near `cand` where a 2.4 m horse fits: dry, outdoors, flat under its footprint,
pub fn purchase_spot(wgen: &WorldGenerator, physics: &PhysicsWorld, ground: &dyn Fn(f32, f32) -> f32, cand: Vec3) -> Option<Vec3> // A ground point near `cand` where a bought horse may appear (R52-10): the same rules as `free_spot`
pub fn drawn_clip(gait: &str, measured_mps: f32, cfg: &HorseConfig) -> &'static str // The clip to draw: the gait clip, but a horse that is blocked (moving much slower than its gait)
pub fn horse_mover() -> CharacterMover // The collision body the tamed horse walks with (`follow_step` gives the wish, this walks it).
pub fn slide_xz(old: Vec2, wish: Vec2, blocked: &dyn Fn(Vec2) -> bool) -> Vec2 // The planar position a horse moves to, with the edges handled. A wish that enters a blocked spot
pub fn step_tamed(sim: &mut HorseSim, f: &HorseFrame) // Steps the tamed horse one frame. It waits (idle) while the player is underground, up a tower,
pub fn move_tamed(sim: &mut HorseSim, f: &HorseFrame, old_pos: Vec3, wish: Vec3) // Walks the tamed horse from `old_pos` by the wish (m/s): the mover stops at solids, the edges of

rotland/src/horse_tame_play/prompt.rs
pub struct TrustBar { trust: f32, feeds: u32, feeds_needed: u32 } // What the trust bar shows: the wild horse the player is near, with its trust and feeds.
pub fn trust_bar(sim: &HorseSim, player: Vec3) -> Option<TrustBar> // The trust bar for the nearest wild horse with taming progress within `hudShowRangeM`. No bar once
pub fn health_line(hp: f32, max: f32) -> String // The horse's health as a prompt line (R53-09), rounded: "Horse health: 45/100".
pub fn health_text(sim: &HorseSim) -> String // The health text for the HUD strip and far prompts: the health line, or "Your horse is dead".
pub fn with_health(prompt: String, sim: &HorseSim) -> String // A prompt with the health line under it. A dead horse's prompt already says so, so it stays as is.
pub enum HorseSlot { None, Tamed, Wild, AlreadyHorse } // Which horse, if any, the E key is for this frame.
pub fn horse_slot(near_tamed: bool, near_wild: bool, tamed_exists: bool, other_prompt: bool, e_used: bool, busy: bool) -> HorseSlot // Horses come LAST in the E order: only when nothing else is showing and E is still unused.
pub fn first_food(bag: &Inventory, cfg: &HorseConfig) -> Option<String> // The food the horse eats first from the bag (`foodItems` order), if the bag has any.
pub fn food_label(item: &str) -> String // "apple" -> "Apple".
pub fn wild_prompt(state: &WildTameState, food: Option<&str>, feeds_needed: u32) -> String // The prompt for a wild horse in feed range (the reason it can't eat is shown instead of "[E]").
pub fn tamed_prompt(mode: HorseMode) -> &'static str // The prompt for the tamed horse in reach: the action E does now.
pub fn tamed_toggle_toast(mode: HorseMode) -> &'static str // The short message after E switches the tamed horse's mode.
pub fn feed_toast(item: &str, feeds: u32, feeds_needed: u32) -> String // The message after a horse ate: the feeds so far out of the feeds needed.

rotland/src/horse_tame_play/run.rs

rotland/src/horse_tame_play/run/consts.rs
pub const PASS_MIN_S: f32 // The `--horse=tame` pass rules (the owner's 1-2 minute visit, 3 feeds, the horse follows 15 m).
pub const PASS_MAX_S: f32
pub const FOOD_NEEDED: u32
pub const FOLLOW_NEED_M: f32 // The horse must follow the player this far for the run to pass.
pub const START_APPLES: u32 // The run gives this much apple food at the start (more than the 3 it needs).
pub const RUN_LIMIT_S: f32 // How long the tame run may take before it gives up.
pub const STAND_M: f32 // How far the crouched player stands from the horse to feed it (inside the 2.5 m feed range).
pub const POSE_DIST_M: f32 // The distance the tame pose stands from a real horse.
pub const HOME_NEAR_M: f32 // The home pass rule: within this many metres of the player, inside the camp's clear zone, in time.
pub const HOME_LIMIT_S: f32 // Time limit of the home run.
pub const HOME_START_OUTSIDE_M: f32 // How far outside the clear zone the home run starts.

rotland/src/horse_tame_play/run/helpers.rs
pub fn food_count(bag: &Inventory, food: &[String]) -> u32 // The food items in the bag (the scripted run counts what it used from this).

rotland/src/horse_tame_play/run/home_route.rs
pub struct HomeRoute { start: Vec3, yaw: f32, waypoints: Vec<Vec2>, camp: Vec2, clear_m: f32 } // Where the home run starts and where it walks: 40 m outside the clear zone, on the line through
pub fn home_route(wgen: &world::WorldGenerator, ground: &dyn Fn(f32, f32) -> f32) -> Option<HomeRoute> // Computes the home route from the first settlement (the real gate of the camp's walls).
pub fn start_home(sim: &mut HorseSim, route: &HomeRoute, ground: &dyn Fn(f32, f32) -> f32) // Starts the home run: a tamed horse three metres to the player's side, and the run.

rotland/src/horse_tame_play/run/input.rs
pub fn script_input(input: &mut Input, dt: f32, ui: &UiState, actors: &mut ActorsState, play: &PlaySide) // The scripted driver: called once per frame before the game update. It turns the run's plan into
pub fn aim_input(input: &mut Input, target: f32, yaw: f32) // Turns the view towards `target` (Godot yaw) with the mouse, as a real player would.

rotland/src/horse_tame_play/run/place.rs
pub fn place_pose(pose: TestPose, sim: &mut HorseSim, player: Vec3, player_yaw: f32, bag: &mut Inventory, ground: &dyn Fn(f32, f32) -> f32,) -> Option<(Vec3, f32)> // Places the player for a tame test pose and sets up what it needs. `None` when no real horse is

rotland/src/horse_tame_play/run/plan.rs
pub enum RunKind { Tame, Home }
pub enum RunPhase { Approach, Feed, Follow, Home, Done }
pub struct Plan { forward: bool, crouch: bool, press: bool, aim: Option<f32> } // What the player does this frame: the keys and the turn. The driver turns this into input.

rotland/src/horse_tame_play/run/report.rs
TameRun::abort(&mut self, why: &str) // Ends the run as a failure (the player was downed or died during it).
TameRun::verdict(&self) -> Result<(), String> // The pass rules for a finished run, checked in order (the first failure is the reason).
TameRun::report(&self) -> Vec<String> // The report lines for stdout (the PASS / FAIL line is the last one).

rotland/src/horse_tame_play/run/tame_run.rs
pub struct TameRun { kind: RunKind, elapsed: f32, phase: RunPhase, wild_id: u64, wild_uid: u64, food_start: u32, food_left: u32, tame_secs: Option<f32>, trust: f32, feeds: u32, follow_m: f32, last_horse: Option<Vec3>, walk_dir: Vec2, twin_gone: bool, max_speed: f32, speed_sample: Option<(f32, Vec3)>, waypoints: Vec<Vec2>, camp: Vec2, clear_m: f32, teleports_at_start: u32, teleports: u32, home_secs: Option<f32>, home_gap: f32, fail: Option<String>, reported: bool } // The state of one scripted run.
TameRun::new(wild_id: u64, wild_uid: u64, food_start: u32) -> Self
TameRun::home(waypoints: Vec<Vec2>, camp: Vec2, clear_m: f32, teleports: u32) -> Self // The home run: the tamed horse is already with the player; the gate and the camp centre are

rotland/src/horse_tame_play/run/update.rs
TameRun::update(&mut self, sim: &mut HorseSim, player: Vec3, bag: &Inventory, dt: f32) -> Plan // One frame of the run's decisions, from the state before this frame's input.

rotland/src/horse_tame_play/scare_drive.rs
pub fn script_input(input: &mut Input, dt: f32, ui: &UiState, actors: &mut ActorsState) -> bool // Drives the scare run for this frame. Returns `false` when no scare run is active.
pub fn start(seen: &[super::scare_run::Seen], player: Vec3) -> ScareRun // Starts a scare run once the herd is placed (its horses are the ones near the start).

rotland/src/horse_tame_play/scare_run.rs
pub const SPRINT_MAX_S: f32 // Longest a sprint may last before the run stops it (the herd should run well before this).
pub const WATCH_AFTER_STOP_S: f32 // Time after the player stops that the run still watches the herd.
pub const STOP_NEAR_M: f32 // The run stops the sprint when the player is this close to the herd centre.
pub const CALM_LIMIT_S: f32 // Pass rule: nobody still fleeing this long after the player stops.
pub const MAX_DIST_M: f32 // Pass rule: no horse goes further than this from its first spot.
pub const MIN_SPACING_M: f32 // Pass rule: horses keep at least this far apart.
pub const MAX_SPEED_MPS: f32 // Pass rule: no horse moves faster than this in one frame (the brief: 9 m/s x dt x 1.1).
pub const STEP_SLACK: f32
pub struct ScarePlan { forward: bool, sprint: bool, aim: Option<f32> } // What the player does this frame in the scare run.
pub enum ScarePhase { Sprint, Watch, Done }
pub struct Seen { id: u64, pos: Vec3, fleeing: bool, rearing: bool, dead: bool, blocked: bool } // One horse as the run sees it this frame.
pub struct ScareMetrics { horses: usize, reared: usize, fled: usize, living_unfled: usize, calm_after_stop_s: Option<f32>, fleeing_at_end: usize, longest_m: f32, max_step_m: f32, max_step_excess: f32, min_spacing_m: f32, blocked_hits: u32, stopped: bool, fail: Option<String> } // Everything the verdict needs. Filled by `ScareRun::sample`.
pub fn verdict(m: &ScareMetrics) -> Result<(), String> // The pass rules of the brief, as a pure check. `Ok(())` only when every rule holds.
pub struct ScareRun { elapsed: f32, phase: ScarePhase, start_ids: Vec<u64>, herd_center: Vec2, stop_at: Option<f32>, last_flee_after_stop: Option<f32>, tracks: HashMap<u64, Track>, metrics: ScareMetrics, reported: bool } // The state of one scare run.
ScareRun::new(start: &[Seen], player: Vec3) -> Self
ScareRun::plan(&mut self, player: Vec3, dt: f32, any_fleeing: bool) -> ScarePlan // The keys for this frame (called before the game update).
ScareRun::sample(&mut self, seen: &[Seen], dt: f32) // Records this frame's horses after the game update. `dt` is the frame time.
ScareRun::finish(&mut self, fail: Option<String>)
ScareRun::report(&self) -> Vec<String> // The result lines for the console, the last one `PASS` or `FAIL: <reason>`.

rotland/src/horse_view.rs
pub struct HorseFrame<'a> { dt: f32, player: Vec3, pc: PlayerHorseState, camera_forward: Vec3, on_surface: bool, ridden: bool, wgen: &'a WorldGenerator, ground: &'a dyn Fn(f32, f32) -> f32, physics: &'a PhysicsWorld, mover: CharacterMover } // What the horses need from the frame: the player, the ground and the physics (R51-06b).
pub const FIRST_HORSE_ID: u64 // Horse ids start here: after the animals (`1 << 32`) and far from the zombies (they count up from 100).
pub struct HorseView { sim: HorseSim, place: HerdPlaceConfig, looks: Vec<Look>, look_index: HashMap<&'static str, usize>, blends: HashMap<u64, ClipBlend>, ride_pending: Option<f32>, ride_run: Option<crate::horse_ride::run::RideRun>, e_hold: crate::storage_hold::HoldKey }
pub fn walk_tamed(sim: &mut HorseSim, f: &HorseFrame) // The tamed horse's walk step. It does not run while the owner rides the horse (R52-07a): the
HorseView::new(device: &wgpu::Device, pack: &pack::ModelPack) -> Result<Self, String> // Loads the configs and the four coat models. A model missing from the pack is skipped (logged).
HorseView::update(&mut self, f: &HorseFrame) // One frame: refreshes the herd spots when the player has moved, runs the taming rules before
HorseView::start_scare(&mut self, player: Vec3, wgen: &WorldGenerator) // `--horse=scare`: starts the scare run with the horses near the player (R51-07).
HorseView::sample_scare(&mut self, wgen: &WorldGenerator, dt: f32) // `--horse=scare`: records the horses after this frame's step (R51-07).
HorseView::reset_spots(&mut self) // Forgets the spot list (after a teleport or a load), so the next update rebuilds it.
HorseView::spawn_pose_coats(&mut self, anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) // `--horse=coats`: the four coats in a line across the view from `anchor`.
HorseView::spawn_pose_clips(&mut self, anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) // `--horse=clips`: eight horses in a row, each playing one clip (R51-07).
HorseView::saddle_world(&self) -> Option<Mat4> // World matrix of the tamed horse's `saddle` joint this frame (R52-07b): the rider and the saddle
HorseView::pose(&self, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every drawn horse's skin matrices to `bones` and returns one batch per model.

rotland/src/horse_view/blend.rs
pub const BLEND_SECONDS: f32
pub const REACT_BLEND_SECONDS: f32
pub const DIE_BLEND_SECONDS: f32
pub fn blend_seconds(clip: &str) -> f32 // How long the blend into `clip` lasts.
pub fn ease(t: f32) -> f32 // Smoothstep: starts and ends slowly. `t` is clamped to 0..1.
pub fn blend_into(from: &[Local], to: &[Local], w: f32, out: &mut Vec<Local>) // Blends `from` into `to` by `w` (after easing is applied by the caller) into `out`.
pub struct Pose<'a> { clip: &'a str, clock: f32, phase: f32, from: Option<&'a [Local]>, elapsed: f32, seconds: f32 } // What one horse is showing: its clip and clock, and the pose it is blending away from.
pub fn drawn_local(rig: &Rig, clips: &[Clip], p: Pose<'_>, scratch: &mut Vec<Local>, out: &mut Vec<Local>) // The local pose a horse shows now: its clip, or the blend from the pose it was showing.
pub struct ClipBlend { clip: String, clock: f32, phase: f32, from: Option<Vec<Local>>, elapsed: f32, seconds: f32 } // One horse's blend state between frames.
ClipBlend::pose(&self) -> Pose<'_>
pub fn step_blend(prev: Option<ClipBlend>, rig: &Rig, clips: &[Clip], clip: &str, clock: f32, phase: f32, dt: f32) -> ClipBlend // This frame's blend state for one horse. A changed clip starts a blend from the pose on screen

rotland/src/horse_view/blocked.rs
pub fn blocked_at(wgen: &WorldGenerator, x: f32, z: f32) -> bool // True where a horse can't stand. Does NOT cover trees, rocks, fences, cars, props or player walls.

rotland/src/horse_view/care_tick.rs
HorseSim::tick_care(&mut self, dt: f32, ridden: bool) // Ticks the tamed horse's fed and the saddling pause. `ridden` is true while the rider is on it, and a gallop

rotland/src/horse_view/clips.rs
pub fn is_one_shot(name: &str) -> bool // True for clips that play once (`rear`, `hurt`, `die`).
pub fn pick_clip<'a>(names: &[String], wanted: &'a str) -> Option<&'a str> // The clip to play: `wanted` if the model has it, else `idle`, else `None` (draw the rest pose).
pub fn loop_time(clock: f32, duration: f32, phase: f32) -> f32 // Time into a looping clip: the clock plus the horse's phase, wrapped to the clip length.
pub fn one_shot_time(clock: f32, duration: f32) -> f32 // Time into a one-shot clip: starts at 0 and holds the last frame.
pub fn clip_time(name: &str, clock: f32, duration: f32, phase: f32) -> f32 // Time into a clip for its kind: one-shot clips start at 0, looping clips wrap with the phase.
pub fn danger_clip(dead: bool, fleeing: bool, flee_s: f32, hurt_cd: f32) -> Option<&'static str> // The clip a hurt or dead horse shows (R53-07), or None to keep the gait clip: `die` when dead,
pub fn phase_of(uid: u64) -> f32 // Spreads horses over their loops: the phase is 0..1 from the horse's uid, so a herd does not move in step.

rotland/src/horse_view/clips_pose.rs
pub const SHOW_CLIPS: [&str // The clips shown, one per horse, in line order (the three one-shot clips hold their last frame).
pub fn spawn_pose_clips(anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) -> Vec<DrawHorse> // Eight horses in a line through `anchor`, across `view_dir`, side on to the camera. Horse `i`

rotland/src/horse_view/coats.rs
pub const COAT_SPACING_M: f32 // Distance between neighbouring horses in the line (body is 2.4 m long).
pub fn spawn_pose_coats(anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) -> Vec<DrawHorse> // Four horses (bay, chestnut, black, dapple) in a line through `anchor`, across the view direction

rotland/src/horse_view/config.rs
pub fn herd_step_config(cfg: &HorseConfig) -> Result<HerdStepConfig, String> // Herd settings from `data/horse_herds.json`, with the 13 values shared with `horse.json` copied

rotland/src/horse_view/hit.rs
pub const MELEE_RADIUS_M: f32 // Melee reach radius: half the 2.4 m body.
pub fn facing(yaw: f32) -> Vec3 // Unit facing of a horse with yaw `yaw` (Godot convention: forward = (-sin yaw, 0, -cos yaw)).
pub fn horse_gun_targets(id: u64, feet: Vec3, yaw: f32) -> Vec<GunTarget> // One gun target per sphere, all with the horse's id.
pub fn horse_melee_target(id: u64, feet: Vec3) -> MeleeTarget // The melee target of a horse: a circle of `MELEE_RADIUS_M` around its feet.
pub fn sphere_centres(feet: Vec3, yaw: f32) -> Vec<(Vec3, f32)> // Sphere centres in world space for a horse (tests).

rotland/src/horse_view/sim.rs
pub const SPOT_REFRESH_M: f32 // Rebuild the spot list after the player has moved this far.
pub struct PlayerHorseState { crouch: bool, sprint: bool, speed: f32 } // The player's state that scares horses.
pub struct DrawHorse { key: u64, model: &'static str, position: Vec3, yaw: f32, clip: String, clock: f32, phase: f32 } // One horse to draw this frame.
pub const TAMED_KEY: u64 // Draw key of the tamed horse (wild horse ids start at `FIRST_HORSE_ID`, far below this).
pub const SHOWCASE_KEY: u64 // Draw keys of the showcase horses: `SHOWCASE_KEY - index`.
pub struct HorseSim { config: HorseConfig, herds: HorseHerds, tamed: Option<TamedHorse>, care: HorseCare, bags: Inventory, whistle_cooldown: f32, saddling: Option<f32>, hungry_gallop_refused: bool, hungry_toasted: bool, care_cfg: CareConfig, ride: RideState, ride_cfg: RideConfig, ride_phase: RidePhase, ride_picture: Option<RidePicture>, danger: HorseHealth, danger_cfg: DangerConfig, pen_return: Option<HorseMode>, danger_events: Vec<HorseEvent>, throw_pending: bool, zombie_clear: bool, getup_s: f32, tamed_wild_ids: HashSet<u64>, last_scared: Vec<u64>, tame: TameSession, shots: Vec<(Vec3, f32)>, hits: Vec<u64>, clip_override: HashMap<u64, &'static str>, tamed_draw_clip: String, tame_teleports: u32, tamed_steps: u32, noises: Vec<(Vec3, f32)>, clocks: HashMap<u64, (String, f32)>, tamed_clock: (String, f32), showcase: Vec<DrawHorse>, time: f32, refreshed_at: Option<Vec2> } // The herds and everything the view needs, minus the GPU parts.
HorseSim::new(config: HorseConfig, step: HerdStepConfig) -> Self
HorseSim::begin_noises(&mut self, combat: &[(Vec3, f32)], screams: &[Noise]) // The noises the horses hear this frame: the combat noises plus the zombie-list noises (car and
HorseSim::apply_breed_carry(&mut self, carry_mul: f32) // Sets the saddlebag weight limit for a breed's carry multiplier (V10 V7). The slot count stays
HorseSim::reset_spots(&mut self) // Forces the next `needs_refresh` to be true (after a teleport or a load).
HorseSim::needs_refresh(&self, player: Vec3) -> bool
HorseSim::refresh(&mut self, spots: &[HerdSpot], player: Vec3) // Syncs the herds with the spots near the player. Tamed wild uids are skipped.
HorseSim::step(&mut self, dt: f32, player: Vec3, pc: PlayerHorseState, ground: &dyn Fn(f32, f32) -> f32, blocked: &dyn Fn(f32, f32) -> bool,) // Steps the herds one frame without any solid props (no physics world). Used by the tests;
HorseSim::step_in_world(&mut self, dt: f32, player: Vec3, pc: PlayerHorseState, ground: &dyn Fn(f32, f32) -> f32, blocked: &dyn Fn(f32, f32) -> bool, physics: &PhysicsWorld, body: &CharacterMover,) // Steps the herds one frame: wild horses are stopped by the solids of `physics` (R52-05).
HorseSim::drawn_wild_clip(&self, id: u64, herd_clip: &str) -> String // The clip a wild horse shows: the eating override, else the herd's own clip.
HorseSim::draws(&self) -> Vec<DrawHorse> // Every horse to draw: wild herd horses (dead ones while their body is still there), the tamed
HorseSim::set_showcase(&mut self, draws: Vec<DrawHorse>) // Sets the pose showcase (`--horse=coats`). Empty clears it.
HorseSim::wild_gun_targets(&self) -> Vec<GunTarget> // Gun targets of the live wild horses (the tamed horse is never a target).
HorseSim::wild_melee_targets(&self) -> Vec<MeleeTarget>
HorseSim::hit_wild(&mut self, id: u64, damage: f32, knockback: Vec3) -> bool // Damage to a wild horse. `knockback` points away from the shooter. True when it died now.
HorseSim::horse_count(&self) -> usize // Live wild horses (dead bodies not counted).
HorseSim::herd_count(&self) -> usize // Herds with at least one live horse.

rotland/src/horse_view/tamed.rs
HorseSim::promote_wild(&mut self, id: u64, name: String) -> bool // Takes a live wild horse out of its herd and makes it the tamed horse. Its position, yaw and
HorseSim::reset_horses(&mut self) // Forgets every horse state a save or a new game replaces: the tamed horse, the tamed uids,
HorseSim::push_shot(&mut self, pos: Vec3, radius: f32) // Records a gunshot's noise (centre and radius) for this frame's taming rules.
HorseSim::clear_frame_events(&mut self) // Clears the one-frame shot and hit lists (called at the end of each horse frame).
HorseSim::live_wild(&self, id: u64) -> Option<&game::horse_herds::WildHorse> // The live wild horse with this id, if any (dead bodies excluded).
HorseSim::wild_uid_alive(&self, wild_uid: u64) -> bool // True while some wild horse with this wild uid is still in a herd.
HorseSim::apply_danger_clip(&mut self) // Shows the clip the tamed horse's health asks for (R53-07): die, rear, hurt or gallop away.

rotland/src/hospital/draw.rs
HospitalWorld::draw_items(&self, info: &HospitalFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> // Draw items for the blocks drawn this frame.
pub fn to_vertices(m: &HospitalBlockMesh) -> Vec<ColorVertex> // Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal

rotland/src/hospital/inside.rs
pub fn lamp_on(cfg: &HospitalConfig, index: usize, time: f32) -> bool // Whether lamp `index` is lit at `time`. `flickerShare` of the lamps blink off now and then.
pub fn nearest(lamps: &[(usize, SpotLight)], at: Vec3, count: usize) -> Vec<SpotLight> // The `count` nearest lamps (ties keep their order), nearest first.
HospitalWorld::frame_info(&self, camera: Vec3, time: f32) -> HospitalFrameInfo // The frame's hospital answer: inside mode, the visible blocks, the lamps and the dark numbers.
HospitalWorld::note_frame(&mut self, info: &HospitalFrameInfo, player: Vec3) // Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.

rotland/src/hospital/mod.rs
pub mod zombies
pub const HOSPITAL_SAVE_ID: &str // Extra-systems save id for the hospital zombie dead map (V10 PD).
pub struct HospitalBlock { bounds: (Vec3, Vec3), parts: Vec<usize>, render: Option<HospitalBlockMesh>, gpu: Option<GpuMesh>, collider_pos: Vec<[f32; 3]>, collider_tris: Vec<[u32; 3]>, handle: Option<ColliderHandle> } // One hospital block: its world box, the parts it touches, the render mesh until uploaded, the GPU
pub struct HospitalWorld { cfg: HospitalConfig, inside: crate::inside_world::InsideWorld, site: HospitalSite, seed: i32, blocks: Vec<HospitalBlock>, props: props::HospitalProps, lamps: Vec<SpotLight>, dark: Option<Arc<SubwayDarkConfig>>, crates: Vec<LootSpot>, frame: HospitalStats, zombies: zombies::HospitalZombieRuntime } // The hospital of this world: its layout, where it stands, its blocks, props and zombie state.
HospitalWorld::start(world_gen: &WorldGenerator, seed: i32) -> Option<Self> // Builds this world's hospital. None when data/hospital.json cannot be read or the world has no
HospitalWorld::load_save(&mut self, value: &serde_json::Value) // The finished blocks (for tests and checks).
HospitalWorld::blocks(&self) -> &[HospitalBlock]
HospitalWorld::inside(&self) -> &crate::inside_world::InsideWorld // The hospital's inside world (entry #2 of data/inside_worlds.json).
HospitalWorld::crates(&self) -> &[LootSpot] // The loot containers inside (for the crate interaction).
HospitalWorld::crates_near(&self, at: Vec3, max_m: f32) -> Vec<LootSpot> // The loot containers within `max_m` of a world point.
HospitalWorld::local_to_world(&self, local: Vec3) -> Vec3 // Hospital-local metres to world metres (the story notes use it, V10 P3 RB).
HospitalWorld::view_state(&self, camera: Vec3) -> InsideView // Where the camera is in the hospital (see `classify`).
HospitalWorld::zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) // Zombie activation: whether `at` is in inside mode and the graph hops from its room to every
HospitalWorld::tick_zombies(&mut self, z: &mut crate::zombies::Zombies, physics: &PhysicsWorld, day: u32, player: Vec3, play: &mut crate::app::state::PlaySide,) // Steps the zombies inside. Call while the hospital exists.
HospitalWorld::floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> // The floor under a world point (the first solid surface straight down), or None.
HospitalWorld::pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) // Takes in what is ready and keeps the blocks near the player uploaded and solid. Once a frame.
HospitalWorld::wait_built(&self) // Nothing is built in the background (the hospital is small), so waiting is a no-op.
HospitalWorld::spot_pose(&self, which: HospitalSpot) -> Option<HospitalPose> // Where a spot stands in the world (`--hospital`).
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 // Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.
HospitalWorld::ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) // The furniture is built once from the pack, then drawn like any prop.

rotland/src/hospital/props.rs
pub struct HospitalProps { props: Vec<Furniture>, ready: bool } // The whole hospital's furniture, built once from the dress list.
HospitalProps::build(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, cfg: &HospitalConfig, site: &HospitalSite, seed: i32,) // Turns the dress and container lists into world props once: the model of each from the pack,
HospitalProps::visible<'a>(&'a self, inside: bool, outside: &'a [usize],) -> impl Iterator<Item = &'a Placed> + 'a // The props drawn this frame: every one inside the hospital, outside only those of the parts
HospitalProps::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32,) -> bool // Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
pub fn world_yaw(site: &HospitalSite, local: Vec3, local_yaw: f32) -> f32 // The world yaw of a hospital-local facing: the local front is turned by the site transform and
HospitalWorld::visible_props<'a>(&'a self, info: &HospitalFrameInfo,) -> impl Iterator<Item = &'a Placed> + 'a // The furniture drawn this frame (all of it inside the hospital, the outside parts outside).

rotland/src/hospital/solid.rs
pub enum SolidAction { Add, Remove, Keep } // What to do with a block's collider this frame.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction // Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
HospitalWorld::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) // Adds and removes the block colliders around `player` (one broad-phase refresh when anything

rotland/src/hospital/spot.rs
pub enum HospitalSpot { Inside, Entrance } // A spot in the hospital's picture set. Parsed from `--hospital[=inside|entrance]`.
HospitalSpot::parse(raw: &str) -> Option<Self>
pub struct HospitalPose { xz: Vec2, yaw: f32, probe: Option<Vec3> } // Where a spot stands: the world ground position (x, z), the yaw to face, and a point inside the
pub fn pose(spot: HospitalSpot, cfg: &HospitalConfig, site: &HospitalSite) -> Option<HospitalPose> // The pose of a spot in the world.

rotland/src/hospital/zombies.rs
pub fn morgue_spot(h: &super::HospitalWorld, physics: &PhysicsWorld) -> Option<Vec3> // World spot in the middle of the morgue floor (where the Hospital Matron boss stands), or None
pub struct HospitalZombieRuntime { points: Vec<SpawnPoint>, kind: String, max_awake: u32, respawn_days: u32, spawned: HashMap<String, u64>, dead: HashMap<String, u32> } // The hospital's zombie runtime: spawn points, the live point->zombie map and killed days.
HospitalZombieRuntime::new(cfg: &HospitalConfig, seed: i32) -> Self // Builds the runtime from `data/hospital.json`: its spawn points and zombie numbers.
HospitalZombieRuntime::points(&self) -> &[SpawnPoint] // Spawn points (for tests and checks).
HospitalZombieRuntime::tick(&mut self, z: &mut Zombies, physics: &PhysicsWorld, site: &HospitalSite, max_hops: usize, inside: bool, hops: &[usize], day: u32, player: Vec3, play: &mut crate::app::state::PlaySide,) // Per-frame update while the hospital exists.
HospitalZombieRuntime::to_save(&self) -> serde_json::Value // Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
HospitalZombieRuntime::load_save(&mut self, value: &serde_json::Value) // Restores the dead map from [`Self::to_save`]. Missing or malformed entries are skipped.
pub fn step(z: &mut Zombies, world: &mut crate::app::state::WorldState, play: &mut crate::app::state::PlaySide, player: Vec3,) // Per-frame hook called from the zombie step: wakes/despawns the hospital's zombies with inside mode.

rotland/src/hot_reload.rs
pub struct DataStore { good: BTreeMap<String, serde_json::Value> } // The last good text of each data file, by file name.
pub struct DataReport { ok: Vec<String>, broken: Vec<(String, String)> } // What one pass over the data folder found.
DataStore::offer(&mut self, name: &str, text: &str) -> Result<(), String> // Offers new text for one file. Good text replaces the old copy; bad text leaves it alone.
DataStore::current(&self, name: &str) -> Option<&serde_json::Value>
pub fn check_data_dir(store: &mut DataStore, dir: &Path) -> DataReport // Reads every `.json` file in `dir` and offers it to the store.
pub fn run(store: &mut DataStore, post: Option<&mut engine::render::post::PostPass>, device: &wgpu::Device) -> String // Runs the reload (from the render step, which has the GPU): data files, then the post shader.

rotland/src/inside_world/bunker.rs
pub const BUNKER_INSIDE_ID: &str // The bunker's id in data/inside_worlds.json.
pub fn bunker_entry() -> Result<InsideWorldDef, String> // The bunker's entry in the data list (no placement needed).
pub fn bunker_inside(cfg: &BunkerConfig, site: BunkerSite) -> Result<InsideWorld, String> // Resolves the bunker's inside world for this world's hatch: the outside parts come from the
pub fn warn_on_mismatch(def: &InsideWorldDef, game: &crate::bunker::BunkerGame) // Warns when the bunker's inside-world entry and data/bunker.json `game` disagree. The entry is
pub const ENTRY_RANGE_M: f32 // How close on the ground (metres) the player must stand to the hatch for its E prompt (PB).
pub const ENTER_PROMPT: &str // The E prompt on the surface, in front of the hatch.
pub const LEAVE_PROMPT: &str // The E prompt in the hall, at the entry spot, to go back up.
pub fn within_entry_range(player_xz: Vec2, spot_xz: Vec2) -> bool // True when a ground point (x, z) is within `ENTRY_RANGE_M` of an entry spot (x, z).

rotland/src/inside_world/entry_play.rs
pub fn entry_block(input: &Input, world: &mut WorldState, actors: &mut ActorsState, ui: &mut UiState) // Steps E at the bunker hatch / sewer manhole. Runs after the other E prompts, so a press that

rotland/src/inside_world/hollow.rs
pub const HOLLOW_INSIDE_ID: &str // The hollow's id in data/inside_worlds.json.
pub fn hollow_entry() -> Result<InsideWorldDef, String> // The hollow's entry in the data list (no placement needed).

rotland/src/inside_world/hospital.rs
pub const HOSPITAL_INSIDE_ID: &str // The hospital's id in data/inside_worlds.json.
pub fn hospital_entry() -> Result<InsideWorldDef, String> // The hospital's entry in the data list (no placement needed).
pub fn hospital_inside(cfg: &HospitalConfig, site: HospitalSite) -> Result<InsideWorld, String> // Resolves the hospital's inside world for this world's hospital: the outside parts come from the

rotland/src/inside_world/mall.rs
pub const MALL_INSIDE_ID: &str // The mall's id in data/inside_worlds.json.
pub fn mall_entry() -> Result<InsideWorldDef, String> // The mall's entry in the data list (no placement needed).
pub fn mall_inside(cfg: &MallConfig, site: MallSite) -> Result<InsideWorld, String> // Resolves the mall's inside world for this world's mall: the outside parts come from the mall

rotland/src/inside_world/mine.rs
pub const MINE_INSIDE_ID: &str // The mine's id in data/inside_worlds.json.
pub fn mine_entry() -> Result<InsideWorldDef, String> // The mine's entry in the data list (no placement needed).
pub fn mine_inside(cfg: &MineConfig, site: MineSite, seed: i32) -> Result<InsideWorld, String> // Resolves the mine's inside world for this world's mine: the outside parts come from the mine
pub fn warn_on_mismatch(def: &InsideWorldDef, cfg: &MineConfig, game: &crate::mine::MineGame) // Warns when the mine's inside-world entry and data/mine.json disagree. The entry is used for

rotland/src/inside_world/mod.rs
pub mod bunker
pub mod entry_play
pub mod sewers
pub struct InsideWorld { def: InsideWorldDef, outside: Vec<usize>, portal: Vec3 } // One inside world in the running game: its data entry resolved against a placement.
InsideWorld::view(&self, layout: &dyn InsideLayout, local: Vec3) -> InsideView // The part the camera is in and whether it is in inside mode (see `classify`).

rotland/src/inside_world/sewers.rs
pub const SEWERS_INSIDE_ID: &str // The sewers' id in data/inside_worlds.json.
pub fn sewers_entry() -> Result<InsideWorldDef, String> // The sewers' entry in the data list (no placement needed).
pub fn sewers_inside(cfg: &SewersConfig, site: SewerSite) -> Result<InsideWorld, String> // Resolves the sewers' inside world for this world's manhole: the outside parts come from the
pub fn warn_on_mismatch(def: &InsideWorldDef, game: &crate::sewers::SewersGame) // Warns when the sewers' inside-world entry and data/sewers.json `game` disagree. The entry is
pub const ENTRY_RANGE_M: f32 // How close on the ground (metres) the player must stand to the manhole for its E prompt (PB).
pub const ENTER_PROMPT: &str // The E prompt on the street, in front of the manhole.
pub const LEAVE_PROMPT: &str // The E prompt at the junction, at the entry spot, to go back up.
pub fn within_entry_range(player_xz: glam::Vec2, spot_xz: glam::Vec2) -> bool // True when a ground point (x, z) is within `ENTRY_RANGE_M` of an entry spot (x, z).

rotland/src/journal_play.rs
pub fn update(world: &WorldState, actors: &ActorsState, play: &mut PlaySide) // Unlocks the journal entries for what the player has seen or done this frame.

rotland/src/lamp_view.rs
pub struct Candidate { pos: Vec3, kind: Kind, seed: f32 } // One lamp the world offers this frame, before the nearest pick.
pub struct SmallLights { lights: Vec<SpotLight>, burning_cars: Vec<Vec3> } // The small lights of one frame: the nearest lamps for the renderer, and the flame bases of burning wrecks.
pub fn torch_offsets() -> Vec<[f32 // Torch offsets around each lit campfire (data/lamps.json `torch.offsets_m`). Empty if the file is broken.
pub fn frame_lights<'a>(library: &PropLibrary, placed: impl Iterator<Item = &'a Placed>, campfires: &[game::Campfire], hour: f32, time: f32, camera: Vec3, max: usize, lamp_dead: &dyn Fn([f32 // Lamps for this frame. `placed` is every placed prop (the models in the frame), so each light
pub fn push_burning_flames<'a>(meshes: Option<&'a CampfireMeshes>, bases: &[Vec3], main: &mut Vec<SkinnedBatch<'a>>) // Adds the flame model for each burning wreck (main pass, not a shadow caster).

rotland/src/light.rs
pub struct WeatherLight { fog_mult: f32, base_fog_begin: f32, base_fog_end: f32, weather_tint: Vec3, intensity: f32, biome_fog_tint: Vec3, biome_outer: f32 } // Weather and biome atmosphere inputs for [`at_hour_weather`].
pub fn rgb_u8_to_vec3(rgb: [u8 // Converts an 8-bit RGB colour (`[0..255; 3]`) into normalized `0.0..=1.0` `Vec3`.
pub fn flashlight(position: Vec3, direction: Vec3) -> SpotLight // The flashlight (scripts/Items/Flashlight.cs): 25 m range, 30 degree cone, brightness 3, warm white.
pub fn muzzle_flash(position: Vec3, direction: Vec3, range: f32) -> SpotLight // Short-lived warm muzzle flash light with radius `range` in metres.
pub fn add_flash_light(lighting: &mut Lighting, flash: SpotLight) // Inserts a transient flash light into the first empty slot of `lighting.spots`, or slot 2 if full.
pub fn at_hour(hour: f32, spot: Option<SpotLight>) -> Lighting // Lighting at `hour` (0..24) from DayNightLook: sun, moon, sky, fog, and an optional flashlight.
pub fn at_hour_weather(hour: f32, spot: Option<SpotLight>, weather: WeatherLight) -> Lighting // Lighting at `hour` (0..24) with biome fog tint and weather fog/sky scaling.
pub fn apply_blood_moon(lighting: &mut Lighting, tint: Vec3, strength: f32) // Reddens fog and sky for the Blood Moon: `strength` 0..1, `tint` from `data/blood_moon.json`.
pub fn lift_fog_for_height(lighting: &mut Lighting, height_above_ground: f32) // The higher the camera above the ground, the farther it sees (rooftops, the `--metro=top` view).

rotland/src/light_underground.rs
pub struct SubwayDarkConfig { sun_energy: f32, moon_energy: f32, ambient_energy: f32, sky_top: [f32; 3], sky_horizon: [f32; 3], fog_begin: f32, fog_end: f32, fog_color: [f32; 3], sky_strength: f32, hint_text: String, station_lamps: StationLampConfig } // Dark values for underground (`data/subway_dark.json`).
pub struct StationLampConfig { offsets_m: Vec<[f32; 2]>, ceiling_m: f32, rgb: [f32; 3], range_m: f32, energy: f32, angle_deg: f32 } // Ceiling lamps over a station hall (`stationLamps` in `data/subway_dark.json`).
SubwayDarkConfig::from_json(json: &str) -> Result<Self, String>
SubwayDarkConfig::from_repo() -> Result<Self, String> // Reads `data/subway_dark.json` from the repo.
pub fn underground_lighting(lighting: &mut Lighting, cfg: &SubwayDarkConfig) // Sets the scene light to the underground values. The spot (flashlight) is not touched.
pub fn is_underground(stations: &[SubwayStation], p: Vec3) -> bool // True when `p` is inside any station's underground part (see `station_contains_underground`).
pub fn underground_in_subway(stations: &[SubwayStation], tunnels: &[SubwayTunnel], p: Vec3) -> bool // True when `p` is underground in a station or in a subway tunnel (R46b). `is_underground` is unchanged.
pub fn station_lamp_lights(st: &SubwayStation, cfg: &StationLampConfig) -> Vec<SpotLight> // The ceiling lamps of one station, in world metres. Empty when the station has no lamp spots.

rotland/src/livestock/draw.rs
pub fn placed(livestock: &LivestockPlay, world: &WorldState, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, time: f32,) -> Vec<Placed> // The livestock props to draw this frame: wild animals, the pen animals and the set snares.

rotland/src/livestock/interact.rs
pub struct LivestockPrompt { text: String, dist: f32, consumed: bool } // The E prompt for this frame. `consumed` means the E press was used up by it.
pub fn world_frame(dt: f32, world: &WorldState, play: &mut PlaySide, ppos: Vec3, facing: Vec3, pressed: bool,) -> Option<LivestockPrompt> // Moves the wild animals, spawns them once, and returns the E prompt (and does the E action).

rotland/src/livestock/mod.rs

rotland/src/livestock/play.rs
pub const LIVESTOCK_SAVE_ID: &str // Key of the livestock save value.
pub struct LivestockPlay { cfg: Option<LivestockConfig>, rng: Option<LivestockRng>, animals: Vec<PennedAnimal>, snares: Vec<Snare>, last_hours: Option<f64>, pending_products: Vec<(String, u32)>, pending_catches: u32, wild: Vec<WildAnimal>, wild_spawned: bool, snare_at: Vec<Vec2> } // Penned animals, wire snares and the products waiting for the player.
LivestockPlay::ensure_ready(&mut self) // Loads the numbers once. A missing or bad file leaves livestock off (logged).
LivestockPlay::hours_since(&mut self, now_hours: f64) -> f64 // Game hours since the last call (0 on the first call). Moves the clock mark on.
LivestockPlay::add_animal(&mut self, species: &str) -> bool // Adds a new animal of `species` to the pen. False for an unknown species.
LivestockPlay::feed(&mut self, index: usize, item_id: &str) -> bool // Gives one feed item to the animal at `index`. False if it is not feed for that animal.
LivestockPlay::place_snare(&mut self, pos: Vec2, distance_to_bush_m: f32) -> bool // Sets a snare at `pos` (x, z). False if it is too far from a bush or no free snare is left.
LivestockPlay::snare_spots(&self) -> Vec<(usize, Vec2, bool)> // Each snare on the ground: (index, position x/z, holds an animal).
LivestockPlay::wild_takes_feed(&self, species: &str, item_id: &str) -> bool // True when `item_id` is feed for the wild animal `species`.
LivestockPlay::spawn_wild_once(&mut self, centres: &[Vec2]) -> bool // Spawns the wild animals once, around `centres` (x, z). False if already spawned or no centres.
LivestockPlay::step_wild(&mut self, dt: f32, player: Vec2) // Moves the wild animals (wander, or follow the player when lured).
LivestockPlay::wild(&self) -> &[WildAnimal]
LivestockPlay::wild_mut(&mut self) -> &mut Vec<WildAnimal>
LivestockPlay::penned(&self) -> &[PennedAnimal] // The animals kept in the pen.
LivestockPlay::hop_height_m(&self) -> f32 // Hop height from the numbers (no bob when the file did not load).
LivestockPlay::hop_period_s(&self) -> f32 // Hop period from the numbers.
LivestockPlay::catch_item(&self) -> String // The item a caught snare gives (from the numbers, raw meat by default).
LivestockPlay::lure_range_m(&self) -> f32 // Lure distance from the numbers (4 m when the file did not load).
LivestockPlay::collect_snare(&mut self, index: usize) -> bool // Takes the animal out of the caught snare at `index`. False if it holds nothing.
LivestockPlay::advance_hours(&mut self, hours: f32) // Runs `hours` of game time for the snares and the penned animals.
LivestockPlay::take_products(&mut self) -> Vec<(String, u32)> // Takes the products made since the last call.
LivestockPlay::take_catches(&mut self) -> u32 // Takes the number of snare catches since the last call.
LivestockPlay::to_save(&self) -> serde_json::Value // The save value stored under [`LIVESTOCK_SAVE_ID`].
LivestockPlay::load_from_save(&mut self, value: &serde_json::Value) // Restores animals and snares from a save value. Missing parts stay empty.

rotland/src/livestock/step.rs
pub fn step(play: &mut PlaySide) // Steps the livestock. Wired in `app/frame_sim.rs`.

rotland/src/livestock/wild.rs
pub struct WildAnimal { species: String, home: Vec2, pos: Vec2, target: Vec2, following: bool, clock: f32, yaw: f32 } // One wild animal on the ground (x, z in metres).
pub fn spawn_wild(cfg: &LivestockConfig, centres: &[Vec2], rng: &mut LivestockRng) -> Vec<WildAnimal> // Spawns the configured wild animals, each around a random centre.
pub fn step_wild(animals: &mut [WildAnimal], cfg: &LivestockConfig, dt: f32, player: Vec2, rng: &mut LivestockRng) // Moves every wild animal by `dt`: wander between spots, or follow the player when lured.

rotland/src/main.rs

rotland/src/main_quest/mod.rs
pub struct MainQuest { config: Option<MainQuestConfig>, state: MainQuestState, panel: StoryPanel, spots: Vec<StorySpot>, props: Vec<NoteProp>, props_ready: bool, pending_pin: Option<String> } // The story config (None if data/main_quest.json is broken) and the player's progress.
MainQuest::load() -> Self
MainQuest::state(&self) -> &MainQuestState
MainQuest::state_mut(&mut self) -> &mut MainQuestState
MainQuest::pin_world(&self) -> Option<&str> // The inside world the map should pin next (the current act's world).
MainQuest::panel_mut(&mut self) -> &mut StoryPanel // The note panel, for the HUD to draw.
MainQuest::panel_open(&self) -> bool // True while a note or the ending choice is on screen.
MainQuest::take_pending_pin(&mut self) -> Option<String> // The inside world to pin once (after an act was finished), if any.
MainQuest::on_pickup(&mut self, item_id: &str, inventory: &mut Inventory, journal: &mut Journal) -> Vec<String> // Handles one picked-up item. Returns the HUD lines to show (empty for other items).
MainQuest::choose(&mut self, choice_id: &str) -> Option<String> // The player's answer on the final radio. Returns the text to show, if the choice was taken.
MainQuest::dressed_props(&mut self, device: &wgpu::Device, pack: Option<&pack::ModelPack>, library: &mut PropLibrary, world: &WorldState, mine: Option<&MineWorld>,) -> Vec<Placed> // The note props drawn this frame: built once from the inside worlds, then only unread ones.
MainQuest::near_spots(&self, at: Vec3, max_m: f32) -> Vec<LootSpot> // The unread note spots within `max_m` of `at`, as interactable loot spots (E reads them).

rotland/src/main_quest/spots.rs
pub struct StorySpot { note_id: String, model: String, scale: f32, position: Vec3, yaw: f32 } // One story note in the world: which note it is, the model drawn and where it lies.
StorySpot::loot_spot(&self) -> LootSpot // The note as an interactable spot (E reads it): a loot spot named `mq:<note id>` that draws
pub fn pin_position(world: &WorldState, mine: Option<&MineWorld>, world_id: &str) -> Option<Vec2> // The map position of an inside world (its entrance), for the pin an act leaves.

rotland/src/mall/draw.rs
MallWorld::draw_items(&self, info: &MallFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> // Draw items for the blocks drawn this frame.
pub fn to_vertices(m: &MallBlockMesh) -> Vec<ColorVertex> // Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal

rotland/src/mall/inside.rs
pub fn lamp_on(cfg: &MallConfig, index: usize, time: f32) -> bool // Whether lamp `index` is lit at `time`. `flickerShare` of the lamps blink off now and then.
pub fn nearest(lamps: &[(usize, SpotLight)], at: Vec3, count: usize) -> Vec<SpotLight> // The `count` nearest lamps (ties keep their order), nearest first.
MallWorld::frame_info(&self, camera: Vec3, time: f32) -> MallFrameInfo // The frame's mall answer: inside mode, the visible blocks, the lamps and the dark numbers.
MallWorld::note_frame(&mut self, info: &MallFrameInfo, player: Vec3) // Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.

rotland/src/mall/mod.rs
pub mod zombies
pub struct MallBlock { bounds: (Vec3, Vec3), parts: Vec<usize>, render: Option<MallBlockMesh>, gpu: Option<GpuMesh>, collider_pos: Vec<[f32; 3]>, collider_tris: Vec<[u32; 3]>, handle: Option<ColliderHandle> } // One mall block: its world box, the parts it touches, the render mesh until uploaded, the GPU
pub struct MallWorld { cfg: MallConfig, inside: crate::inside_world::InsideWorld, site: MallSite, seed: i32, blocks: Vec<MallBlock>, props: props::MallProps, lamps: Vec<SpotLight>, crates: Vec<LootSpot>, frame: MallStats, zombies: zombies::MallZombieRuntime } // The mall of this world: its layout, where it stands, its blocks, props and zombie state.
MallWorld::start(world_gen: &WorldGenerator, seed: i32) -> Option<Self> // Builds this world's mall. None when data/mall.json cannot be read or the world has no city
MallWorld::blocks(&self) -> &[MallBlock] // The finished blocks (for tests and checks).
MallWorld::inside(&self) -> &crate::inside_world::InsideWorld // The mall's inside world (entry #5 of data/inside_worlds.json).
MallWorld::crates(&self) -> &[LootSpot] // The loot containers inside (for the crate interaction).
MallWorld::crates_near(&self, at: Vec3, max_m: f32) -> Vec<LootSpot> // The loot containers within `max_m` of a world point.
MallWorld::local_to_world(&self, local: Vec3) -> Vec3 // Mall-local metres to world metres (the story notes use it, V10 P3 RB).
MallWorld::view_state(&self, camera: Vec3) -> InsideView // Where the camera is in the mall (see `classify`).
MallWorld::zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) // Zombie activation: whether `at` is in inside mode and the graph hops from its room to every
MallWorld::tick_zombies(&mut self, z: &mut crate::zombies::Zombies, physics: &PhysicsWorld, day: u32, player: Vec3, play: &mut crate::app::state::PlaySide,) // Steps the zombies inside. Call while the mall exists.
MallWorld::floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> // The floor under a world point (the first solid surface straight down), or None.
MallWorld::pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) // Takes in what is ready and keeps the blocks near the player uploaded and solid. Once a frame.
MallWorld::wait_built(&self) // Nothing is built in the background (the mall is small), so waiting is a no-op.
MallWorld::spot_pose(&self, which: MallSpot) -> Option<MallPose> // Where a spot stands in the world (`--mall`).
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 // Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.
MallWorld::ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) // The furniture is built once from the pack, then drawn like any prop.

rotland/src/mall/props.rs
pub struct MallProps { props: Vec<Furniture>, ready: bool } // The whole mall's furniture, built once from the dress list.
MallProps::build(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, cfg: &MallConfig, site: &MallSite, seed: i32,) // Turns the dress and container lists into world props once: the model of each from the pack,
MallProps::visible<'a>(&'a self, inside: bool, outside: &'a [usize],) -> impl Iterator<Item = &'a Placed> + 'a // The props drawn this frame: every one inside the mall, outside only those of the parts seen
MallProps::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32,) -> bool // Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
pub fn world_yaw(site: &MallSite, local: Vec3, local_yaw: f32) -> f32 // The world yaw of a mall-local facing: the local front is turned by the site transform and
MallWorld::visible_props<'a>(&'a self, info: &MallFrameInfo,) -> impl Iterator<Item = &'a Placed> + 'a // The furniture drawn this frame (all of it inside the mall, the outside parts outside).

rotland/src/mall/solid.rs
pub enum SolidAction { Add, Remove, Keep } // What to do with a block's collider this frame.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction // Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
MallWorld::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) // Adds and removes the block colliders around `player` (one broad-phase refresh when anything

rotland/src/mall/spot.rs
pub enum MallSpot { Inside, Entrance } // A spot in the mall's picture set. Parsed from `--mall[=inside|entrance]`.
MallSpot::parse(raw: &str) -> Option<Self>
pub struct MallPose { xz: Vec2, yaw: f32, probe: Option<Vec3> } // Where a spot stands: the world ground position (x, z), the yaw to face, and a point inside the
pub fn pose(spot: MallSpot, cfg: &MallConfig, site: &MallSite) -> Option<MallPose> // The pose of a spot in the world.

rotland/src/mall/zombies.rs
pub struct MallZombieRuntime { points: Vec<SpawnPoint>, kind: String, max_awake: u32, respawn_days: u32, spawned: HashMap<String, u64>, dead: HashMap<String, u32> } // The mall's zombie runtime: spawn points, the live point->zombie map and killed days.
MallZombieRuntime::new(cfg: &MallConfig, seed: i32) -> Self // Builds the runtime from `data/mall.json`: its spawn points and zombie numbers.
MallZombieRuntime::points(&self) -> &[SpawnPoint] // Spawn points (for tests and checks).
MallZombieRuntime::tick(&mut self, z: &mut Zombies, physics: &PhysicsWorld, site: &MallSite, max_hops: usize, inside: bool, hops: &[usize], day: u32, player: Vec3, play: &mut crate::app::state::PlaySide,) // Per-frame update while the mall exists.
MallZombieRuntime::to_save(&self) -> serde_json::Value // Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
pub fn step(z: &mut Zombies, world: &mut crate::app::state::WorldState, play: &mut crate::app::state::PlaySide, player: Vec3,) // Per-frame hook called from the zombie step: wakes/despawns the mall's zombies with inside mode.

rotland/src/map_reveal.rs
pub fn reveal_whole_map(world: &WorldState, actors: &ActorsState, play: &mut PlaySide)

rotland/src/mega_herd_play.rs
pub const MEGA_HERD_ROUTE_BASE: u32 // Route-id base well clear of New Halden avenues (`0..100`) and stadium (`u32::MAX`).
pub struct MegaHerdRuntime { manager: Option<MegaHerdManager>, pending_save: Option<MegaHerdSaveState>, route_leaders: HashMap<u32, u64>, last_warn_at: HashMap<u32, f64>, active_banner: Option<String> } // Runtime state for the world's wandering mega-herds.
MegaHerdRuntime::ensure_init(&mut self, world_gen: &WorldGenerator, seed: u64) // Initializes `MegaHerdManager` once from `world_gen`.
MegaHerdRuntime::hud_banner(&self) -> Option<&str>
MegaHerdRuntime::nearby_map_markers(&self, player: Vec2) -> Vec<(Vec2, String)>
MegaHerdRuntime::to_save(&self) -> Option<serde_json::Value>
MegaHerdRuntime::restore_save(&mut self, value: &serde_json::Value)
MegaHerdRuntime::stats_counts(&self, player: Vec2) -> (usize, u32, u32, usize) // `(herd_count, total_members, real_members, near_count)` for `--stats`.
MegaHerdRuntime::debug_overlay(&self, camera_pos: Vec3, world_gen: Option<&WorldGenerator>,) -> DebugOverlay // Subdivided F1 route lines and herd markers within `DEBUG_ROUTE_RADIUS_M` of `camera_pos`.
MegaHerdRuntime::setup_approaching_pose(&mut self, world_gen: &WorldGenerator, seed: u64,) -> Option<(Vec2, f32)> // Deterministic pose for `setup.mega_herd = "approaching"`: places the player `APPROACH_CAMERA_DIST_M`

rotland/src/mega_herd_play/tick.rs

rotland/src/metro_haze.rs
pub fn apply(lighting: &mut Lighting, player_pos: Vec3, site: Option<&MetroSite>, cfg: &MetroHazeConfig,) // Blends the fog toward the New Halden haze by how close the player is to the city.

rotland/src/metro_life.rs
pub struct MetroLife { cfg: CrowsConfig, seed: u64, models: Option<LifeModels>, chunk_cache: HashMap<IVec2, ChunkLife>, flocks: HashMap<(IVec2, usize), CrowFlock>, gone_until: HashMap<(IVec2, usize), f32>, circlers: Option<Circlers>, corpse_crows: Vec<(Vec3, Circlers)> } // Manages per-chunk crow perches, active flocks, high circlers, and flapping flags/plastic.
MetroLife::new(seed: u64) -> Self
MetroLife::update(&mut self, dt: f32, player_pos: Vec3, player_running: bool, gunshot_at: Option<Vec3>, zombies: &[Vec3], corpse_spots: &[Vec3], streamer: Option<&Streamer>, world_gen: Option<&WorldGenerator>,) // Updates cached chunk life, active crow flocks, high circlers, and the crow rings over corpses.
MetroLife::pose<'a>(&'a mut self, device: &wgpu::Device, pack: &pack::ModelPack, player_pos: Vec3, time: f32, main: &mut Vec<SkinnedBatch<'a>>,) // Appends non-shadow-casting instanced batches for visible crows and flappers to `main`.

rotland/src/metro_play.rs
pub struct MetroPlay { skyline: SkylineBatch, haze: MetroHazeConfig, loaded_scratch: HashSet<IVec2> }
MetroPlay::start(world_gen: &WorldGenerator) -> Option<Self> // The metro state for `world_gen`, or None when the world has no New Halden.
MetroPlay::update_skyline(&mut self, device: &wgpu::Device, world_gen: &WorldGenerator, streamer: &Streamer, player: Vec3,) // Rebuilds the far skyline when the loaded chunks or the player's cell changed (rare), not every frame.
pub fn skyline_fog_scale(skyline_fog_end: f32, frame_fog_end: f32) -> f32 // Fog distance divisor for the far skyline: the skyline fades out at `skyline_fog_end` while the

rotland/src/metro_radio.rs
pub struct RadioInteract { prompt: Option<String>, distance: f32, consumed_press: bool } // Result of checking/handling radio interaction for one frame.
pub struct MetroRadioRuntime { state: RadioState, config: Option<RadioConfig>, config_loaded: bool, playback: Option<RadioPlayback> } // Manages New Halden's rooftop radio state, timed transmission lines, and crate unlock.
MetroRadioRuntime::can_open_crate(&self, crate_id: &str) -> bool // Returns `true` when `crate_id` can be opened (the radio crate stays locked until used).
MetroRadioRuntime::advance_playback(&mut self, dt: f32, play_state: &mut PlayState) // Advances queued radio transmission lines and shows each in the HUD notice/toast area.
MetroRadioRuntime::interact_tick(&mut self, dt: f32, player_pos: Vec3, console_pos: Option<Vec3>, play_state: &mut PlayState, pressed: bool,) -> Option<RadioInteract> // Shows the radio prompt near `console_pos` (New Halden only) and activates on `[E]`.
MetroRadioRuntime::to_save(&self) -> Option<serde_json::Value> // Exports radio state for saving in `systems.extra["metro_radio"]`.
MetroRadioRuntime::restore_save(&mut self, value: &serde_json::Value) // Restores radio state from `systems.extra["metro_radio"]`.

rotland/src/metro_render/boxes.rs
pub enum Detail { Near, Far } // Near (street close-up: windows, base band, roof details) or far (skyline: walls and roof only).
pub fn tower_mesh(spot: &TowerSpot, look: &MetroLook, detail: Detail) -> Vec<ColorVertex> // Tower-local mesh of one spot. Near: walls, base band, window panes, roof, parapet, rooftop box
pub fn to_world(local: &[ColorVertex], origin: Vec3, yaw: f32) -> Vec<ColorVertex> // Moves a tower-local mesh to the world: yaw about +Y, then to `origin` (the base centre).
pub fn spot_seed(spot: &TowerSpot) -> u32 // Stable per-tower seed from its position (no clock, no global random).
pub fn mix(mut h: u32) -> u32 // Integer hash for window and colour variety. // new: DECISIONS 2026-11-26 (window variety hash)

rotland/src/metro_render/curb_mesh.rs
pub fn cut_by_holes(tri: &CurbTri, holes: &[bool], coord: IVec2) -> bool // True when the triangle's centre lies in a cut cell of chunk `coord` (`holes` is row-major, `j * CHUNK_CELLS + i`).
pub fn curb_chunk_vertices(layout: &MetroLayout, look: &MetroLook, coord: IVec2, holes: Option<&[bool]>,) -> Option<Vec<ColorVertex>> // World-space curb vertices for chunk `coord`, or None if the chunk has no sidewalks.
pub fn curb_chunk_mesh(device: &wgpu::Device, layout: &MetroLayout, look: &MetroLook, coord: IVec2, holes: Option<&[bool]>,) -> Option<GpuMesh> // Uploads a chunk's raised curbs as one `GpuMesh`. None when the chunk has no sidewalks.

rotland/src/metro_render/hulls.rs
pub fn tower_hulls(towers: &[TowerSpot], coord: IVec2, ground_y: f32, styles: &[StyleDef], damage: &DamageSites,) -> Vec<(Vec3, f32, Vec<[f32 // One upper box hull per tower in chunk `coord`: (base centre, yaw, 8 corner points in tower-local space).
pub fn tower_hulls_with_climb(towers: &[TowerSpot], coord: IVec2, ground_y: f32, styles: &[StyleDef], damage: &DamageSites, climb: &[ClimbTower],) -> Vec<(Vec3, f32, Vec<[f32 // Like `tower_hulls`, but climbable towers get `climb_hull_boxes` (hollow stairwell, stop-floor
pub fn tower_bases(towers: &[TowerSpot], coord: IVec2, ground_y: f32, damage: &DamageSites,) -> Vec<(String, Vec3, f32)> // Base model id (`tw_<style>_<size>_base`), world position and yaw for each tower in chunk `coord`.
pub fn box_points(t: &TowerSpot, base_height: f32, top: f32) -> Vec<[f32 // The eight corners of a tower's upper footprint box, from `base_height` to `top`.
pub fn aabb_points(min: Vec3, max: Vec3) -> Vec<[f32 // The eight corners of an axis-aligned box `[min, max]`.

rotland/src/metro_render/mod.rs
pub mod boxes
pub mod curb_mesh
pub mod hulls
pub mod near
pub mod parts
pub mod skyline

rotland/src/metro_render/near.rs
pub fn tower_chunk(pos: Vec2) -> IVec2 // The chunk a world XZ point stands in (same rule as `terrain::chunk_of`).
pub fn towers_in_chunk(towers: &[TowerSpot], coord: IVec2) -> impl Iterator<Item = &TowerSpot> // Towers whose centre is in chunk `coord`.
pub fn place_chunk_towers(device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, metro: &MetroWorld, coord: IVec2, styles: &[StyleDef],) -> Vec<Placed> // Places all tower kit parts in chunk `coord` as `Placed` instances in `library`.
pub fn base_point(t: &TowerSpot, ground_y: f32) -> Vec3 // World position of a tower's base centre.

rotland/src/metro_render/parts.rs
pub fn tower_load_ring_range() -> f32 // Visibility range for loaded-chunk tower parts: covers every loaded chunk up to `MAX_UNLOAD_RADIUS`
pub fn tallest_landmark_index(towers: &[TowerSpot]) -> Option<usize> // Index of the tallest landmark tower in `towers`, if any.
pub fn base_model_id(spot: &TowerSpot) -> String // Base model id (`tw_<style>_<size>_base`) for `spot`'s walk-in lobby shell.
pub fn chunk_tower_parts(towers: &[TowerSpot], coord: IVec2, ground_y: f32, styles: &[StyleDef], cfg: &MetroConfig, damage: &DamageSites,) -> Vec<TowerPart> // Collects every `TowerPart` for all towers whose centre stands in chunk `coord`.
pub fn chunk_tower_parts_with_climb(towers: &[TowerSpot], coord: IVec2, ground_y: f32, styles: &[StyleDef], cfg: &MetroConfig, damage: &DamageSites, climb_indices: &[usize],) -> Vec<TowerPart> // Same as `chunk_tower_parts`, dropping `lobby_elevators` on climbable towers.
pub fn tower_parts_for_index(towers: &[TowerSpot], idx: usize, ground_y: f32, styles: &[StyleDef], cfg: &MetroConfig, damage: &DamageSites,) -> Vec<TowerPart> // Builds the `TowerPart` list for a single tower index (used for fire-escape colliders/markers).

rotland/src/metro_render/skyline.rs
pub struct SkylineInputs<'a> { towers: &'a [TowerSpot], ground_y: f32, cfg: &'a MetroConfig, look: &'a MetroLook, haze: Vec3 } // What the skyline is built from: the city's towers, its ground height, haze colour and settings.
pub struct SkylineBatch { mesh: Option<GpuMesh>, loaded_key: Option<u64>, tower_count: usize, built_at: Option<std::time::Instant> } // The far batch. `loaded_key` is the key of the set the mesh was built for (None before the first build).
SkylineBatch::rebuild_if_needed(&mut self, device: &wgpu::Device, inputs: &SkylineInputs, loaded: &HashSet<IVec2>, player: Vec2,) -> bool // Rebuilds the batch when the loaded set or the player's cell changed. True when it rebuilt.
SkylineBatch::draw_items(&self, fog_scale: f32) -> Vec<DrawItem<'_>> // The batch as draw items for the main pass. Empty when there is nothing to show.
SkylineBatch::tower_count(&self) -> usize // How many towers the batch holds.
pub fn skyline_indices(towers: &[TowerSpot], loaded: &HashSet<IVec2>, player: Vec2, cfg: &MetroConfig) -> Vec<usize> // Indices of the towers the batch shows: chunk not loaded, and within `skylineDistance` of `player`.
pub fn skyline_vertices(towers: &[TowerSpot], indices: &[usize], ground_y: f32, look: &MetroLook) -> Vec<ColorVertex> // World-space far vertices of the towers at `indices`, merged.
pub fn skyline_key(loaded: &HashSet<IVec2>, player: Vec2, cell_m: f32) -> u64 // Key of the batch's inputs: the sorted loaded set and the player's `cell_m` cell.
pub fn tint_toward_haze(color: [u8 // Blends an sRGB `[u8; 3]` colour toward `haze` (sRGB 0..1) by `share` (0..1).
pub fn tint_skyline_vertices(verts: &mut [ColorVertex], haze: Vec3, share: f32) // Applies `tint_toward_haze` to every vertex in the skyline batch.

rotland/src/metro_subway.rs
pub struct SubwayState { stations: Option<Vec<SubwayStation>>, tunnels: Vec<SubwayTunnel>, dark: Option<SubwayDarkConfig>, underground: bool, station_id: Option<String>, tunnel_id: Option<String>, hint_shown: bool, lamps: Vec<SpotLight> } // Per-player subway state, refreshed once per frame.
SubwayState::update(&mut self, generator: Option<&WorldGenerator>, player: Vec3, flashlight_on: bool) -> Option<String> // Refreshes the state for this frame. Returns the hint text when it must be shown now.
SubwayState::tunnels(&self) -> &[SubwayTunnel] // The tunnels of this city (empty until the world is known).
SubwayState::stations(&self) -> &[SubwayStation] // The stations of this city (empty until the world is known).
SubwayState::lamps(&self) -> &[SpotLight] // The station's ceiling lamps this frame (empty unless underground in a station).
SubwayState::dark_config(&self) -> Option<&SubwayDarkConfig> // The dark values, once loaded (None when `data/subway_dark.json` could not be read).
pub fn hint_due(shown: &mut bool, underground: bool, flashlight_on: bool) -> bool // The once-per-descent rule: true on the frame the player is underground with the flashlight off

rotland/src/mine/build.rs
pub enum BuildMsg { Block, Done } // What the build thread sends: one finished block, or the end with the build time in ms.
pub fn spawn(world_gen: Arc<WorldGenerator>, cfg: MineConfig, site: MineSite, seed: i32) -> Receiver<BuildMsg> // Starts the build thread for one world's mine and returns the channel it reports on. Blocks are
pub fn build_one(cfg: &MineConfig, seed: i32, site: &MineSite, height: &dyn Fn(f32, f32) -> f32, block: IVec3,) -> Option<MineBlock> // Builds one block in world metres (render mesh and collider mesh, both trimmed above the ground).

rotland/src/mine/draw.rs
MineWorld::draw_items(&self, info: &MineFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> // Draw items for the blocks drawn this frame. The mine's world positions are used as they are.
pub fn to_vertices(m: &MineBlockMesh) -> Vec<ColorVertex> // Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal

rotland/src/mine/inside.rs
pub fn classify(cfg: &MineConfig, seed: i32, outside: &[usize], local: Vec3) -> MineView // Inside mode for a mine-local point, through the generic inside-world rules (V10 W3). Pure:
pub struct MineProbe { shape: Arc<CarvedShape>, site: MineSite, inside_m: f32 } // Tests world points against the mine's carved shape (for the actors' inside test).
MineProbe::contains(&self, world: Vec3) -> bool // True when the world point is inside the carved mine (distance below `insideSdfM`).
pub struct MineFrameInfo { inside: bool, part_name: String, visible: Vec<usize>, lamps: Vec<SpotLight>, dark: Option<Arc<SubwayDarkConfig>>, probe: Option<MineProbe>, camera: Vec3, actor_keep_m: f32 } // What the mine contributes to this frame, owned so the frame does not keep the mine borrowed.
MineFrameInfo::keeps_actor(&self, at: Vec3) -> bool // Whether an actor standing at this world point is drawn this frame: always outside inside
pub struct MineStats { inside: bool, part: String, blocks: usize, triangles: u64 } // What the last frame drew, for the stats.
MineWorld::view_state(&self, camera: Vec3) -> MineView // Where the camera is in the mine (see `classify`).
MineWorld::probe(&self) -> MineProbe // The probe for the actors' inside test (cheap to clone, owns its data).
MineWorld::frame_info(&self, camera: Vec3) -> MineFrameInfo // The frame's mine answer: inside mode, the visible blocks, the lamps and the dark numbers.
MineWorld::note_frame(&mut self, info: &MineFrameInfo, player: Vec3) // Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.

rotland/src/mine/lamps.rs
pub fn world_lamps(cfg: &MineConfig, site: &MineSite, settings: &InsideLampSettings) -> Vec<SpotLight> // Every lamp of the mine in world metres, in the layout's fixed order (tunnels, then halls).
pub fn nearest(lamps: &[SpotLight], at: Vec3, count: usize) -> Vec<SpotLight> // The `count` lamps nearest to `at` (ties keep their order), nearest first.

rotland/src/mine/mod.rs
pub mod ore
pub mod zombies
pub struct MineGame { draw_range_m: f32, solid_range_m: f32, solid_off_extra_m: f32, uploads_per_frame: usize, entrance_spot_m: f32, hall_node: String, hall_facing: [f32; 3], drift_node: String, drift_back_m: f32, drift_side_m: f32, floor_ray_m: f32, outside_parts: Vec<String>, visible_hops: usize, inside_sdf_m: f32, actor_keep_m: f32, dynamic_lamps: usize } // The `game` block of data/mine.json: draw and solid ranges, upload rate and spot numbers.
MineGame::load() -> Result<Self, String> // Reads the `game` block of data/mine.json.
pub struct MineBlock { bounds: (Vec3, Vec3), parts: Vec<usize>, render: Option<world::mine::MineBlockMesh>, gpu: Option<GpuMesh>, collider_pos: Vec<[f32; 3]>, collider_tris: Vec<[u32; 3]>, handle: Option<ColliderHandle> } // One cave block: its world box, the render mesh until it is uploaded, the GPU mesh, and the
pub struct MineWorld { game: MineGame, inside: crate::inside_world::InsideWorld, cfg: MineConfig, site: MineSite, rx: Receiver<BuildMsg>, finished: bool, deterministic: bool, blocks: Vec<MineBlock>, build_ms: f32, seed: i32, shape: Arc<CarvedShape>, lamps: Vec<SpotLight>, dark: Option<Arc<crate::light_underground::SubwayDarkConfig>>, frame: MineStats, props: props::MineProps } // The mine of this world: the build thread's channel, the finished blocks and the game numbers.
MineWorld::start(world_gen: &Arc<WorldGenerator>, deterministic: bool) -> Option<Self> // Starts the background build of this world's mine. None when the world has no mine or
MineWorld::blocks(&self) -> &[MineBlock] // The finished and in-progress blocks (for tests and checks).
MineWorld::game(&self) -> &MineGame // The game numbers in use.
MineWorld::inside(&self) -> &crate::inside_world::InsideWorld // The mine's inside world (entry #1 of data/inside_worlds.json, V10 W3).
MineWorld::spot_pose(&self, spot: MineSpot) -> Option<SpotPose> // Where a spot stands in the world (None when the mine's data has no such node).
MineWorld::local_to_world(&self, local: Vec3) -> Vec3 // Mine-local to world metres (MINE-7 mine zombie placement on the cave floor).
MineWorld::zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) // Mine zombie activation: whether `at` (the player) is in inside mode and the graph hops from
MineWorld::pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) // Takes in what the build thread has finished. Once per frame, before drawing.
MineWorld::wait_built(&mut self) // Waits until every block is built (used by spots and scene runs).
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 // Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.

rotland/src/mine/ore.rs
pub fn build(world_gen: &WorldGenerator) -> Option<game::OreNodes> // Builds the ore rocks of the world's mine. None when the world has no mine or data/mine.json is bad.
pub fn strike_ore(swung: Option<(game::WeaponDef, Vec3)>, player_pos: Vec3, world: &mut WorldState, play: &mut PlaySide) // The pickaxe strike after a melee swing: the nearest ore rock in front takes a hit. A broken rock
pub fn placed(ore: &game::OreNodes, day: u32, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The ore rocks as placed props for this frame. A standing rock draws `mine_ore_<ore>`, a broken one

rotland/src/mine/props.rs
pub struct MineProps { props: Vec<Furniture>, ready: bool, door: Option<usize>, door_open: bool, hollow_at: Option<(Vec3, Vec3)> } // The whole mine's furniture, built once from the dress list.
MineProps::build(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, cfg: &MineConfig, site: &MineSite, seed: i32,) // Turns the dress list (and the Hollow's props) into world props once: the model of each from
MineProps::visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a // The props drawn this frame: every one inside the mine, outside only those of the parts seen
MineProps::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool // Adds and removes the colliders around `player` with the cave blocks' near/far rule. Returns
MineWorld::ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary) // Builds the furniture once (the first frame the pack and the library are ready).
MineWorld::visible_props<'a>(&'a self, info: &MineFrameInfo) -> impl Iterator<Item = &'a Placed> + 'a // The furniture drawn this frame (all of it inside the mine, the outside parts outside).
MineWorld::hollow_points(&self) -> Option<(Vec3, Vec3)> // V3 W6: the Hollow's door and heart in world metres (None until the mine is built).
MineWorld::open_hollow_door(&mut self) // V3 W6: the Hollow's door is open: its stone is hidden and its collider goes (once).
pub fn world_place(prop: &MineProp, site: &MineSite) -> (Vec3, f32) // A prop of the dress list in world space: its origin and the yaw that turns its front (mine-local

rotland/src/mine/solid.rs
pub enum SolidAction { Add, Remove, Keep } // What to do with a block's collider this frame.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction // Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
MineWorld::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) // Adds and removes the block colliders around `player` (one broad-phase refresh when anything
MineWorld::floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> // The floor under `at` (the first solid surface straight down, within `floorRayM`), or None.

rotland/src/mine/spot.rs
pub enum MineSpot { Entrance, Hall, Drift } // A spot in the mine's picture set. Parsed from `--mine=` or the scene key `mine`.
MineSpot::parse(raw: &str) -> Option<Self>
pub struct SpotPose { xz: Vec2, yaw: f32, probe: Option<Vec3> } // Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
pub fn local_spot(spot: MineSpot, cfg: &MineConfig, game: &MineGame) -> Option<(Vec3, Vec3)> // The local (mine-metre) position and the facing direction of a spot.
pub fn pose(spot: MineSpot, cfg: &MineConfig, game: &MineGame, site: &MineSite) -> Option<SpotPose> // The pose of a spot in the world.
pub fn yaw_facing_xz(dx: f32, dz: f32) -> f32 // The yaw that faces (dx, dz) in Rotland's convention: forward = (-sin yaw, -cos yaw).

rotland/src/mine/visible.rs
pub fn within_hops(parts: &[usize], hops: &[usize], max_hops: usize) -> bool // True when one of the block's parts is at most `max_hops` graph steps away (`hops` per part).
pub fn touches_any(parts: &[usize], set: &[usize]) -> bool // True when the block touches one of the listed parts.

rotland/src/mine/zombies.rs
pub const MINE_ZOMBIES_SAVE_ID: &str // Extra-systems save id for the mine zombie dead map (the new `mine_zombies` save key).
pub struct MineZombieRuntime { points: Vec<MineSpawnPoint>, config: MineZombieConfig, site: MineSite, spawned: HashMap<String, u64>, dead: HashMap<String, u32> } // The mine's zombie runtime: selected spawn points, the live point->zombie map and killed days.
MineZombieRuntime::to_save(&self) -> serde_json::Value // Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
MineZombieRuntime::load_save(&mut self, value: &serde_json::Value) // Restores the dead map from [`Self::to_save`]. Missing or malformed entries are skipped.
pub fn build(world_gen: &WorldGenerator) -> Option<MineZombieRuntime> // Builds the runtime for a world generator. None when the world has no mine or its data is bad.
pub fn step(z: &mut Zombies, world: &mut WorldState, render: &RenderState, play: &mut PlaySide, player: Vec3,) // Per-frame hook called from the POI/subway zombie step. Lazily builds the runtime on first use.

rotland/src/mine_shop.rs
pub const SAVE_KEY: &str // Save key for the mine entrance shop stock (`systems.extra`).
pub struct MineShopPlay { stock: Option<MineStock>, stand_pos: Option<Vec3>, stand_local: Vec3, stand_yaw_deg: f32, site: Option<MineSite>, map_pos: Option<Vec2>, map_label: String, interact_range: f32 } // Runtime state for the ore shop stand on the mine entrance pad.
MineShopPlay::load(world_gen: Option<&WorldGenerator>, save: Option<&save::SaveFile>) -> Self // Loads `data/mine.json` `shop` config, restores saved stock, and computes the entrance pad spot.
MineShopPlay::spawn_scenery(&self, world_gen: &WorldGenerator, gunsmith_world: &mut GunsmithWorld, physics: &mut PhysicsWorld,) // Queues the stall's prop models onto `gunsmith_world` and adds simple box colliders.
MineShopPlay::save_into(&self, extra: &mut HashMap<String, serde_json::Value>) // Saves remaining stock quantities into `systems.extra`.
MineShopPlay::map_marker(&self) -> Option<(Vec2, &str)> // Map pin position and label for the big map UI.
MineShopPlay::interact_prompt(&self, player: Vec3) -> Option<(String, f32)> // Checks whether the player is within interact reach of the stall; returns `(prompt, dist)`.
MineShopPlay::should_close(&self, player: Vec3) -> bool // True if the player walked out of range while the shop UI was open.
MineShopPlay::stand_pose_for_scene(&self) -> Option<(Vec2, f32)> // Player XZ and yaw on the flat entrance pad looking at the stall (for `mine_shop` scene).
MineShopPlay::build_view(&self, play: &PlayState) -> MineShopView // Builds the UI snapshot from current wallet, inventory, and shop stock.
MineShopPlay::apply_action(&mut self, action: MineShopAction, play: &mut PlayState, hud: &mut Hud,) -> Option<String> // Applies one UI action to the player's wallet, bag, and shop stock. `None` means close.

rotland/src/mystery_play/mod.rs
pub const PLACE_TRIGGER_M: f32 // How close a strange place must be to speak (metres).
pub const HOLLOW_REACH_M: f32 // How close the player must be to the Hollow's door or heart for E (metres).
pub struct HollowFrame { prompt: Option<(String, f32)>, toast: Option<String>, used_e: bool, open_ending: bool } // What one frame at the Hollow asks of the game: a prompt, a toast, E used, the ending choice now.
pub struct ReadLine { id: String, text: String, count: usize, total: usize } // What a read gives: the line, and the count toward the total.
pub struct MysteryPlay { config: Option<MysteryConfig>, state: MysteryState, spots: Vec<FragmentSpot>, props: Vec<(String, Placed)>, spots_ready: bool, hollow_cfg: Option<HollowConfig>, hollow_at: Option<(Vec3, Vec3)>, hollow: HollowPlay } // The mystery config (None if data/mystery.json is broken), the player's finds and the drawn props.
MysteryPlay::load() -> Self
MysteryPlay::state(&self) -> &MysteryState
MysteryPlay::total(&self) -> usize // Fragments in the whole mystery (0 if the data is broken).
MysteryPlay::to_save(&self) -> serde_json::Value
MysteryPlay::load_save(&mut self, v: &serde_json::Value) // Old saves (no value) start with nothing found and the Hollow shut.
MysteryPlay::keycard_item(&self) -> Option<&str> // The keycard item that opens the Hollow's door (data/hollow.json).
MysteryPlay::hollow_fade(&self) -> f32 // The white fade's alpha now (0 to 1).
MysteryPlay::hollow_frame(&mut self, ppos: Vec3, has_keycard: bool, active: bool, e: bool, dt: f32) -> HollowFrame // One frame at the Hollow (V3 W6): the fade runs, E at the sealed door (keycard + fragments) or at
MysteryPlay::dressed_props(&mut self, device: &wgpu::Device, pack: Option<&pack::ModelPack>, library: &mut PropLibrary, to_world: impl Fn(&str, Vec2) -> Option<Vec3>,) -> Vec<Placed> // Places the fragments once: `to_world` turns a place (territory or inside world id, metres) into
MysteryPlay::spot_position(&self, id: &str) -> Option<Vec3> // The unread fragments within `max_m` of `at` (E reads a note or symbol there).
MysteryPlay::hollow_door(&self) -> Option<Vec3> // The sealed Hollow door's world point (V3.1 bot scenes stand beside it). None when there is no Hollow.
MysteryPlay::hollow_opened(&self) -> bool // True once the Hollow door is open (V3.1 bot scenes check it).
MysteryPlay::grant(&mut self, n: usize) // Test only (bot scenes): marks `n` fragments found under made-up ids.
MysteryPlay::near_reads(&self, at: Vec3, max_m: f32) -> Vec<&FragmentSpot>
MysteryPlay::read(&mut self, id: &str) -> Option<ReadLine> // Reads one fragment: its line on the first read, None if it was read before or is unknown.
MysteryPlay::place_line(&mut self, at: Vec3, night: bool) -> Option<ReadLine> // A strange place speaks once when the player stands in it at night.
MysteryPlay::toast(line: &ReadLine) -> String // The toast after a first read: "Fragment N/24".
MysteryPlay::page_lines(&self) -> Vec<String> // The Fragments page: found lines in data order, "..." for the rest.
pub const READ_REACH_M: f32 // How close E must be to read a note or symbol (metres).
pub fn near_read_id(ps: &PlayState, at: Vec3) -> Option<String> // The unread note or symbol within reach of the player, if any.
pub fn read_fragment(ps: &mut PlayState, id: &str) // E read a note: its line on the first read (nothing on a repeat).
pub fn place_frame(ps: &mut PlayState, at: Vec3, night: bool) // A strange place at night speaks once when the player stands in it.

rotland/src/mystery_play/spots.rs
pub struct FragmentSpot { id: String, kind: FragmentKind, position: Vec3, yaw: f32 } // One fragment in the world.
pub fn model_for(kind: FragmentKind) -> Option<&'static str> // The prop drawn for a kind; a strange place draws nothing.
pub fn resolve_spots(config: &MysteryConfig, to_world: impl Fn(&str, Vec2) -> Option<Vec3>) -> Vec<FragmentSpot> // Every fragment whose place `to_world` knows (an unknown place is skipped, not a crash).
pub fn world_point(region: Option<&RegionConfig>, world: &WorldState, mine: Option<&MineWorld>, at: &str, pos: Vec2,) -> Option<Vec3> // World metres of a fragment's place: an inside world's own frame, or a territory centre plus the

rotland/src/nav_gather.rs
pub fn gather_tile_input(coord: NavTileCoord, cfg: &NavConfig, world_gen: Option<&WorldGenerator>, physics: &PhysicsWorld, skip_handles: &HashSet<ColliderHandle>,) -> NavInputMesh // Gathers terrain triangles (excluding water & subway holes) + static physics colliders for `coord`.

rotland/src/nav_play.rs
pub struct NavPlay { system: NavSystem, worker: Option<NavWorker>, last_chunks: HashSet<IVec2>, last_felled: usize, last_parts: HashMap<u32, (Vec3, f32, bool, u32)>, last_cars: HashMap<String, (Vec3, f32)>, last_collider_count: usize } // Runtime owner of `NavSystem`, tile dirty-tracking, and optional background worker thread.
NavPlay::new() -> Self
NavPlay::update(&mut self, focus: Vec3, world_gen: Option<&WorldGenerator>, streamer: Option<&Streamer>, physics: &PhysicsWorld, trees: &TreeFelling, build_mode: &BuildModeState, car_solids: &ParkedCarSolids,) // Updates dirty tiles around `focus`, applies completed background tiles, and schedules rebuilds
NavPlay::warm_around(&mut self, focus: Vec3, radius_m: f32, world_gen: Option<&WorldGenerator>, physics: &PhysicsWorld, build_mode: &BuildModeState,) // Synchronously builds tiles within `radius_m` of `focus` (used on scene startup so `--shot`
NavPlay::fill_debug_snapshot(&mut self, actors: &ActorsState, companions: Option<&game::guild::companion::CompanionSquad>, out: &mut NavDebugSnapshot,) // Refreshes active agent polylines and extracts F1 debug lines when `nav_paths` view is on.
pub fn unboarded_door_leaves(build_mode: &BuildModeState) -> HashSet<ColliderHandle> // Returns the `ColliderHandle`s of closed unboarded doors so navmesh keeps them passable.
pub fn open_unboarded_doors_for_positions(reach_m: f32, agents: &[Vec3], build_mode: &mut BuildModeState, physics: &mut PhysicsWorld, pack: Option<&pack::ModelPack>,) -> bool // Swings open closed unboarded doors (`boards == 0`) when the dog, a companion, or a camp
pub fn open_unboarded_doors_for_actors(reach_m: f32, actors: &ActorsState, companions: Option<&game::guild::companion::CompanionSquad>, build_mode: &mut BuildModeState, physics: &mut PhysicsWorld, pack: Option<&pack::ModelPack>,) -> bool // Collects active positions of dogs, squad companions, and camp survivors and opens nearby doors.

rotland/src/nests/mod.rs

rotland/src/nests/play.rs
pub const FIRST_NEST_ID: u64 // Nest target ids start here, above the zombies, animals, horses and raiders.
pub struct NestPlay { nests: Nests, cfg: Option<NestConfigData>, sites: Vec<NestSite>, built: bool, spawn_timer: f32, pending_save: Option<serde_json::Value> } // The nest runtime: the pure nest state plus the world positions and spawn bookkeeping.
NestPlay::ensure_built(&mut self, world_gen: &WorldGenerator) // Builds the nests from the world seed once. Does nothing after that.
NestPlay::to_save(&self) -> serde_json::Value // The save value stored under `nests`.
NestPlay::counts(&self) -> (u32, u32) // Plague nests destroyed so far, and all nests (V10 P3 endings).
NestPlay::alive_in_town(&self, town: &str) -> usize // Nests still standing in `town` (V10 N6 reclaim).
NestPlay::load_from_save(&mut self, value: &serde_json::Value) // Restores the saved nest HP/dead/seen map.
NestPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The drawn nests this frame (destroyed ones are gone).
NestPlay::gun_targets(&self) -> Vec<GunTarget> // Gun targets for every standing nest (body sphere, no headshots).
NestPlay::melee_targets(&self) -> Vec<MeleeTarget> // Melee targets for every standing nest.
NestPlay::hit(&mut self, id: u64, amount: f32, zombies: &mut Zombies) -> bool // One gun or melee hit on a nest target. Spawns the defense wave. True when it destroyed it.
NestPlay::daily_pressure(&mut self, day: u32) -> Vec<(String, f64)> // Town threat added by the alive nests, once per day.
NestPlay::mark_seen(&mut self, player: Vec3) -> Vec<(String, Vec2)> // Nests that just came close enough to show on the map.
NestPlay::take_rewards(&mut self) -> Vec<NestReward> // Rewards of destroyed nests, each handed out once.
NestPlay::threat_relief(&self) -> f64 // Town threat removed when a nest is destroyed.
NestPlay::site_position(&self, id: &str) -> Option<Vec3> // World position of a nest by id (for dropping its loot on the ground).
NestPlay::spawn_ambient(&mut self, dt: f32, player: Vec3, z: &mut Zombies, physics: &PhysicsWorld) // A few ambient zombies keep wandering in around nests near the player.

rotland/src/nests/step.rs
pub fn step(dt: f32, world: &mut WorldState, actors: &mut ActorsState, play: &mut PlaySide) // Steps the plague nests. Wired in `app/frame_sim.rs`.

rotland/src/night_chase_play.rs
pub struct NightChasePlay { chase: NightChase } // The chase state carried across frames (saved nowhere: it resets at dawn).
NightChasePlay::step(&mut self, input: ChaseInput, cfg: &NightChaseConfig) -> ChaseOutput // One frame of the chase.
NightChasePlay::hud_info(&self, hour: f32, cfg: &NightChaseConfig,) -> Option<crate::hud::ChaseMeterInfo> // The HUD meter, only at night.
pub fn config() -> &'static NightChaseConfig // `data/night_chase.json`, read once. Defaults if the file is broken; the game runs on.
pub fn xp_multiplier(hour: f32) -> f32 // The XP multiplier at `hour`: doubled at night, 1 by day.
pub fn hud_info(play: &NightChasePlay, hour: f32) -> Option<crate::hud::ChaseMeterInfo> // The HUD meter for this frame, only at night.
pub fn gunshot_radius_m() -> f32 // A noise this loud (m radius) counts as a gunshot for the chase.

rotland/src/particle_fx/draw.rs
ParticleFx::draw(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera) // Draws every live particle into the scene target. Nothing is recorded when the pool is empty.

rotland/src/particle_fx/exhaust.rs
ParticleFx::spawn_exhaust(&mut self, dt: f32, pipe: Vec3, back: Vec3, throttle: f32) // Puffs at `pipe` drifting along `back` (the bike's rear). `throttle` 0..1 scales the rate

rotland/src/particle_fx/fires.rs
pub struct FireEmitters { flames: Vec<RateEmitter>, smokes: Vec<RateEmitter> } // Flame and smoke emitters for each campfire index.
FireEmitters::flame(&mut self, i: usize, rate: f32, dt: f32) -> u32 // How many flame particles fire `i` makes in `dt` at `rate` per second.
FireEmitters::smoke(&mut self, i: usize, rate: f32, dt: f32) -> u32 // How many smoke particles fire `i` makes in `dt` at `rate` per second.

rotland/src/particle_fx/flames.rs
ParticleFx::spawn_fire(&mut self, dt: f32, cells: &[(Vec3, f32)], wind: Vec2) // Spawns flames and smoke for the burning cells: `cells` is (base point, intensity 0..1).

rotland/src/particle_fx/mod.rs
pub struct ParticleFx { config: Option<ParticleConfig>, pool: ParticlePool, seed: u64, fire_emitters: fires::FireEmitters, scratch: Vec<ParticleInstance>, alpha: Vec<ParticleVertex>, additive: Vec<ParticleVertex>, war_alpha: Vec<ParticleVertex>, war_add: Vec<ParticleVertex>, renderer: Option<engine::render::particles::ParticleRenderer> } // Owns the particle pool, the campfire emitters and the per-frame draw lists.
ParticleFx::new() -> Self // Loads `data/particles.json` (medium budget until the graphics preset says otherwise).
ParticleFx::set_quality(&mut self, quality: &str) // Sets the budget for a graphics preset name (`low`, `medium`, `high`). Drops live particles.
ParticleFx::live(&self) -> usize // Particles alive now (for stats and tests).
ParticleFx::on_shot(&mut self, muzzle: Vec3, dir: Vec3) // One shot leaves the muzzle at `muzzle` along `dir`: a few sparks and a small smoke puff.
ParticleFx::on_impact(&mut self, point: Vec3, normal: Vec3) // A shot hit the world at `point` on a surface facing `normal`: sparks, and dust that is
ParticleFx::on_puff(&mut self, name: &str, origin: Vec3, dir: Vec3) // Plays the named preset from data/particles.json at `origin`, pushed along `dir` (R87 limb puffs).
ParticleFx::tick(&mut self, dt: f32, fires: impl IntoIterator<Item = (Vec3, bool)>) // Advances every particle by `dt` and feeds the campfire emitters. `fires` lists each

rotland/src/play.rs
pub struct PlayState { items: Arc<ItemRegistry>, weapons: WeaponRegistry, ammo: game::AmmoRegistry, ammo_choice: std::collections::HashMap<String, usize>, wear_config: game::WearConfig, attachments: game::AttachmentRegistry, inventory: Inventory, hotbar: Hotbar, spawner: Spawner, tier_zombie_mults: Vec<f32>, loot_tables: LootTableRegistry, loot_state: LootState, world_items: WorldItems, loot_multiplier: f32, fresh_food_chance: f32, world_seed: i32, shooting: Shooting, gun: Option<WeaponDef>, last_shot: ShootEvents, toast: Option<(String, f32)>, prompt: Option<String>, hunger: game::NeedStat, thirst: game::NeedStat, survival: game::SurvivalData, use_cooldown: f32, hand_warmer_pending: bool, health_full: bool, camp: crate::camp::Camp, agility_tracker: game::skills::AgilityTracker, stealth_tracker: game::skills::StealthTracker, picked_up: bool, anim_cue: Option<humanoid::ActionCue>, map: game::MapState, map_pins: game::MapPinsState, stats: game::ProfileStats, hints: Option<game::HintSystem>, journal: game::journal::Journal, main_quest: crate::main_quest::MainQuest, mystery: crate::mystery_play::MysteryPlay, pending_pickups: Vec<(String, u32)>, director: Director, player_health: f32, last_total_kills: u64, pending_horde_events: Vec<HordeEvent>, horde_test_spawned: bool, armor_cfg: game::ArmorConfig, boosts_cfg: game::BoostsConfig, boosts: game::Boosts, medical_cfg: game::MedicalConfig, medical: game::MedicalState, nutrition_cfg: game::nutrition::NutritionConfig, nutrition: game::nutrition::NutritionState, clothing_cfg: game::clothing::ClothingConfig, clothing: game::clothing::ClothingState, loadouts: crate::hub_ui::bag_tools::BagLoadouts, hygiene_cfg: game::hygiene::HygieneConfig, hygiene: game::hygiene::HygieneState, claims: crate::claims::ClaimsPlay, death_bag: Option<game::difficulty::DeathBag>, fatigue: crate::fatigue_play::FatiguePlay, night_vision: game::NightVision, gadgets: crate::gadgets::GadgetsPlay, metro_herds: crate::play_metro::MetroHerdRuntime, mega_herds: crate::mega_herd_play::MegaHerdRuntime, world_events: crate::world_events::WorldEventsPlay, road_events: crate::road_events::play::RoadEventsPlay, stadium_horde: crate::stadium_horde_play::StadiumHordeRuntime, surgery: crate::play_metro::SurgeryUse }
pub enum HandChange { Weapon, ToggleFlashlight, Health, PlaceCampfire, PlaceClaimFlag, PlaceRaft, Tool, ToggleNightVision, UseAdrenaline, StartSurgery, RepairCarParts } // What changed in hand this frame.
PlayState::shooting(&self) -> &Shooting // Read-only access to the player's gun magazines (R56-05).
PlayState::shooting_mut(&mut self) -> &mut Shooting // Mutable access to the player's gun magazines (R56-05).
PlayState::set_loot_multiplier(&mut self, value: f32) // Sets the loot multiplier of crate rolls (V10 P2 sandbox).
PlayState::set_fresh_food_chance(&mut self, value: f32) // V10 W7: sets the fresh-food chance from the world age (see world_aging_view).
PlayState::metro_spawn_cfg(&self) -> Option<&game::MetroSpawnConfig> // The metro spawn settings (for the stats' `metroDensity`). R45-05.
PlayState::new(seed: u64) -> Result<Self, String>

rotland/src/play/access.rs
PlayState::set_prompt(&mut self, text: String) // The interaction hint at the bottom of the screen ("[E] Trade").
PlayState::gun_reloading(&self) -> bool // True while the gun in hand is reloading.
PlayState::spawner_hard_cap(&self) -> usize
PlayState::has_prompt(&self) -> bool
PlayState::prompt_text(&self) -> &str // The prompt text set so far this frame (empty when none).
PlayState::brute_at_army_line(&self) -> bool
PlayState::note_buildings<'a>(&mut self, player: Vec3, chunks: impl Iterator<Item = (&'a [world::PoiInstance], &'a [world::LootSpot])>, config: &world::PoiConfigData,) // A message in the middle of the screen for a few seconds.
PlayState::drop_on_ground(&mut self, item_id: &str, count: u32, at: Vec3) // Puts items on the ground as a world item (felled wood).
PlayState::show_toast(&mut self, text: String)
PlayState::save_parts(&self) -> (game::items::InventorySaveData, Vec<String>) // Takes out the first hotbar item at the start of a game, like Godot's starting bat.
PlayState::load_parts(&mut self, stacks: &game::items::InventorySaveData, looted: &[String]) // Puts a save file's backpack and looted crates back.

rotland/src/play/equipped.rs
PlayState::equipped_mods(&self) -> &[String] // Attachments fitted to the currently equipped item stack.
PlayState::equipped_condition(&self) -> f32 // Condition (`0.0..=1.0`) of the currently equipped item stack (`1.0` when new or none).
PlayState::apply_equipped_hit_wear(&mut self) // Applies one melee hit's wear to the currently equipped weapon stack.
PlayState::apply_equipped_shot_wear(&mut self, shots: u32) // Applies `shots` fired shots of wear to the currently equipped weapon stack.
PlayState::refresh_equipped_stats(&mut self, combat: Option<&mut crate::combat::Combat>) // Refreshes `self.gun`, `shooting` mag capacity, and `combat` weapon after fitting/removing mods.
PlayState::equipped_weapon(&self) -> Option<game::weapons::WeaponDef> // Returns the currently equipped weapon definition with fitted attachments applied, or None.
PlayState::equipped_hand_change(&self) -> HandChange // Hand change representing the current hotbar equipped item (a holdable tool or a weapon).

rotland/src/play/hotbar.rs
PlayState::equip_first(&mut self) -> Option<HandChange>
PlayState::hotbar_keys(&mut self, input: &Input, keys: &[KeyCode // Hotbar keys 1-6: take out or put away the item in that slot.
PlayState::press(&mut self, key: usize) -> Option<HandChange>

rotland/src/play/hud.rs
PlayState::hud(&self, health: f32, max_health: f32, stamina: f32, max_stamina: f32, hour: f32, yaw: f32, fps: f32, dead: bool) -> HudState // The HUD's numbers for this frame.

rotland/src/play/interact.rs
PlayState::interact_tick(&mut self, dt: f32, pressed: bool, player: Vec3, facing: Vec3, crates: &[LootSpot]) // E: open the crate or pick up the item in front of the player; also refreshes the HUD prompt.

rotland/src/play/items_use.rs
PlayState::bag_action(&mut self, action: &crate::hub_ui::HubAction, split: u32, feet: Vec3) -> (Option<HandChange>, Option<String>) // A button on the bag screen (hub_ui). Returns a hand change and a line for the screen's status.

rotland/src/play/needs.rs
PlayState::needs_tick(&mut self, dt: f32, game_hours: f32, sprinting: bool, dead: bool, health: (f32, f32), stamina: &mut game::Stamina) -> (f32, f32) // Hunger and thirst drain, medical conditions tick, meal buffs count down and food in the
PlayState::needs_respawn(&mut self) // After a respawn the needs start at Godot's respawn value, the conditions are gone and

rotland/src/play/shoot.rs
PlayState::shoot_tick(&mut self, dt: f32, input: ShootInput, eye: Vec3, aim: Vec3, targets: &mut impl crate::shooting::TargetWorld, physics: &PhysicsWorld) -> Option<ShootEvents> // The gun in hand fires, reloads and aims (shooting.rs). Returns this frame's events.
PlayState::ammo_item_for(&self, weapon: &game::WeaponDef) -> String // The ammo item a weapon uses now: the chosen variant, or the next one the bag still holds.
PlayState::ammo_def(&self, item: &str) -> Option<&game::AmmoDef> // The ammo definition for an item id, if data/ammo_types.json lists it.
PlayState::ammo_index(&self, weapon: &game::WeaponDef) -> u8 // Index of the chosen ammo type (for the shooting input).
PlayState::cycle_ammo(&mut self, weapon: &game::WeaponDef) // Cycles to the next ammo type the bag holds (only when the weapon lists more than one).

rotland/src/play/spawn.rs
PlayState::spawn_tick(&mut self, dt: f32, player: Vec3, forward: Vec3, night: bool, zombies: &mut Zombies, physics: &PhysicsWorld, world_gen: &WorldGenerator, noise_events: usize, adapt: &mut crate::rot_adapt_play::RotAdaptPlay, region: &crate::region_play::RegionPlay,) // Zombies appear and leave around the player by Godot's spawner rules and director waves.
PlayState::spawn_test_horde(&mut self, player: Vec3, forward: Vec3, zombies: &mut Zombies, physics: &PhysicsWorld) // Spawns a test horde of 12 zombies 60m away for testing/benchmarking.
PlayState::spawn_camp_night_attack(&mut self, size: usize, brutes: usize, specials: &[String], spawn_dist: f32, camp_center: Vec3, camp_yaw: f32, wall_radius: f32, spot_out: f32, focus_side: Option<game::horde_tactics::CampSide>, weakest_side: game::horde_tactics::CampSide, zombies: &mut Zombies, physics: &PhysicsWorld,) -> Vec<u64> // Spawns camp-night attackers around `camp_center` at distance `spawn_dist`, biased toward
PlayState::pick_core_zombie_kind(&mut self, night: bool) -> &str // Picks a core zombie kind id from `spawner` (used by `setup.siege_count`).

rotland/src/play/spawn/waves.rs

rotland/src/play_metro.rs
pub fn metro_profile_at(world_gen: &WorldGenerator, player: Vec3, night: bool, cfg: &MetroSpawnConfig,) -> Option<MetroSpawnProfile> // Returns the metro spawn profile at `player` if inside New Halden, else `None`.
pub fn metro_spawn_ground(world_gen: &WorldGenerator, physics: &PhysicsWorld, point: Vec3) -> Option<Vec3> // Spawn ground check inside New Halden: never on a tower (the physics ray from above hits the
pub struct MetroHerdRuntime { herds: Option<StreetHerds>, speed: f32, route_leader: HashMap<u32, u64>, pending_save: Option<StreetHerdsSaveState> } // Manages New Halden's avenue zombie herds, syncing them with `Zombies` and `HordeSet`.
MetroHerdRuntime::ensure_init(&mut self, world_gen: &WorldGenerator, seed: u64) // Initializes `StreetHerds` once from `world_gen.metro_world()`.
MetroHerdRuntime::tick(&mut self, world_time: f64, day: i32, player: Vec3, hard_cap: usize, zombies: &mut Zombies, physics: &PhysicsWorld, world_gen: &WorldGenerator, seed: u64, adapt: &mut crate::rot_adapt_play::RotAdaptPlay, region: &crate::region_play::RegionPlay,) // Updates street herds: spawns/despawns walkers, drives walking targets, and handles aggro.
MetroHerdRuntime::to_save(&self) -> Option<serde_json::Value> // Exports killed-on-day state for saving in `systems.extra["street_herds"]`.
MetroHerdRuntime::restore_save(&mut self, value: &serde_json::Value) // Restores killed-on-day state from `systems.extra["street_herds"]`.
pub struct SurgeryUse { remaining: f32, active: bool } // Timed use state for the 6-second surgery kit (R41-09).
SurgeryUse::start(&mut self, seconds: f32) -> bool // Starts the timed surgery kit action if not already active.
SurgeryUse::tick(&mut self, dt: f32) -> bool // Advances the timer; returns `true` on the frame it completes.

rotland/src/play_metro/herd_tick.rs

rotland/src/player_visual.rs
pub fn pick_model_or_fallback<'a>(pack: &'a ModelPack, name: &str, fallback_name: Option<&str>,) -> Option<&'a pack::Model> // Pure helper: returns the requested model from `pack`, or falls back to `fallback_name` if missing.
pub fn fallback_skeleton() -> Skeleton // Creates a minimal fallback skeleton with a root joint and hand_R attachment joint.
pub fn fallback_box_vertices() -> Vec<PackVertex> // Generates a simple box mesh (12 triangles / 36 vertices) as a fallback when character geometry is missing.
pub struct PlayerVisual { body_mesh: GpuMesh, rig: Rig, animator: HumanoidAnimator, weapon_mesh: Option<GpuMesh>, weapon_name: Option<String>, shield_mesh: Option<GpuMesh>, shield_name: Option<String>, hand_joint: usize, left_arm_joint: Option<usize>, chest_joint: Option<usize> } // Posed humanoid character mesh with optional weapon attachment.
PlayerVisual::load(device: &wgpu::Device, pack: &ModelPack, char_name: &str, weapon_model: Option<&str>,) -> Self // Loads a rigged humanoid character model and optional weapon from `pack`.
PlayerVisual::pose(&mut self, dt: f32, pos: Vec3, yaw: f32, locomotion: Locomotion, bones: &mut Vec<Mat4>,) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) // Poses the character, writes skin matrices to `bones`, and returns the body and weapon batches.
PlayerVisual::update_pose(&mut self, dt: f32, pos: Vec3, yaw: f32, locomotion: Locomotion, bones: &mut Vec<Mat4>,) -> (usize, Option<Mat4>) // Updates the animator and writes skin matrices without borrowing meshes.
PlayerVisual::build_pose(&self, pos: Vec3, yaw: f32, base: usize, weapon_world: Option<Mat4>,) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) // Builds body + weapon batches using an immutable `&self` borrow.
PlayerVisual::pose_world(&mut self, dt: f32, world: Mat4, locomotion: Locomotion, bones: &mut Vec<Mat4>, draw_weapon: bool,) -> (SkinnedBatch<'_>, Option<SkinnedBatch<'_>>) // Poses the character with an explicit world matrix; skips the weapon batch when `draw_weapon` is false.
PlayerVisual::update_foot_ground(&mut self, pos: Vec3, yaw: f32, ground: impl Fn(Vec3) -> Option<humanoid::foot_ik::GroundHit>,) // Probes ground surfaces under both feet and feeds them to the animator's foot IK.
PlayerVisual::set_weapon(&mut self, device: &wgpu::Device, pack: &ModelPack, weapon_model: Option<&str>) // Swaps the model held in the right hand (None: empty hand).
PlayerVisual::set_shield(&mut self, device: &wgpu::Device, pack: &ModelPack, shield_model: Option<&str>) // Swaps the shield held on the left forearm (None: no shield) (V10 P3 RG).
PlayerVisual::shield_batch(&self, char_world: Mat4, bones: &[Mat4], bone_base: usize) -> Option<SkinnedBatch<'_>> // The shield batch on the left forearm, if a shield is held. `bones` starts at `bone_base`.
PlayerVisual::rig(&self) -> &Rig
PlayerVisual::hand_joint(&self) -> usize
PlayerVisual::chest_joint(&self) -> Option<usize>

rotland/src/poi_links.rs
pub fn build_dog_poi_site(poi: &PoiInstance, poi_config: &PoiConfigData) -> DogPoiSite // Converts a world PoiInstance into a game DogPoiSite for stray dog spawning checks.
pub fn note_nearby_pois(map_state: &mut MapState, player_pos: Vec3, pois: &[PoiInstance], crates: &[LootSpot], poi_config: &PoiConfigData, is_crate_looted: impl Fn(&str) -> bool,) // Notes nearby buildings directly from a slice of POI instances and loot spots.

rotland/src/power_play.rs
pub const POWER_SAVE_ID: &str // Save key for the fuel and battery (`systems.extra`).
pub struct PowerPlay { state: PowerState, frame: PowerFrame, lights: Vec<SpotLight>, warned: bool } // The base's power state kept between frames and in saves.
PowerPlay::to_save(&self) -> serde_json::Value // Saves the fuel left per generator and the battery charge.
PowerPlay::restore(&mut self, value: &serde_json::Value) // Reads what `to_save` wrote; a missing or broken value keeps the battery empty.
pub fn update(dt: f32, play: &mut PlaySide, player: Vec3) // Once a frame: step the grid, refuel generators from the bag, light the floodlights,

rotland/src/profession_play.rs
pub fn mods(play: &PlayState) -> TraitMods // The picked traits' numbers for this world. Read on demand from the saved setup,
pub fn apply_new_game(play: &mut PlaySide, session: &mut SessionState) // Applies the setup picked on the new game screen, once, right after the play state exists.
pub fn apply_loaded_sandbox(play: &mut PlaySide) // Re-applies the sandbox day length after a load. The clock day, season and

rotland/src/projectiles_view.rs
pub fn projectile_model_name(kind: ProjectileKind) -> &'static str // Returns the model name in `models.pack` for the given projectile kind.
pub fn projectile_matrix(pos: Vec3, vel: Vec3) -> Mat4 // Computes the world transformation matrix of a projectile.
pub fn projectile_instances(sim: &ProjectileSim) -> Vec<(&'static str, Mat4)> // Collects (model_name, world_matrix) pairs for all active projectiles.

rotland/src/props.rs

rotland/src/props/batch_scratch.rs
pub fn recycle_batches(main: Vec<SkinnedBatch<'_>>, shadow: Vec<SkinnedBatch<'_>>) // Returns `SkinnedBatch` instance buffers to the thread-local pool for reuse next frame.

rotland/src/props/cells.rs
pub trait CullMetrics // The model numbers culling needs. `PropLibrary` implements it from the loaded models; tests use a
CullMetrics::radius(&self, model: usize) -> f32
CullMetrics::member_box(&self, p: &Placed) -> (Vec3, Vec3)
CullMetrics::max_range_sq(&self, model: usize) -> f32
CullMetrics::fade_band(&self, model: usize) -> f32
CullMetrics::ends(&self, model: usize) -> &[f32]
CullMetrics::lod_count(&self, model: usize) -> usize
CullMetrics::casts_shadow(&self, model: usize) -> bool
CullMetrics::is_small_prop(&self, model: usize) -> bool
CullMetrics::shadow_lod0_only(&self, model: usize) -> bool
CullMetrics::sways(&self, model: usize) -> bool
pub struct PropCell { start: usize, len: usize, min: Vec3, max: Vec3, max_range_sq: f32, radius: f32 } // One non-empty cell: a range in `PropCells::indices` plus its covering box.
pub struct PropCells { cell_size: f32, indices: Vec<u32>, cells: Vec<PropCell> } // A chunk's placed models grouped by cell, in a fixed cell order.
pub enum PropGroup<'a> { Cell, One } // One item for the batcher: a whole cell, or one placed model outside the chunk grid.
PropCells::build(placed: &[Placed], metrics: &impl CullMetrics, cell_size: f32) -> Self // Groups `placed` into square cells of `cell_size` metres.
pub fn cell_flags(cell: &PropCell, camera_pos: Vec3, frustum: &Frustum, sun_frustum: Option<&Frustum>, shadow_distance: f32, lod_scale: f32,) -> (bool, bool) // Whether a cell can still draw anything in the main view and in the shadow pass. Only when both
pub struct ObjectDraw { main: [(usize, f32, bool); 2], main_len: usize, shadow: Option<usize>, sway: f32 } // What one placed model draws this frame (the exact old per-object result, split out so the cell
pub fn decide_object(p: &Placed, metrics: &impl CullMetrics, camera_pos: Vec3, frustum: &Frustum, sun_frustum: Option<&Frustum>, shadow_distance: f32, want_main: bool, want_shadow: bool, lod_scale: LodScale,) -> Option<ObjectDraw> // The old per-object draw decision for one placed model, unchanged. `want_main` / `want_shadow`
pub fn cell_size_m() -> f32 // Prop cell size in metres, from `data/view_culling.json` (read once).

rotland/src/props/library.rs
pub struct PropLibrary { models: Vec<PropModel>, names: Vec<String>, index: HashMap<String, Option<usize>>, first_slot: Vec<usize>, lod_map: Vec<(usize, usize)> } // Every model used so far, by name.
PropLibrary::member_box_of(&self, p: &Placed) -> (Vec3, Vec3) // Covering box of one placed object. Big solid models (occluders: buildings, tower floors) use
PropLibrary::model_name(&self, slot: usize) -> Option<&str> // The model id of a loaded slot (used to match nearby props by name, V10 S4).
PropLibrary::slots_where(&self, pick: impl Fn(&str) -> bool) -> Vec<usize> // Slots of the loaded models whose name passes `pick` (R76: lamps and wrecks, for a per-frame filter).
PropLibrary::get(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, id: &str, building: bool) -> Option<usize> // The model's slot, loading it from the pack the first time. None if the pack does not have it.
PropLibrary::get_tower(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, id: &str, lod0_distance: f32, range: f32,) -> Option<usize> // Loads a tower part model with a custom LOD0 switch distance and visibility range.
PropLibrary::place(&self, slot: usize, position: Vec3, yaw: f32, scale: f32) -> Placed // Places model `slot` at `position`, turned by `yaw`, scaled by `scale` (Godot's Basis.FromEuler(0, yaw, 0).Scaled).
PropLibrary::batches<'a>(&'a self, groups: impl Iterator<Item = PropGroup<'a>>, camera: &Camera, aspect: f32, shadow_distance: f32, sun_frustum: Option<&Frustum>, occlusion: Option<&OcclusionBuffer>, occluded: &mut OcclusionStats, lod_scale: LodScale,) -> (Vec<SkinnedBatch<'a>>, Vec<SkinnedBatch<'a>>) // This frame's batches for the camera and for the sun shadow (one per model and LOD that has instances).

rotland/src/props/lod.rs
pub const FADE: f32 // Cross-fade band width (10 m) around each LOD switch distance.
pub struct LodScale { range: f32, detail: f32 } // How the graphics preset stretches distances. `range`: how far things are seen at all.
LodScale::fades(self, dist: f32, ends: &[f32], band: f32) -> LodFades // The LODs at a real distance, like `lod_fade`, with the switches stretched by `detail` and
pub struct LodFades { items: [(usize, f32, bool); 2], len: usize } // Return type of `lod_fade`: up to 2 active LOD levels with their dither fade factors.
LodFades::as_slice(&self) -> &[(usize, f32, bool)]
pub fn lod_fade(dist: f32, ends: &[f32], band: f32) -> LodFades // Pure helper: returns the active LOD(s) and dither fade values at `dist`.

rotland/src/props/model.rs
pub struct PropModel { lods: Vec<GpuMesh>, ends: Vec<f32>, max_range_sq: f32, fade_band: f32, casts_shadow: bool, is_small_prop: bool, shadow_lod0_only: bool, radius: f32, bounds_min: Vec3, bounds_max: Vec3, occluder: Option<OccluderKind>, center_y: f32, sways: bool }
pub struct Placed { model: usize, matrix: Mat4, centre: Vec3 } // One placed model: which model, its world matrix, and the centre of its bounds.

rotland/src/props/rules.rs

rotland/src/puddles/mod.rs
pub struct PuddleFx { cfg: PuddleConfig, spots: Vec<GroundDisc>, centre: Option<Vec2>, last_wet: f32, timer: f32, discs: GroundDiscs } // The puddles near the player and their drawing.
PuddleFx::new() -> Self // Loads `data/wetness.json`; a broken file panics at start, like the other data files.
PuddleFx::clear(&mut self) // Forgets every puddle (a new world starts dry).
PuddleFx::count(&self) -> usize // Puddles drawn right now.
PuddleFx::update(&mut self, dt: f32, player: Vec3, wetness: f32, seed: i32, generator: &WorldGenerator) // Finds the puddles again when they are due. `seed` is the world seed.
PuddleFx::batch(&mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'_>> // The batch of puddles to draw, or None when there are none.

rotland/src/rafts/mod.rs
pub mod place
pub mod ride
pub const KEY: &str // The save key for rafts (systems.extra "rafts").
pub const HOLDS_KEY: &str // Inside the same save value: one hold per raft id (`{"<id>": {"stacks": [...]}}`).
pub const PARKED_SPEED_MPS: f32 // A raft slower than this counts as parked, so its hold can be opened without a dock.
pub struct RaftWorld { rafts: Vec<Raft>, docks: Vec<Dock>, holds: BTreeMap<String, Inventory>, cfg: RaftsConfig, e_hold: HoldKey } // Everything placed in the world for rafts.
RaftWorld::new(saved: Option<&Value>) -> Self // Loads the tuning, then the saved rafts, docks and holds when a save value exists.
RaftWorld::to_save(&self) -> Value // The save value for the `rafts` key (rafts, docks and their holds).
RaftWorld::spawn(&mut self, id: &str, kind: RaftKind, pos: Vec2, yaw: f32) // Adds a new raft of this kind at a point on the water.
RaftWorld::spawn_next(&mut self, kind: RaftKind, pos: Vec2, yaw: f32) -> String // Adds a raft with the next free id (`raft_cargo_0`, `raft_skiff_1`, ...). Returns the id.
RaftWorld::spawn_starters(&mut self, lake: &LakeLayout) // One cargo raft and one skiff on the lake, a little off its centre (new world only).
RaftWorld::drive(&mut self, id: &str, controls: game_player::rafts::RaftControls, dt: f32, is_water: &dyn Fn(Vec2) -> bool,) -> Option<RaftStep> // Steps the raft with this id. Returns `None` when no raft has that id.
RaftWorld::pos_of(&self, id: &str) -> Option<Vec2> // The position of the raft with this id.
RaftWorld::deck_y(&self, id: &str, water_level: f32) -> Option<f32> // Height of the raft deck (where the rider sits) at this water level.
RaftWorld::is_parked(&self, id: &str) -> bool // True when the raft is tied at a dock or standing still: its hold may be opened.
RaftWorld::add_dock(&mut self, pos: Vec3, yaw: f32) // Adds a dock under a placed dock build part (position on XZ, yaw).
RaftWorld::remove_dock_near(&mut self, pos: Vec3) // Removes the dock a removed build part stood on (within 1 m on XZ).
RaftWorld::hold_mut(&mut self, id: &str) -> Option<&mut Inventory> // The hold of a raft, made on first use (the trunk screen moves items into it).
RaftWorld::hold_ref(&self, id: &str) -> Option<&Inventory> // The hold of a raft for reading (the trunk screen's list).

rotland/src/rafts/place.rs
pub fn kit_item(kind: RaftKind) -> &'static str // The item a raft kind is crafted as.
pub const PLACE_AHEAD_M: f32 // How far in front of the player the raft lands.
pub fn place_raft(play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState, kind: RaftKind)

rotland/src/rafts/render.rs

rotland/src/rafts/ride.rs
pub fn nearest_in_reach(rafts: &RaftWorld, xz: Vec2) -> Option<String> // The raft closest to the player that is within its get-in range, if any.
pub fn raft_enter_prompt(input: &Input, dt: f32, ui: &mut UiState, actors: &mut ActorsState, ppos: Vec3, pressed: bool, car_prompt: &mut Option<String>,) // The E prompt for rafts: get on one in reach, or get off the one ridden. A parked raft shows the
pub fn step_raft_rider(actors: &mut ActorsState, lake: Option<&LakeLayout>, move_vec: Vec2, dt: f32) -> bool // Steps the raft the player rides with the move keys and carries the player along.

rotland/src/raiders/mod.rs
pub fn step_raiders(dt: f32, z: &mut Zombies, player: Vec3, alive: bool, world: &WorldState, raiders: &mut Option<Raiders>, models: Option<&mut RaiderModels>, play_state: Option<&mut PlayState>, hud: &mut Hud, audio: &mut AudioState, bites: &mut Vec<f32>, zombie_status: &[(u64, Vec3, bool)], shield: &mut Option<HeldShield>, forward: [f32 // One raider frame: spawn/sync, step, apply shots, then hand out deaths.

rotland/src/raiders/models.rs
pub struct RaiderModels { looks: Vec<Look>, look_index: HashMap<&'static str, usize>, clocks: HashMap<u64, (&'static str, f32)> }
RaiderModels::new(device: &wgpu::Device, pack: &pack::ModelPack) -> Self // Loads both person models from the pack.
RaiderModels::advance(&mut self, dt: f32, squad: Option<&Raiders>) // Moves each raider's clip clock on by `dt`, restarting it when the clip changes.
RaiderModels::pose(&self, squad: Option<&Raiders>, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every raider's skin matrices to `bones` and returns one batch per model.

rotland/src/reclaim/hud.rs
pub fn draw(ctx: &egui::Context, play: &PlaySide, player: Vec3) // Draws the reclaim line while inside an overrun town that is not freed yet.
pub fn line(play: &PlaySide, player: Vec3) -> Option<String> // The line text, or None outside an overrun, not yet freed town.

rotland/src/reclaim/mod.rs

rotland/src/reclaim/play.rs
pub struct TownCircle { id: String, name: String, center: Vec2, radius: f32 } // One town circle in the drawn world. `id` is the living-world town id.
pub struct ReclaimPlay { state: ReclaimState, cfg: Option<ReclaimConfig>, towns: Vec<TownCircle>, built: bool, pending_kills: u32, marks: HashMap<String, (u64, game::PinColor)>, outposts: Vec<(String, Vec3)>, outpost_stock: Option<TraderStock>, shop_at_outpost: bool, supplies: Vec<SupplyDrop> } // The reclaim runtime. Saved under `reclaim` (see `save_load.rs`).
pub struct SupplyDrop { town: String, position: Vec3, loot: Vec<(String, u32)> } // One supply crate waiting at a freed town's outpost.
pub struct SupplyPrompt { text: String, distance: f32, opened: bool } // What one frame's supply crate interaction says.
ReclaimPlay::ensure_built(&mut self, world_gen: &WorldGenerator) // Reads the numbers and the town circles once from the world seed.
ReclaimPlay::outpost_stock(&self) -> Option<&TraderStock> // The outpost trader's stock, for the shop screen.
ReclaimPlay::open_outpost_shop(&mut self) // Opens the outpost shop: its stock refills and the shop screen sells from it.
ReclaimPlay::outpost_trader_near(&self, player: Vec3, range: f32) -> Option<f32> // Distance to the nearest freed town's outpost trader when within `range`.
ReclaimPlay::buy_at_outpost(&mut self, wallet: &mut Wallet, bag: &mut Inventory, item: &str, count: u32, buy_rate: f32, items: &ItemRegistry,) -> Option<String> // Buys one item from the outpost stock (the outpost shop's Buy button).
ReclaimPlay::supply_interact(&mut self, player: Vec3, pressed: bool, bag: &mut Inventory, range: f32,) -> Option<SupplyPrompt> // The nearest waiting supply crate in reach; E opens it into the bag.
ReclaimPlay::town_at(&self, player: Vec3) -> Option<&TownCircle> // The town circle around `player`, if any.
ReclaimPlay::kills(&self, town: &str) -> u32 // Kills counted in `town`.
ReclaimPlay::is_reclaimed(&self, town: &str) -> bool // True once `town` is freed.
ReclaimPlay::cfg(&self) -> Option<&ReclaimConfig> // The reclaim numbers, once loaded.
ReclaimPlay::towns_reclaimed(&self) -> u32 // Towns freed so far (V10 P3 endings).
ReclaimPlay::note_kill(&mut self) // Counts one zombie kill for the next step.
ReclaimPlay::take_kills(&mut self) -> u32 // Takes the kills counted since the last step.
ReclaimPlay::to_save(&self) -> serde_json::Value // The save value stored under `reclaim`.
ReclaimPlay::load_from_save(&mut self, value: &serde_json::Value) // Restores the saved reclaim state and the waiting supply crates.

rotland/src/reclaim/props.rs
ReclaimPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // Props at freed towns: a trader stall at each outpost and one crate per supply drop.

rotland/src/reclaim/step.rs
pub fn step(world: &mut WorldState, actors: &ActorsState, play: &mut PlaySide) // Steps the town reclaim. Wired in `app/frame_sim.rs`.

rotland/src/region_banner.rs

rotland/src/region_banner/state.rs

rotland/src/region_banner/tracker.rs
pub struct RegionBannerTracker { current: Option<RegionState>, check_accum: f32, hysteresis_remaining: f32, banner: Option<ActiveBanner> } // Tracks biome/tier transitions and produces HUD banner display info.
RegionBannerTracker::reset(&mut self)
RegionBannerTracker::update(&mut self, dt: f32, mut sample_fn: impl FnMut() -> BiomeSample, mut biome_name: impl FnMut(BiomeId) -> String, mut town_name: impl FnMut() -> Option<String>, mut metro_name: impl FnMut() -> Option<String>,) // Advances timers and samples the world at most twice per second.
RegionBannerTracker::active(&self) -> Option<RegionBannerInfo> // Returns the currently visible banner (with fade alpha), if any.

rotland/src/region_play/link.rs
pub struct RegionLinkConfig { camp_territory: String, defence_per_wall_level: f32, defence_per_guard_level: f32, defence_per_member: f32, camp_defence_max: f32, threat_warn: f32, threat_siege: f32, town_reclaim_threat: f64 } // Numbers from `data/region_link.json`.
RegionLinkConfig::from_json(text: &str) -> Result<Self, String>
RegionLinkConfig::from_repo() -> Result<Self, String>
pub enum ThreatTier { Calm, Warn, Siege } // Threat band of the home camp territory.
pub fn threat_tier(threat: f32, warn: f32, siege: f32) -> ThreatTier // Which threat band `threat` falls into for the given thresholds.
pub fn camp_defence(cfg: &RegionLinkConfig, walls: u8, guards: u8, members: u32) -> f32 // Defence the real camp contributes for its built walls, guard level and members.

rotland/src/region_play/lords_play.rs

rotland/src/region_play/mod.rs
pub const MAX_DAYS_PER_FRAME: i32 // At most this many region days are ticked in one frame (sleeping can skip days).
pub struct RegionPlay { cfg: Option<RegionConfig>, state: RegionState, last_day: i32, view_open: bool, ui: rotland_ui::region_ui::RegionUiState, war_log: war_log::WarLog, war_hordes: crate::war_hordes::WarHordesState }
RegionPlay::new(seed: u64, clock_day: i32) -> Self // Loads `data/region.json`; on error logs a warning and leaves `cfg = None` (game runs as before).
RegionPlay::restore(&mut self, saved: Option<&serde_json::Value>, seed: u64, clock_day: i32) // Restores the saved region state (old saves have no key: starts fresh through `from_save`).
RegionPlay::state(&self) -> &RegionState // The live region numbers (rotctl `region` reads them).
RegionPlay::advance(&mut self, now_day: i32, mut on_line: impl FnMut(String)) // Ticks once per passed game day (capped per frame) and sends each event as a line.
RegionPlay::save_value(&self) -> serde_json::Value // Save value stored under `REGION_SAVE_ID` in `systems.extra`.
pub fn days_to_tick(last: i32, now: i32, cap: i32) -> i32 // How many days to tick to catch up from `last` to `now`, at most `cap`.
pub fn draw_hud(ctx: &egui::Context, region: &mut RegionPlay, adapt: &crate::rot_adapt_play::RotAdaptPlay, actors: &crate::app::state::ActorsState,) -> bool // Draws the full-screen region map when open; returns `true` if closed this frame.

rotland/src/region_play/view.rs

rotland/src/region_play/war_log.rs
pub const MAX_ENTRIES: usize // Maximum number of region event lines retained in the war log.
pub const BURN_DAYS: i32 // Number of days a fallen or raided territory stays marked as burning.
pub struct WarLogItem { day: i32, text: String } // One recorded region event line with its region day.
pub struct WarLog { entries: Vec<WarLogItem>, burning: BTreeMap<String, i32> } // Rolling log of the last `MAX_ENTRIES` region event lines plus recently burning territories.
WarLog::from_save(val: &serde_json::Value) -> Self // Restores the war log from the existing region save object (missing key -> empty log).
WarLog::write_to_save(&self, val: &mut serde_json::Value) // Writes the war log into the existing region save object without disturbing `RegionState` keys.
WarLog::push(&mut self, day: i32, text: String) // Appends one event line for `day`, keeping only the newest `MAX_ENTRIES` lines.
WarLog::record_event(&mut self, day: i32, ev: &RegionEvent) // Records burning state if `ev` means a territory fell or was raided on `day`.
WarLog::is_burning(&self, territory: &str, now_day: i32) -> bool // Returns `true` if `territory` fell or was raided within the last `BURN_DAYS` days.
WarLog::burning_ids(&self, now_day: i32) -> Vec<&str> // Territory ids currently burning as of `now_day`.
WarLog::entries(&self) -> &[WarLogItem] // Recorded entries in chronological order (oldest first, newest last).

rotland/src/rescue_play.rs
pub struct RescueInteract { prompt: Option<String>, distance: f32, consumed_press: bool } // Result of checking/handling survivor interaction for one frame.
pub fn load_state(world_gen: &WorldGenerator, save_file: Option<&save::SaveFile>) -> Option<RescueState> // Builds `RescueState` from `data/rescue.json` + `data/guild.json` and restores any saved `rescued_ids`.
pub fn save_rescued_ids(rescue: Option<&RescueState>, file: &mut save::SaveFile) // Writes `rescued_ids` into the serialized `"guild"` system entry on save.
pub fn interact_tick(rescue: &mut RescueState, player_pos: Vec3, zombies: &Zombies, play_state: &mut PlayState, companions: Option<&mut CompanionSquad>, pressed: bool,) -> Option<RescueInteract> // Shows `"[E] Rescue <name>"` / `"Team full"` when in range with no living zombies near, and rescues on E.
pub fn top_up_poi_zombies(spawns: &mut Vec<PoiSpawn>, pz: &mut PoiZombies, sites: &[PoiZombieSite], rescue: Option<&RescueState>, physics: &PhysicsWorld,) // Ensures any waking POI holding an unrescued survivor spawns at least `min_zombies_near` zombies.

rotland/src/rescue_view.rs
pub struct RescueView { look: Option<Look>, time: f32, view_distance: f32 } // GPU mesh/rig cache and animation clock for unrescued world survivors.
RescueView::new(device: &wgpu::Device, pack: &pack::ModelPack) -> Self // Prepares the `npc_survivor` mesh, skeleton, and idle clip from the model pack.
RescueView::update(&mut self, dt: f32) // Advances the idle animation clock.
RescueView::pose(&self, spots: &[RescueSpot], player: Vec3, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds bone matrices for active survivors within NPC view distance and returns their batch.

rotland/src/river_view.rs
pub fn set_deterministic(on: bool) // Turns the synchronous build on or off (called once at start, from the test flags).
pub fn mesh_for_frame(world: &WorldState, player: Vec3, time: f32,) -> Option<RiverMeshFrame> // Returns `(cache_key, aabb, vertices)` for river water near `player`, rebuilding off-thread

rotland/src/road_events/mod.rs
pub mod play

rotland/src/road_events/play.rs
pub struct RoadEventsPlay { state: RoadEventsState, last: Option<Vec3> } // Roadside event state plus the last player position (to measure the distance walked).
pub enum HitAction { None, Loot, Zombies, Dog, Raiders, Survivor } // What one hit does in the world (the caller has the systems to do it).
pub struct RoadPrompt { text: String, distance: f32, consumed: bool } // One frame's road-event prompt.
RoadEventsPlay::new(seed: i32) -> Self // Loads data/road_events.json and starts a fresh roll for `seed`.
RoadEventsPlay::spawn_ahead_m(&self) -> f32 // How far ahead along the road drops and zombies appear.
RoadEventsPlay::step(&mut self, player: Vec3, world: Option<&WorldGenerator>) -> Vec<RoadEventHit> // Once a frame: adds the distance walked when the player is on a road, and returns the
RoadEventsPlay::queue_survivor(&mut self, at: Vec3, food: String, faction: String, rep: i32, drops: Vec<(String, u32)>,) // Queues a survivor waiting for food at `at`.
RoadEventsPlay::interact_tick(&mut self, player: Vec3, pressed: bool, bag: &mut Inventory, factions: &mut FactionState, faction_cfg: &FactionsConfig,) -> Option<RoadPrompt> // The nearest waiting survivor in reach: its prompt, and E shares one food for reputation
RoadEventsPlay::to_save(&self) -> serde_json::Value // The save value for `systems.extra["road_events"]`.
RoadEventsPlay::restore_save(&mut self, value: &serde_json::Value) // Reads a saved value back (old saves keep the fresh roll).
pub fn plan_hit(hit: &RoadEventHit, player: Vec3, forward: Vec3, spawn_ahead_m: f32,) -> (String, HitAction) // Plans one hit: the HUD line and what to spawn. `forward` places things along the road ahead.
pub fn spawn_zombies(z: &mut Zombies, kind: &str, count: u32, at: Vec3, player: Vec3, ground: &dyn Fn(f32, f32) -> f32,) // Spawns a zombie group at `at` and makes it chase the player.

rotland/src/rooftop_npcs.rs
pub struct RooftopFigure { id: String, model: String, position: Vec3, yaw: f32, clip: String } // A rooftop camp person drawn as an animated figure (`camp_npcs`), not as a prop.
pub fn rooftop_people(world_gen: &WorldGenerator) -> Vec<RooftopFigure> // Every rooftop camp person, with the clip they play (sit or stand). Empty without a camp.
pub fn trader_position(world_gen: &WorldGenerator, player: Vec3) -> Option<Vec3> // Where the rooftop trader stands, when the player is near the rooftop camp tower.

rotland/src/rot_adapt_play/kill.rs
pub const METHODS: [KillMethod // Every kill method in `KillMethod` order (index = method as usize).
pub fn kill_method(damage_type: &str, unaware: bool) -> KillMethod // The kill method of one hit. Tags are the ones the game sets on `DamageInfo`
pub fn resist_word(variant: Variant) -> &'static str // The wording of the "learning to resist ..." toast for a variant.

rotland/src/rot_adapt_play/look.rs
pub const CHARRED_LOOK: &str // Near-black burnt body (answer to fire and explosives).
pub const ARMOURED_LOOK: &str // Grey-blue armoured body (answer to guns).
pub const KEEN_LOOK: &str // Pale yellow body (answer to stealth and melee).
pub fn variant_look(variant: Variant) -> Option<&'static str> // The look name a variant draws, or None for a plain zombie (its kind's own look).

rotland/src/rot_adapt_play/mod.rs
pub const TAUGHT_WEIGHT: f32 // Share of a territory's spawns a variant needs before the player is told once.
pub struct AdaptTraits { resist: [f32; 5], notice_mult: f32 } // Per-zombie adaptation numbers, copied out of the config once at spawn so the zombie code never
pub struct RotAdaptPlay { cfg: Option<AdaptConfig>, state: AdaptState, variants: HashMap<u64, Variant>, told: HashSet<String> } // Live adaptation state: the rules config, the saved pressure, and the variant of every spawned
RotAdaptPlay::territory(&self, region: &RegionPlay, at: Vec3) -> String // The territory id holding `at` ("" = wild / no territory).
RotAdaptPlay::weights_for(&self, territory: &str) -> Vec<(Variant, f32)> // Spawn weights for `territory` (Normal first). Empty rules => always Normal.
RotAdaptPlay::spawn_variant(&self, region: &RegionPlay, at: Vec3, roll: f32) -> Variant // Picks the variant for one zombie about to spawn at `at`; `roll` is a seeded 0..1.
RotAdaptPlay::note_spawn(&mut self, id: u64, variant: Variant) // Remembers which variant a spawned zombie got (Normal zombies are not tracked).
RotAdaptPlay::traits(&self, variant: Variant) -> AdaptTraits // The resists and senses of one variant, read from the loaded config.
RotAdaptPlay::forget(&mut self, id: u64) // Forgets a zombie that died or left (its id is never used again).
RotAdaptPlay::record_kill(&mut self, region: &RegionPlay, territory: &str, method: KillMethod,) -> Option<String> // Counts one player kill in `territory`. Returns the one-time toast when a variant there
RotAdaptPlay::day_passed(&mut self) // Once per game day: the pressure in every territory fades.
RotAdaptPlay::save_value(&self) -> serde_json::Value // Save value stored under `ADAPT_SAVE_ID` in `systems.extra`.
RotAdaptPlay::restore(&mut self, saved: Option<&serde_json::Value>) // Restores the saved pressure (old saves have no key: starts empty). Spawned zombies are gone
pub fn territory_at(region: &RegionPlay, at: Vec3) -> String // The territory id holding world point `at` ("" when no region data or no territory there).
pub fn place_name(region: &RegionPlay, territory: &str) -> String // The readable place name of a territory ("" = the wilds).

rotland/src/rot_adapt_play/spawn.rs
pub fn spawn_adapted(adapt: &mut RotAdaptPlay, region: &RegionPlay, z: &mut Zombies, kind: &str, at: Vec3, base_look: Option<&str>,) -> Option<u64> // Spawns one zombie of `kind` at `at`, with the Rot variant of that territory (Normal keeps `base_look`).

rotland/src/safe_house_play.rs
pub const SAVE_KEY: &str // Save key for the safe house state (`systems.extra`).
pub const TRADER_SAVE_KEY: &str // Save key for the rooftop trader's stock (`systems.extra`).
pub enum SafeHouseEffect { Claimed, Rested, OpenBank, ToggleLadder, Travel, TravelBlocked } // What the frame must do besides the state change (the state is already updated).
pub struct SafeHouseInteract { prompt: Option<String>, distance: f32, consumed_press: bool, effect: Option<SafeHouseEffect> } // Prompt and key result for one frame.
pub struct SafeHousePlay { state: SafeHouseState, config: Option<SafeHouseConfig>, spots: Option<SafeHouseSpots>, rooftop_stock: Option<TraderStock>, shop_on_roof: bool, pending_travel: Option<Vec3>, pending_save: bool, test_press_spent: bool, test_travel_spent: bool } // The safe house runtime: config, spots on the tower, state, and the rooftop stock.
pub const TEST_ACTION_DELAY_S: f64 // Seconds into a run before the dev test press or travel fires (the pose has settled). // new: DECISIONS 2026-11-28
SafeHousePlay::load(world_gen: &WorldGenerator, save: Option<&save::SaveFile>) -> Self // Loads config, the tower spots and the rooftop stock; restores the saved state.
SafeHousePlay::chase_radius_m(&self) -> f32 // The radius (m) that counts chasing zombies for the travel block; 0 when not loaded.
SafeHousePlay::spots(&self) -> Option<&SafeHouseSpots> // The tower spots, when the city has a safe house.
SafeHousePlay::save_into(&self, extra: &mut std::collections::HashMap<String, serde_json::Value>) // Writes the safe house state and the rooftop stock into `systems.extra`.
SafeHousePlay::toast(&self, effect: SafeHouseEffect) -> Option<String> // Toast text for an effect, from the prompts in the config.
SafeHousePlay::interact_tick(&mut self, player: Vec3, pressed: bool, home_sign: Option<Vec3>, chasing: &dyn Fn() -> usize,) -> Option<SafeHouseInteract> // Shows the prompt for the nearest safe house spot in reach and handles [E].
SafeHousePlay::travel_now(&mut self, to_roof: bool, home_sign: Option<Vec3>, chasing: usize) -> SafeHouseEffect // The travel itself: needs a claim and no chasers (`travel_decision`). Moves the pending placement.
SafeHousePlay::test_travel(&mut self, want: Option<&str>, play_time: f64, home_sign: Option<Vec3>, chasing: &dyn Fn() -> usize,) -> Option<SafeHouseInteract> // Dev `--travel=safehouse|camp`: travels once, after `TEST_ACTION_DELAY_S`, without the sign reach.
SafeHousePlay::buy_on_roof(&mut self, wallet: &mut Wallet, bag: &mut Inventory, item: &str, count: u32, buy_rate: f32, items: &ItemRegistry,) -> Option<String> // Buys one item from the rooftop stock (the rooftop shop's Buy button).
SafeHousePlay::sync_rope(&self, streamer: &mut Streamer) // Keeps the rope rail and the chunks around the roof in step with `state.ladder_down` (R44).

rotland/src/safe_house_travel.rs
pub enum TravelDecision { Blocked, Go } // Whether a travel goes through or is blocked by chasing zombies.
pub fn travel_decision(claimed: bool, chasing: usize) -> TravelDecision // Travel is only possible once the safe house is claimed, and never while zombies chase.
pub fn stream_to(device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, streamer: &mut Streamer, physics: &mut PhysicsWorld, target: Vec3,) -> Vec3 // Streams the chunks around `target` (blocking, like the test teleports) and returns the

rotland/src/scene/bench.rs
pub struct BenchConfig { fps_floor: f64 }
pub fn load_config() -> Result<BenchConfig, String> // Reads `data/scene_bench.json`.
pub struct BenchRow { scene: String, frames: u64, avg_fps: f64, p99_frame_ms: f64, draw_calls: u64, shadow_draw_calls: u64, pass: bool }
pub fn row_from_stats(scene: &str, stats: &Value, fps_floor: f64) -> Result<BenchRow, String> // One benchmark row from one engine stats JSON.
pub fn summary_json(rows: &[BenchRow], fps_floor: f64) -> Value // The whole benchmark as one JSON value: the floor and the rows.
pub fn run_cli(raw: &[String]) -> i32 // Reads `name=path` pairs and writes the summary. Returns the exit code.

rotland/src/scene/bot.rs
pub fn arm(steps: &[StepDef], scene: &str, out: &str) // Arms the steps of the scene `scene` (writes results to `out`). Does nothing when there are no steps.
pub fn script_input(input: &mut Input) // Once per frame, before update: starts the frame's key presses and holds, ends the holds that are over,
pub fn run(session: &mut SessionState, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, ui: &mut UiState,) // Once per frame, inside update: does the queued actions (teleport, day skip, save, load, grant, expect).

rotland/src/scene/file.rs
pub struct SceneFile { id: String, title: String, place: String, hour: f32, run_clock: bool, seed: u64, fixed_dt: Option<f32>, frames: Option<u64>, picture: Option<String>, size: Option<[u32; 2]>, weather: Option<String>, zombies: Option<usize>, items: Vec<String>, flags: Vec<String>, setup: SceneSetup, steps: Vec<StepDef> }
SceneFile::parse(text: &str) -> Result<Self, String> // Reads and checks a scene file's text.
SceneFile::engine_args(&self, out: &str, with_picture: bool, with_frames: bool) -> Vec<String> // The engine and game options this scene stands for.

rotland/src/scene/golden.rs
pub struct GoldenConfig { pictures: Vec<String>, pixel_tolerance: u8, max_changed_fraction: f32, ground_region: [f32; 4], ground_green_min: f32, sample_step: u32, overrides: BTreeMap<String, GroundOverride> }
pub struct GroundOverride { ground_region: Option<[f32; 4]>, ground_green_min: Option<f32> } // Changes to the ground check for one picture. Absent fields keep the defaults.
GoldenConfig::ground_for(&self, name: &str) -> (Region, f32) // The ground box and the green minimum that apply to one picture.
pub fn load_config() -> Result<GoldenConfig, String> // Reads `data/golden_check.json`.
pub struct Outcome { name: String, changed_fraction: f32, max_delta: u8, ground_green: f32, problems: Vec<String> } // The result for one picture.
Outcome::passed(&self) -> bool
pub fn judge(cfg: &GoldenConfig, name: &str, golden: &Picture, new: &Picture) -> Outcome // Judges one new picture against its golden picture.
pub fn run_cli(raw: &[String]) -> i32 // Runs the check for every picture listed in the config. Returns the exit code.

rotland/src/scene/mod.rs
pub mod bench
pub mod bot
pub mod file
pub mod golden
pub mod picture
pub mod setup
pub mod steps
pub fn set_active(setup: SceneSetup) // Makes `setup` the active scene setup. Only the first call counts.
pub fn active_camera() -> Option<setup::CameraPose> // The active scene's setup, or the empty setup when this is not a scene run.
pub fn active() -> SceneSetup
pub fn prepare_args(raw: &[String]) -> Result<Vec<String>, String> // Turns `--scene=<file>.json` into engine options. Other arguments pass through unchanged.
pub fn prepare(raw: &[String]) -> Result<(Vec<String>, SceneSetup), String> // Like `prepare_args`, and also returns the scene's `setup` (empty when there is no scene file).
pub fn cli_mode(raw: &[String]) -> Option<i32> // Runs a checking mode and returns its exit code, or `None` when this is an ordinary game run.

rotland/src/scene/picture.rs
pub struct Picture { width: u32, height: u32, rgba: Vec<u8> } // An RGBA picture, row by row, top row first.
pub struct Region(pub [f32 // Part of a picture as fractions of its width and height: `[x0, y0, x1, y1]`, 0 to 1.
Picture::new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, String> // Checks that the byte count matches the size.
Picture::rgb(&self, x: u32, y: u32) -> [u8 // The red, green and blue of one pixel.
pub fn load(path: &Path) -> Result<Picture, String> // Reads a PNG (or any picture `image` can read) as RGBA.
pub struct Diff { changed: usize, total: usize, max_delta: u8 } // How many pixels differ, and by how much.
Diff::fraction(&self) -> f32 // Share of pixels that changed, 0 to 1.
pub fn diff(golden: &Picture, new: &Picture, tolerance: u8) -> Result<Diff, String> // Compares two pictures. A pixel counts as changed when a channel differs by more than `tolerance`.
pub fn green_share(pic: &Picture, region: Region, step: u32) -> f32 // Share of sampled pixels in `region` where green is the strongest channel (grass, ground).

rotland/src/scene/setup.rs
pub struct SceneSetup { biome: Option<String>, town: Option<String>, metro: Option<String>, mine: Option<String>, boat: Option<String>, train: Option<String>, horse: Option<String>, horse_gait: Option<String>, horse_cam: Option<String>, horse_weapon: Option<String>, horse_hp: Option<f32>, tower_style: Option<String>, trailhead: Option<usize>, bridge: Option<usize>, river: Option<usize>, travel: Option<String>, tp_rescue: bool, hold_e: bool, map: bool, down_at: Option<f32>, team: Option<usize>, hit_feel: Option<String>, gore: Option<String>, wetness: Option<f32>, broken_loop: Option<String>, broken_loop_wood: Option<u32>, camp_pose: Option<String>, camp_night: Option<String>, wall_hp: Option<f32>, spawn_zombie: Option<String>, pen_run: Option<String>, downed_recruit: bool, horse_hp_frac: Option<f32>, dog_hp_frac: Option<f32>, gunsmith: Option<String>, gunsmith_town: Option<String>, wear: Option<WearSetup>, mods: Option<ModsSetup>, nvg: bool, storage: Option<String>, noise_demo: bool, job_tab: Option<String>, job_demo: bool, graphics: Option<String>, game_mode: Option<String>, autowalk: bool, flashlight: bool, start_at: Option<[f32; 2]>, bug_snapshot_after_s: Option<f32>, camp_levels: Option<String>, camera: Option<CameraPose>, mega_herd: Option<String>, siege_count: Option<usize>, siege_focus: Option<String>, siege_mode: Option<String>, breach: Option<BreachSetup>, fire: Option<FireSetup>, nav_view: bool, nav_door_demo: bool, wild_spawn: Option<WildSpawnSetup> } // What a scene sets up in the game. Absent fields leave the game as it is.
pub struct WildSpawnSetup { animals: Vec<WildSpawnGroup>, zombies: Vec<WildSpawnGroup> } // R93 `setup.wild_spawn`: `animals` (species ids) and `zombies` (zombie kinds) groups.
pub struct WildSpawnGroup { id: String, count: usize, offset_m: [f32; 2], spread_m: Option<f32> } // One R93 `wild_spawn` group: `id` (species or zombie kind), `count`, `offsetM` (`[side, ahead]` in
pub struct FireSetup { offset_m: Option<[f32; 2]>, radius_m: Option<f32>, molotov: Option<bool> } // R89 `setup.fire`: `offsetM` (x, z from the player, metres; default 0,0), `radiusM` (0.5-60,
pub struct BreachSetup { part: Option<String>, pushers: Option<usize>, boards: Option<u32>, hp_frac: Option<f32> } // R84 `setup.breach`: `part` (`wall_window`, `wall_door`, `barricade`), `pushers` (zombies pressing on it),
pub struct CameraPose { pos: [f32; 3], yaw: f32, pitch: f32 } // Camera position in metres, yaw and pitch in radians (yaw 0 looks toward -Z).
pub struct WearSetup { weapon: String, condition: f32 } // A weapon's condition, 0-1.
pub struct ModsSetup { weapon: String, mods: Vec<String> } // Attachments fitted to a weapon (ids as in `data/`).

rotland/src/scene/steps.rs
pub struct StepDef { at_frame: u64, action: Action } // One step: the frame it runs on, and what it does.
pub enum Action { Teleport, Press, Hold, Wait, Expect, Grant, Save, Load, Skipday }
pub enum Want { Fragments, RegionDay, HasItem, InsideWorld, HollowOpen, HpAbove } // What an `expect` step can check.
Want::parse(what: &str) -> Option<Self>
pub struct StepRunner { steps: Vec<StepDef>, next: usize } // The steps in frame order, and the next one to run.
StepRunner::new(steps: &[StepDef]) -> Self
StepRunner::due(&mut self, frame: u64) -> Vec<Action> // The actions whose frame has come, in order. Each comes back once.
StepRunner::done(&self) -> bool // True once every step has been handed out.
pub fn check(steps: &[StepDef], frames: Option<u64>) -> Result<(), String> // Checks a scene's steps: frames in order, inside the run, known `expect` and `grant` values.
pub fn judge(scene: &str, what: &str, want: &Value, got: &Value) -> String // Judges one `expect`: numbers are "at least" (hp is "above"), ids must match exactly.
pub fn emit(out_dir: &Path, line: &str) // Writes one result line to stdout and appends it to `<out>/steps.txt` (read by tools/bot.sh).

rotland/src/session.rs
pub struct Restore { position: Vec3, body_yaw: f32, camera_yaw: f32, camera_pitch: f32, health: f32, hour: f32, day: i32, play_time: f64 } // What a loaded save puts back into the game (the world seed is applied before the world is built).
pub fn seed_of(file: &SaveFile) -> Option<i32> // The world seed of a save (Godot's "world" system), if it has one.
pub fn restore(file: &SaveFile) -> Option<Restore> // The player and clock parts of a save. None if the save has no player (then the game starts fresh at the camp).
pub fn restore_play(file: &SaveFile, play: &mut PlayState) -> Vec<String> // Backpack stacks, looted crates, dropped items, and camp data from a save.
pub struct Snapshot<'a> { seed: i32, player: &'a Player, rig: &'a CameraRig, health: f32, spawn: Vec3, clock: &'a world::time::Clock, play: &'a PlayState, play_time: f64, trees: Option<&'a game::TreeFelling>, poi_zombies: Option<&'a game::PoiZombies>, weather: Option<save::systems::world::WeatherSaveData>, body_temp: Option<f32> } // Everything the game can save right now, written over `base` (the file it was loaded from).
pub fn capture(base: Option<&SaveFile>, s: &Snapshot) -> SaveFile
pub fn summaries(slots: &Slots) -> [SlotSummary // The three slot cards for the menus.

rotland/src/sewers/build.rs
pub fn build_blocks(cfg: &SewersConfig, layout: &SewerLayout, site: SewerSite) -> Vec<SewerBlock> // One block per space of the layout, in world metres.

rotland/src/sewers/draw.rs
SewersWorld::draw_items(&self, info: &SewersFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> // Draw items for the blocks drawn this frame (plain vertex colours, lit by the sewer lamps).
pub fn to_vertices(m: &SewerBlockMesh) -> Vec<ColorVertex> // Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal

rotland/src/sewers/inside.rs
SewersWorld::view_state(&self, camera: Vec3) -> SewersView // Where the camera is in the sewers.
SewersWorld::zombie_graph(&self, at: Vec3) -> (bool, Vec<usize>) // Sewer zombie activation: whether `at` (the player) is in inside mode and the graph hops from
SewersWorld::frame_info(&self, camera: Vec3, time: f32) -> SewersFrameInfo // The frame's sewers answer: inside mode, visible blocks, lamps and dark numbers. Flickering
SewersWorld::note_frame(&mut self, info: &SewersFrameInfo, player: Vec3) // Records what this frame draws (blocks and triangles) for the stats. Call after `pump`.
SewersWorld::frame(&self) -> &SewersStats // The last frame's sewers stats.

rotland/src/sewers/lamps.rs
pub struct SewerLamp { light: SpotLight, flicker: bool } // One lamp in the world, and whether it blinks.
pub fn world_lamps(cfg: &SewersConfig, site: &SewerSite, settings: &InsideLampSettings) -> Vec<SewerLamp> // Every sewer lamp in world metres, in data order.
pub fn nearest(lamps: &[SewerLamp], at: Vec3, count: usize, time: f32) -> Vec<SpotLight> // The `count` lamps nearest to `at` (ties keep their order), nearest first, with flickering lamps

rotland/src/sewers/mod.rs
pub mod zombies
pub struct SewersGame { draw_range_m: f32, solid_range_m: f32, solid_off_extra_m: f32, uploads_per_frame: usize, entrance_spot_m: f32, hall_space: String, hall_facing: [f32; 3], floor_ray_m: f32, outside_parts: Vec<String>, visible_hops: usize, inside_sdf_m: f32, actor_keep_m: f32, dynamic_lamps: usize } // The `game` block of data/sewers.json: draw and solid ranges, upload rate and spot numbers.
SewersGame::load() -> Result<Self, String> // Reads the `game` block of data/sewers.json.
pub struct SewerBlock { bounds: (Vec3, Vec3), parts: Vec<usize>, render: Option<SewerBlockMesh>, gpu: Option<GpuMesh>, collider_pos: Vec<[f32; 3]>, collider_tris: Vec<[u32; 3]>, handle: Option<ColliderHandle> } // One brick block: its world box, the render mesh until it is uploaded, the GPU mesh, and the
pub struct SewersWorld { game: SewersGame, inside: crate::inside_world::InsideWorld, cfg: SewersConfig, layout: Arc<SewerLayout>, site: SewerSite, blocks: Vec<SewerBlock>, lamps: Vec<lamps::SewerLamp>, dark: Option<Arc<crate::light_underground::SubwayDarkConfig>>, props: props::SewerProps, frame: SewersStats, loot: Vec<LootSpot> } // The sewers of this world: its layout, blocks, lamps, furniture and game numbers.
SewersWorld::start(world_gen: &WorldGenerator) -> Option<Self> // Builds this world's sewers. None when the world has no manhole site or its data cannot be read.
SewersWorld::blocks(&self) -> &[SewerBlock] // The finished blocks (for tests and checks).
SewersWorld::game(&self) -> &SewersGame // The game numbers in use.
SewersWorld::inside(&self) -> &crate::inside_world::InsideWorld // The sewers' inside world (entry #4 of data/inside_worlds.json).
SewersWorld::layout(&self) -> &SewerLayout // The layout graph.
SewersWorld::site(&self) -> SewerSite // Where the manhole stands in the world.
SewersWorld::local_to_world(&self, local: Vec3) -> Vec3 // Sewers-local metres to world metres.
SewersWorld::water_speed_at(&self, at: Vec3) -> Option<f32> // The speed multiplier while the player walks in the water channel (None when dry).
SewersWorld::water_depth_at(&self, at: Vec3) -> Option<f32> // How deep the player stands in the water channel (None when dry).
SewersWorld::near_crates(&self, at: Vec3, reach: f32) -> Vec<LootSpot> // Loot containers within `reach` of the player (for the crate interaction).
SewersWorld::pump(&mut self, device: &wgpu::Device, physics: &mut PhysicsWorld, player: Vec3) // Takes in the finished blocks: uploads the nearest ones and updates the colliders near the
pub fn dist_to_box(p: Vec3, (lo, hi): (Vec3, Vec3)) -> f32 // Distance from a point to a box in metres (0 inside). `lo` and `hi` are the box corners.

rotland/src/sewers/props.rs
pub struct SewerProps { props: Vec<Furniture>, ready: bool } // The whole sewers' furniture, built once from the data prop list.
SewerProps::build(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, cfg: &SewersConfig, site: &SewerSite, layout: &SewerLayout,) // Turns the data list into world props once: the model of each from the pack, its colliders
SewerProps::visible<'a>(&'a self, inside: bool, outside: &'a [usize]) -> impl Iterator<Item = &'a Placed> + 'a // The props drawn this frame: every one inside the sewers, outside only those of the parts
SewerProps::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3, on_m: f32, off_m: f32) -> bool // Adds and removes the colliders around `player` with the blocks' near/far rule. Returns true
SewersWorld::ensure_dressed(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary) // Builds the furniture once (the first frame the pack and the library are ready).
SewersWorld::visible_props<'a>(&'a self, info: &SewersFrameInfo) -> impl Iterator<Item = &'a Placed> + 'a // The furniture drawn this frame (all of it inside the sewers, the outside parts outside).

rotland/src/sewers/solid.rs
pub enum SolidAction { Add, Remove, Keep } // What to do with a block's collider this frame.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction // Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
SewersWorld::sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) // Adds and removes the block and furniture colliders around `player` (one broad-phase refresh
SewersWorld::floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> // The floor under `at` (the first solid surface straight down, within `floorRayM`), or None.

rotland/src/sewers/spot.rs
pub enum SewerSpot { Manhole, Junction, Pump } // A spot in the sewers' picture set. Parsed from `--sewers=`.
SewerSpot::parse(raw: &str) -> Option<Self>
pub struct SewerSpotPose { xz: Vec2, yaw: f32, probe: Option<Vec3> } // Where a spot stands: the world ground position (x, z) and the yaw to face. `probe` is a point
SewersWorld::spot_pose(&self, spot: SewerSpot) -> Option<SewerSpotPose> // The pose of a spot in the world.

rotland/src/sewers/zombies.rs
pub const SEWERS_ZOMBIES_SAVE_ID: &str // Extra-systems save id for the sewer zombie dead map.
pub struct SewerSpawnPoint { id: String, part: usize, local: Vec3, kind: String } // One spawn point in world terms: stable id, layout part, place and zombie kind.
pub struct SewerZombieRuntime { points: Vec<SewerSpawnPoint>, max_awake: u32, respawn_days: u32, site: SewerSite, spawned: HashMap<String, u64>, dead: HashMap<String, u32> } // The sewers' zombie runtime: spawn points, the live point->zombie map and killed days.
SewerZombieRuntime::to_save(&self) -> serde_json::Value // Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
SewerZombieRuntime::load_save(&mut self, value: &serde_json::Value) // Restores the dead map from [`Self::to_save`]. Missing or malformed entries are skipped.
pub fn build(world_gen: &WorldGenerator) -> Option<SewerZombieRuntime> // Builds the runtime for a world generator. None when the world has no sewers or its data is bad.
pub fn step(z: &mut Zombies, world: &mut WorldState, play: &mut PlaySide, player: Vec3) // Per-frame hook called from the POI/subway zombie step. Lazily builds the runtime on first use.

rotland/src/shields/block.rs
pub struct MeleeBlock { damage: f32, stamina_cost: f32, blocked: bool, broke: bool } // Result of one melee hit against a raised shield.
pub struct ShieldState { hits_left: u32, raised: bool } // Wear and raise state of the shield held in the off hand. Keep one per player.
pub fn in_front(forward: [f32 // True when `to_attacker` lies inside the front cone of `forward` (both are xz vectors).
ShieldState::new(def: &ShieldDef) -> Self // A fresh, lowered shield with full durability.
ShieldState::broken(&self) -> bool // True once the shield has taken its last hit.
ShieldState::set_raised(&mut self, want: bool) // Raise or lower the shield from the guard button. A broken shield cannot be raised.
ShieldState::walk_multiplier(&self, def: &ShieldDef) -> f32 // Walk speed multiplier: the riot shield slows you only while raised.
ShieldState::resolve_melee(&mut self, def: &ShieldDef, forward: [f32 // Resolves a melee hit. `forward` is the player's facing, `to_attacker` points from player to attacker.
ShieldState::resolve_bullet(&mut self, def: &ShieldDef, forward: [f32 // Resolves a bullet hit. Wood passes bullets (`bullet_block` 0); riot stops part of them.

rotland/src/shields/config.rs
pub struct ShieldDef { block_arc_deg: f32, melee_block: f32, bullet_block: f32, max_hits: u32, walk_mul: f32, stamina_per_hit: f32 } // One shield in `data/shields.json`, keyed by its item id.
pub struct ShieldsConfig { shields: BTreeMap<String, ShieldDef> } // All shields, keyed by item id.
ShieldsConfig::from_json(raw: &str) -> Result<Self, String> // Parses shield tuning from JSON text.
ShieldsConfig::from_repo() -> Result<Self, String> // Loads `data/shields.json` from the repository root.
ShieldsConfig::get(&self, item_id: &str) -> Option<&ShieldDef> // The shield for an item id, if that item is a shield.
pub fn shared() -> &'static ShieldsConfig // The running game's shield tuning, loaded once (V10 P3 RG: shared by the app and the raiders).

rotland/src/shields/held.rs
pub fn shield_in_bag(inv: &Inventory, cfg: &ShieldsConfig, hotbar_slots: usize) -> Option<String> // The first shield item id in the hotbar slots (the first `hotbar_slots` bag slots), if any.
pub fn sync_held(held: &mut Option<HeldShield>, bag_id: Option<&str>, cfg: &ShieldsConfig, raise: bool) // Keeps `held` in step with the bag. A new shield starts fresh; no shield clears it.
pub fn block_bites(held: &mut Option<HeldShield>, cfg: &ShieldsConfig, forward: [f32 // Runs melee bites through a raised shield. Returns the damage per bite that still gets through.
pub fn block_bites_cost(held: &mut Option<HeldShield>, cfg: &ShieldsConfig, forward: [f32 // Same as `block_bites`, and also returns the stamina the blocks cost in total.
pub fn block_bullet(held: &mut Option<HeldShield>, cfg: &ShieldsConfig, forward: [f32 // Runs one bullet or spitter-spit hit through a raised shield. Returns the damage that gets through.

rotland/src/shields/mod.rs
pub mod block
pub mod config
pub mod held

rotland/src/shooting/aim.rs
pub const THIRD_PERSON_AIM_FOV: f32 // Camera aim FOVs from scripts/Player/CameraRig.cs.
pub const FIRST_PERSON_AIM_FOV: f32
pub fn aim_fov(weapon: &WeaponDef, first_person: bool) -> Option<f32> // Aim FOV for a weapon: scope FOV if scoped (including scoped crossbows), else 50 deg for 1st-person or 55 deg for 3rd-person.
pub fn converged_shot(eye: Vec3, aim: Vec3, muzzle: Vec3, focus: Option<f32>, range: f32) -> (Vec3, Vec3) // Where a shot starts and which way it points. The camera ray finds the world point under the

rotland/src/shooting/events.rs
pub struct ShootInput { fire_pressed: bool, fire_held: bool, reload_pressed: bool, aiming: bool, ammo_index: u8 } // Player shooting input for the current frame.
pub struct ShootEvents { shots_fired: u32, hits: u32, kills: u32, noise: Option<Noise>, reload_started: bool, ammo: (u32, u32), empty_click: bool, jammed: bool, broken: bool, bash: bool, fired_weapon: Option<String>, impacts: Vec<ShotImpact> } // Events and outcome produced by one shooting update frame.
pub struct ShotImpact { point: glam::Vec3, normal: glam::Vec3 } // One shot that hit the world (not a zombie or animal).

rotland/src/shooting/mod.rs
pub struct Shooting { guns: HashMap<String, Gun>, shot_cooldowns: HashMap<String, f32>, rng: GunRng, active_weapon: Option<String> } // The player's shooting state: owns magazine counts for all guns used, and the spread RNG.
Shooting::new(seed: u64) -> Self
Shooting::sync_mag_cap(&mut self, weapon_id: &str, max_mag: u32) // Clamps a cached magazine if an attachment removal reduced `max_mag`.
Shooting::is_reloading(&self) -> bool // True while the gun in hand is reloading (feeds first-person motion).
Shooting::gun(&self, weapon_id: &str) -> Option<&Gun> // Read-only access to a gun's state.
Shooting::magazine_rounds(&self, weapon_id: &str) -> Option<u32> // Rounds in one gun's magazine, if that gun has been used or restored.
Shooting::all_magazines(&self) -> HashMap<String, i32> // Rounds in every gun's magazine (saved so a load restores them all).
Shooting::restore_magazines(&mut self, rounds: &HashMap<String, i32>) // Restores saved magazines. Negative values are skipped; clamping to the magazine size
Shooting::set_magazine(&mut self, weapon_id: &str, rounds: u32) // Sets the rounds in a gun's magazine (test hook and save loading).

rotland/src/shooting/targets.rs
pub const HEAD_HEIGHT_OFFSET: f32 // Height of the zombie's head centre relative to its feet (metres).
pub const HEAD_RADIUS: f32 // Radius of the head sphere target (metres).
pub trait TargetWorld // Abstraction over zombie target querying and damage application.
TargetWorld::gun_targets(&self) -> Vec<GunTarget>
TargetWorld::hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool

rotland/src/shooting/tests_auto.rs

rotland/src/shooting/tests_gun.rs

rotland/src/shooting/tests_helpers.rs

rotland/src/shooting/tests_magazine.rs

rotland/src/shooting/update.rs
Shooting::update_targets<T: TargetWorld>(&mut self, dt: f32, input: ShootInput, weapon: &WeaponDef, eye: Vec3, aim_dir: Vec3, inventory: &mut Inventory, targets: &mut T, physics: &PhysicsWorld,) -> ShootEvents // One frame of shooting logic against any `TargetWorld` (enables pure tests without GPU).
Shooting::update_targets_with_wear<T: TargetWorld>(&mut self, dt: f32, input: ShootInput, weapon: &WeaponDef, eye: Vec3, aim_dir: Vec3, inventory: &mut Inventory, targets: &mut T, physics: &PhysicsWorld, condition: f32, wear_cfg: &game::WearConfig, ammo: &game::AmmoRegistry,) -> ShootEvents // One frame of shooting logic with weapon condition wear, jams, broken gating, and spread scaling.

rotland/src/siege_view.rs
pub fn draw_base_alert(ctx: &egui::Context, fraction: f32) // Draws a calm, red-edged warning banner below the compass that fades smoothly with `fraction`.
pub fn draw_part_health(ctx: &egui::Context, name: &str, fraction: f32) // Draws a compact label and thin green-to-amber-to-red health bar just below the screen centre

rotland/src/sky_play.rs
pub struct SkyWeatherDef { cover: f32, grey: f32, speed_mult: f32 } // Cloud cover, greyness and speed multiplier for one weather kind in `data/sky.json`.
pub struct SkyData { cloud_scale: f32, cloud_softness: f32, cloud_alpha: f32, wind_uv_per_mps: f32, sunlit_color: [f32; 3], shadow_color: [f32; 3], overcast_tint: [f32; 3], fog_tint_blend: f32, weather: [SkyWeatherDef; WeatherKind::COUNT], biome_fog_tint: [Vec3; BiomeId::COUNT] } // Validated sky, cloud, and per-biome fog configuration loaded from `data/sky.json`.
SkyData::load() -> Result<Self, String> // Loads `data/sky.json` via `paths::repo_path`.
SkyData::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads sky configuration from an explicit path.
SkyData::from_json(json: &str) -> Result<Self, String> // Parses and validates sky configuration from a JSON string.
SkyData::weather_def(&self, kind: WeatherKind) -> SkyWeatherDef // Cloud parameters for `kind`.
SkyData::biome_fog_tint(&self, biome: BiomeId) -> Vec3 // Normalized `0..=1` fog tint for `biome`.
pub struct SkyPlay { data: SkyData, renderer: SkyRenderer, wind_offset: Vec2 } // Active cloud simulation and per-biome fog tint controller.
SkyPlay::new(gpu: &Gpu, data: SkyData) -> Self // Creates a new sky controller backed by `data/sky.json` and a GPU cloud renderer.
SkyPlay::tick(&mut self, dt: f32, weather: Option<&WeatherState>) // Advances cloud wind drift by `dt` seconds.
SkyPlay::apply_biome_fog(&self, lighting: &mut Lighting, player_pos: Vec3, generator: &WorldGenerator) // Blends `lighting.fog_color` toward the player's current biome tint from `data/sky.json`.
SkyPlay::params(&self, camera: &Camera, lighting: &Lighting, weather: Option<&WeatherState>) -> SkyParams // Computes per-frame [`SkyParams`] from the current weather, camera, and day/night lighting.
SkyPlay::draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, lighting: &Lighting, weather: Option<&WeatherState>,) // Draws the clouds over uncovered sky pixels after `LitRenderer::draw`.

rotland/src/stadium_horde_play.rs
pub const STADIUM_ROUTE_ID: u32 // A route id no avenue uses: keeps these zombies out of the director and the avenue herd code.
pub struct StadiumHordeRuntime { cfg: Option<StadiumHordeConfig>, cfg_loaded: bool, site: Option<StadiumSite>, members: Vec<RealMember>, killed: Vec<usize>, last_hour: f32 } // Real zombies of the stadium horde. Default is "no horde yet".
pub fn boss_spot(world_gen: &WorldGenerator, physics: &PhysicsWorld) -> Option<Vec3> // World spot at the stadium's middle (where the Stadium Brute boss stands), when this world
StadiumHordeRuntime::real_count(&self) -> usize // Number of real horde zombies tracked right now (for the stats).
StadiumHordeRuntime::split(&self, hour: f32) -> Option<HordeSplit> // Inside and outside counts at `hour`, once the config is loaded (None before the first tick).
StadiumHordeRuntime::tick(&mut self, hour: f32, player: Vec3, hard_cap: usize, zombies: &mut Zombies, physics: &PhysicsWorld, world_gen: &WorldGenerator,) // One frame: drop the real members that are far or lost, then make real the members in

rotland/src/stealth_play.rs
pub struct StealthSense { visibility: f32, noise_radius_m: f32 } // What the stealth rules say about this frame.
pub fn underground(world_gen: Option<&WorldGenerator>, at: Vec3) -> bool // True when the player is under the ground surface (the mine, a subway station or a tunnel).
pub fn sense(hour: f32, flashlight: bool, player: Option<&game::Player>, world_gen: Option<&WorldGenerator>, armor_noise: f32,) -> StealthSense // Visibility and footstep noise for this frame.

rotland/src/storage_hold.rs
pub enum HoldEvent { Idle, Tap, Open } // What the timer says this frame.
pub struct HoldKey { down: bool, held_s: f32, fired: bool } // One E press, followed frame by frame.
HoldKey::step(&mut self, held: bool, dt: f32, hold_s: f32) -> HoldEvent // Moves the timer on by one frame. `held` is E down now, `dt` the frame time in seconds.
HoldKey::reset(&mut self) // Forgets the press (used when storage is not possible here).
pub fn hold_seconds() -> f32 // The hold time from `data/motor_boat.json`, read once. If the data cannot be read, storage never
pub fn load_hold_config() -> HoldConfig // The hold config from `data/motor_boat.json`, or an empty one (with a warning) if it fails.

rotland/src/storage_play.rs

rotland/src/storage_play/demo.rs
pub fn list_label(target: Option<&StorageTarget>) -> &'static str // The column heading of the storage's contents. No storage (the car trunk default) reads "In the trunk".
pub fn demo_car_spot(player: Vec3) -> Vec3 // Where the `--storage=car` test car is parked: beside the player, in reach of the trunk screen.
pub fn apply_storage_demo(demo: Option<&StorageDemo>, actors: &mut ActorsState, ui: &mut UiState) // `--storage=car|saddlebags|hold` (R61-08 pictures, test only): opens the trunk screen on a storage.

rotland/src/storage_play/rules.rs
pub const CLOSE_DIST_M: f32 // The storage screen closes when the player is farther than this (the car trunk rule, frame_camp.rs).
pub struct StorageFacts { player_dist_m: f32, horse_saddled: bool, horse_stopped: bool, riding: bool, car_gone: bool, cart_gone: bool } // What the close rule looks at, measured this frame.
pub fn should_close(target: &StorageTarget, facts: StorageFacts) -> bool // The close rule per storage. Car: the car is gone or driven, or the player walked off.
pub fn close_facts(target: &StorageTarget, player: Vec3, riding: bool, cars: Option<&Cars>, horse: Option<&HorseSim>, boats: Option<&BoatWorld>, carts: Option<&Carts>, rafts: Option<&crate::rafts::RaftWorld>,) -> StorageFacts // Reads the facts the close rule needs for one open storage.
pub fn open_prompt(target: &StorageTarget) -> &'static str // The E prompt for opening a storage.
pub fn store_mut<'a>(target: &StorageTarget, cars: Option<&'a mut Cars>, horse: Option<&'a mut HorseSim>, boats: Option<&'a mut BoatWorld>, carts: Option<&'a mut Carts>, rafts: Option<&'a mut crate::rafts::RaftWorld>,) -> Option<&'a mut Inventory> // The store the trunk screen moves items into. `None` when that storage is not there.
pub fn store_ref<'a>(target: &StorageTarget, cars: Option<&'a Cars>, horse: Option<&'a HorseSim>, boats: Option<&'a BoatWorld>, carts: Option<&'a Carts>, rafts: Option<&'a crate::rafts::RaftWorld>,) -> Option<&'a Inventory> // The store for reading (the screen's list). Same rule as `store_mut`.
pub fn open_screen(key: String, open_trunk: &mut Option<String>, hub: &mut Option<hub_ui::HubUiState>) // Opens the trunk screen on a storage key (the same state the car E press sets).

rotland/src/streaming.rs
pub const LOAD_RADIUS: i32 // High preset values (today). The Graphics setting can change them at runtime (R54-01).
pub const UNLOAD_RADIUS: i32
pub const MAX_UNLOAD_RADIUS: i32 // Largest unload radius any preset may use (V22-T3). Far tower draw range follows this, not the preset.
pub struct StreamRadius { load: i32, unload: i32 } // Chunks loaded around the player and kept before they are dropped (R54-01).
pub struct LoadedChunk { ground: GpuMesh, curbs: Option<GpuMesh>, origin: Vec3, placed: Vec<Placed>, cells: PropCells, cells_dirty: bool, crates: Vec<LootSpot>, ladders: Vec<LadderRail>, trees: Vec<TreeSlot>, pois: Vec<PoiInstance>, colliders: Vec<ColliderHandle> }
pub struct TreeSlot { index: usize, model: String, position: Vec3, yaw: f32, scale: f32, placed: Option<usize>, collider: Option<ColliderHandle> } // One standing tree: its index among the chunk's props (the id Godot saves), where it is drawn and
pub struct Streamer { world_gen: Arc<WorldGenerator>, chunks: ChunkMap, in_flight: HashSet<IVec2>, tx: Sender<Built>, rx: Receiver<Built>, camp_chunk: IVec2, shapes: HashMap<String, Vec<Vec<[f32; 3]>>>, felled: HashSet<(IVec2, usize)>, dog_sites: Vec<DogPoiSite>, ladders: Vec<LadderRail>, extra_ladders: Vec<LadderRail>, stale: Vec<(IVec2, Vec<ColliderHandle>)>, generation: u64, deterministic: bool, radius: StreamRadius, far_scratch: Vec<IVec2>, missing_scratch: Vec<IVec2>, rx_scratch: Vec<Built> }
Streamer::new(world_gen: Arc<WorldGenerator>) -> Self
Streamer::set_radius(&mut self, radius: StreamRadius) // Sets the streaming radius from the graphics preset (R54-01). Takes effect on the next `update`.
Streamer::rebuild_dog_sites(&mut self) // Rebuilds cached dog POI sites across all currently loaded chunks.
Streamer::rebuild_ladders(&mut self) // Rebuilds cached ladder rails across all currently loaded chunks.
Streamer::reload_chunks(&mut self, coords: &[IVec2]) // Drops the loaded chunks in `coords` so they are built again on the next update (R44 rope ladder).
Streamer::is_ready_around(&self, at: Vec3) -> bool // True when every chunk within the load radius of `at` is on the GPU.
Streamer::update(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, physics: &mut PhysicsWorld, player: Vec3,) // Call once per frame with the player's position.
Streamer::fell(&mut self, physics: &mut PhysicsWorld, coord: IVec2, index: usize) -> Option<TreeSlot> // A tree has been felled: it stops being solid and stays out when its chunk loads again.

rotland/src/streaming_metro.rs

rotland/src/streaming_metro/camp_model.rs
Streamer::set_camp_model(&mut self, model: &str) // Picks the camp settlement model (base or breached palisade). A change rebuilds the camp chunk.

rotland/src/streaming_metro/chunk_upload.rs

rotland/src/streaming_metro/collider_shapes.rs

rotland/src/streaming_metro/metro_chunk.rs

rotland/src/streaming_sync.rs
Streamer::chunks_in_order(&self) -> Vec<&LoadedChunk> // The loaded chunks, sorted by position (a HashMap's order changes from run to run).

rotland/src/sweep/checks/fps.rs
pub fn check(ctx: &Ctx) -> Vec<String>

rotland/src/sweep/checks/logs.rs
pub fn check(ctx: &Ctx) -> Vec<String>
pub fn is_problem(line: &str) -> bool // The log line format is `HH:MM:SS LEVEL target: text`, level padded to 5 characters.

rotland/src/sweep/checks/mod.rs
pub mod stuck
pub struct Ctx<'a> { avg_fps: Option<f32>, fps_floor: f32, since: Duration, actors: &'a ActorsState, play: &'a PlaySide, world: &'a WorldState, library: &'a PropLibrary }
pub fn run(ctx: &Ctx) -> Vec<(&'static str, Vec<String>)> // Each check name with its detail lines (empty when the check passes).

rotland/src/sweep/checks/models.rs
pub fn check(ctx: &Ctx) -> Vec<String>
pub fn is_missing_model(line: &str) -> bool

rotland/src/sweep/checks/prompts.rs
pub fn check(ctx: &Ctx) -> Vec<String>

rotland/src/sweep/checks/props.rs
pub fn check(ctx: &Ctx) -> Vec<String>

rotland/src/sweep/checks/stand_spot.rs
pub fn check(ctx: &Ctx) -> Vec<String>

rotland/src/sweep/checks/stuck.rs
pub struct Tracker { seen: HashMap<u64, (Vec3, Instant)> } // Per zombie id: where it was when its window started, and when that was.
Tracker::clear(&mut self)
Tracker::track(&mut self, actors: &ActorsState) -> Vec<String> // Called once per frame. Returns detail lines for stuck chasers (at most 5, one per stuck window).

rotland/src/sweep/checks/zombies.rs
pub fn check(ctx: &Ctx) -> Vec<String>

rotland/src/sweep/config.rs
pub struct SweepConfig { wait_frames: u32, fps_floor: f32 }
SweepConfig::load() -> Self

rotland/src/sweep/format.rs
pub fn header(stops: usize) -> String // The first line of the report: how many stops, and what the sweep does not check yet.
pub fn problem_line(stop: &str, check: &str, detail: &str) -> String
pub fn count_line(problems: usize) -> String

rotland/src/sweep/mod.rs
pub fn enable(out: &str) // `--sweep` (with `--sweep-out=<file>`): arms the walk. It starts once the world is loaded.
pub fn finished() -> bool // True once the walk is over and the report is written: the game then quits.
pub fn step(actors: &mut ActorsState, ws: &WorldState, play: &PlaySide, library: &PropLibrary) // Runs once per frame. Does nothing unless `enable` was called.

rotland/src/sweep/stops.rs
pub struct Stop { name: String, x: f32, z: f32 }
pub fn build(wgen: &WorldGenerator) -> Vec<Stop>
pub fn territory_stops(text: &str) -> Vec<Stop> // Pure: the territory centres from the text of `data/region.json`.

rotland/src/sweep/thresholds.rs
pub const PROP_FLOAT_M: f32 // A prop whose origin is this far above the ground under it is floating.
pub const PROP_BURY_M: f32 // A prop whose origin is this far below the ground is buried.
pub const INSIDE_RAY_M: f32 // A ray this short from a body point counts as starting inside a solid.
pub fn fps_below(avg: f32, floor: f32) -> bool // True when the average FPS is under the floor.
pub fn stuck(moved_m: f32, waited_s: f32, window_s: f32, moved_min_m: f32) -> bool // True when a chasing zombie moved less than `moved_min_m` in `window_s` seconds (it is stuck).
pub fn prop_offset_problem(offset_m: f32) -> Option<&'static str> // `floating` or `buried` for a prop whose origin is `offset_m` above the ground (negative = below).
pub fn inside_solid(hit_distance: Option<f32>) -> bool // True when a ray from inside a solid hit it at once (its distance is about zero).

rotland/src/swim_view.rs
pub fn draw_water_warning(ctx: &egui::Context, warning: WaterWarning, stamina_fraction: f32,) // Draws the deep-water stamina/drowning warning. Draws nothing and requests no repaint for `None`.

rotland/src/temperature_play.rs
pub const CAMPFIRE_WARMTH_RADIUS_M: f32 // Radius around a lit campfire that counts as `near_fire` (metres).
pub struct TemperatureTickInput<'a> { dt: f32, player_pos: Vec3, hour: f32, biome_registry: &'a BiomeRegistry, biome_sample: &'a BiomeSample, weather: &'a WeatherState, lit_campfires: &'a [Vec3], in_camp: bool, indoors: bool, inventory: &'a Inventory, clothing_insulation: f32, season_temp_offset_c: f32, blizzard_strength: f32 } // Per-frame world and player inputs for [`TemperaturePlay::tick`].
pub struct TemperatureTickResult { ambient_c: f32, value: f32, state: TempState, thirst_mult: f32, stamina_regen_mult: f32, health_damage: f32, damage_cause: Option<&'static str>, triggered_hint: Option<&'static str> } // Effects produced by a single [`TemperaturePlay::tick`] call.
pub struct TemperaturePlay { body: BodyTemp, data: TemperatureData, wearable_items: Vec<WearableWarmthItem>, hand_warmer_duration_secs: f32, hand_warmer_remaining: f32, hud_tier: u8, cold_hint_seen: bool, hot_hint_seen: bool, last_ambient_c: f32 } // Runtime owner of player body warmth, active hand-warmer timer, and item warmth lookup.
TemperaturePlay::new(data: TemperatureData, items_json_path: &Path) -> Result<Self, String> // Creates a new `TemperaturePlay` by reading warmth item stats from `items_json_path`.
TemperaturePlay::from_items_json(data: TemperatureData, items_json: &str) -> Result<Self, String> // Creates a new `TemperaturePlay` from in-memory `items.json` text.
TemperaturePlay::activate_hand_warmer(&mut self, inventory: &mut Inventory) -> bool // Consumes one `hand_warmer` from `inventory` and starts its warmth timer.
TemperaturePlay::tick(&mut self, input: &TemperatureTickInput<'_>, thirst: Option<&mut NeedStat>,) -> TemperatureTickResult // Advances body warmth by `input.dt`, updates `thirst.rate_multiplier` when given,
TemperaturePlay::hud_info(&self, biome_tier: u8) -> WarmthHudInfo // Builds a HUD snapshot for `rotland_ui::hud::warmth::draw_warmth_bar`.
TemperaturePlay::value(&self) -> f32 // Current body warmth value (0..=100) for saving.
TemperaturePlay::apply_save(&mut self, saved: Option<f32>) // Restores body warmth from a saved world snapshot (`None` resets to comfy `50.0`).
TemperaturePlay::state(&self) -> TempState // Current temperature state band.
TemperaturePlay::hand_warmer_remaining(&self) -> f32 // Seconds remaining on the active hand warmer (`0.0` when inactive).
TemperaturePlay::last_ambient_c(&self) -> f32 // Last computed ambient temperature in degrees Celsius.

rotland/src/terrain.rs
pub fn chunk_vertices(world_gen: &WorldGenerator, coord: IVec2) -> (Vec<ColorVertex>, Vec<f32>) // The chunk's drawable vertices and its 33x33 heights (for collision).
pub fn chunk_of(p: Vec3) -> IVec2

rotland/src/towers/climb.rs
pub fn climb_block(input: &Input, dt: f32, play: &mut PlaySide, actors: &mut ActorsState, ui: &mut UiState,) // Steps the tower climb prompt and the E hold. Wired at the end of `frame_world`.

rotland/src/towers/colliders.rs

rotland/src/towers/mod.rs

rotland/src/towers/play.rs
pub struct TowerTarget { index: usize, at_top: bool, distance: f32 } // What the player can climb right now.
pub struct TowerPlay { towers: Towers, cfg: Option<TowerConfigData>, sites: Vec<TowerSite>, built: bool, colliders_added: bool, hold: ClimbHold, hold_index: Option<usize>, pending_save: Option<serde_json::Value> } // The tower runtime: the pure tower state plus the world positions and the climb hold.
TowerPlay::ensure_built(&mut self, world_gen: &WorldGenerator) // Builds the towers from the world seed once. Does nothing after that.
TowerPlay::ensure_colliders(&mut self, physics: &mut PhysicsWorld) // Adds one compound collider per tower (four legs and the top platform) once.
TowerPlay::to_save(&self) -> serde_json::Value // The save value stored under `towers`.
TowerPlay::load_from_save(&mut self, value: &serde_json::Value) // Restores the saved climbed flags.
TowerPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The drawn towers this frame.
TowerPlay::target(&self, player: Vec3) -> Option<TowerTarget> // The nearest tower in reach, if any.
TowerPlay::destination(&self, index: usize, at_top: bool) -> Option<Vec3> // Where the climb of `index` puts the player: the top platform, or the base from the top.
TowerPlay::step_hold(&mut self, index: usize, held: bool, dt: f32) -> bool // Steps the E hold for tower `index`; true when it completes.
TowerPlay::mark_climbed(&mut self, index: usize) // Marks tower `index` climbed (the map reveal happens in the frame step).
TowerPlay::take_pending(&mut self) -> Vec<Vec2> // Positions of the towers climbed since the last call.
TowerPlay::reset_hold(&mut self) // Forgets a half-done hold.
TowerPlay::hold_progress(&self) -> f32 // How far the current hold has gone (0..1).
TowerPlay::reveal_radius(&self) -> f32 // The map fog radius shown after a climb.
TowerPlay::marker_label(&self) -> &str // The map pin label shown after a climb.
TowerPlay::marker_color(&self) -> &str // The map pin colour key shown after a climb.

rotland/src/towers/step.rs
pub fn step(world: &mut WorldState, play: &mut PlaySide) // Steps the radio towers. Wired in `app/frame_sim.rs`.

rotland/src/toxic_cloud_view.rs
pub const PROP_NAME: &str // Prop model name generated by R32-09 (`assets/models/props/toxic_puff.glb`). // new: DECISIONS 2026-11-25
pub const MAX_CLOUDS: usize // Maximum simultaneous clouds rendered; oldest is replaced when exceeded. // new: DECISIONS 2026-11-25
pub const PUFFS_MIN: usize // Minimum puffs per cloud. // new: DECISIONS 2026-11-25
pub const PUFFS_MAX: usize // Maximum puffs per cloud. // new: DECISIONS 2026-11-25
pub const SCALE_MIN: f32 // Minimum initial uniform scale of a puff prop. // new: DECISIONS 2026-11-25
pub const SCALE_MAX: f32 // Maximum initial uniform scale of a puff prop. // new: DECISIONS 2026-11-25
pub const FADE_OUT_SECONDS: f32 // Duration at the end of a cloud's life over which puffs scale down to zero. // new: DECISIONS 2026-11-25
pub struct PuffInstance { position: Vec3, yaw: f32, scale: f32 } // World-space transform for one rendered `toxic_puff` prop instance.
PuffInstance::matrix(&self) -> Mat4 // Model matrix combining uniform scale, Y rotation and world translation.
pub struct ToxicCloudView { clouds: Vec<Cloud>, rng: u64 } // Manages active visual toxic clouds and emits `toxic_puff` prop instances each frame.
ToxicCloudView::new() -> Self
ToxicCloudView::spawn(&mut self, origin: Vec3, radius: f32, duration: f32) // Spawns a new visual toxic cloud at `origin` with `radius` and `duration`.
ToxicCloudView::update(&mut self, dt: f32) // Advances all clouds by `dt` seconds and drops expired ones.
ToxicCloudView::fill_instances(&self, out: &mut Vec<PuffInstance>) // Fills `out` with the current frame's `toxic_puff` prop instances.
ToxicCloudView::instances(&self) -> Vec<PuffInstance> // Convenience helper returning a fresh vector of active puff instances.
ToxicCloudView::cloud_count(&self) -> usize // Number of currently active clouds (at most `MAX_CLOUDS`).

rotland/src/train_play.rs
pub const TRAIN_ID: &str // The one train in the world.
pub struct TrainWorld { state: TrainState, cfg: TrainConfig, picker: Option<TrainPicker>, block_zombies: Vec<u64>, climb_zombies: Vec<u64>, wreck_s: Option<f32>, near_station: Option<usize>, turret_cool: f32 } // The moving train and the things a ride leaves behind.
TrainWorld::new(world_gen: &WorldGenerator, saved: Option<&serde_json::Value>, seed: u64) -> Self // A new or restored train. A missing save value starts the train at station 0.
TrainWorld::riding(&self) -> bool // True while the player rides.
pub fn step_frame(dt: f32, input: &engine::Input, interact: winit::keyboard::KeyCode, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide,) // One frame of the train. Runs even when nobody rides (the timetable keeps going).
pub fn seat_track_distance(train: &TrainWorld) -> f32 // Where the carriage rear platform is at the current train distance.
pub fn ride_line(train: &TrainWorld, wgen: &WorldGenerator) -> Option<String> // A short HUD line while riding (the stop picked and the next stop).
pub fn block_line(train: &TrainWorld) -> Option<&'static str> // The prompt while a block waits: what to clear.

rotland/src/train_play/board.rs
pub struct TrainPicker { station: usize, options: Vec<usize> } // The numbered stop list shown after pressing E at a station.
pub fn step(input: &Input, interact: KeyCode, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, train: &mut TrainWorld, wgen: &WorldGenerator,) // Boarding and exiting one frame.
pub fn toast(play: &mut PlaySide, text: impl Into<String>) // A short message in the existing HUD toast line.

rotland/src/train_play/events.rs
pub fn apply(event: TrainEvent, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, train: &mut TrainWorld, wgen: &WorldGenerator,) // Applies one timetable event.
pub fn check_cleared(input: &Input, interact: KeyCode, world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, train: &mut TrainWorld,) // Clears a block once its zombies are dead (or E at the wreck), and gets the train moving.
pub fn alight(world: &WorldState, actors: &mut ActorsState, play: &mut PlaySide, train: &mut TrainWorld, wgen: &WorldGenerator, station: usize,) // Steps the player off at a station platform.

rotland/src/train_play/pose.rs
pub fn seat(world: &WorldState, actors: &mut ActorsState, train: &TrainWorld) // Puts the player on the train when riding; does nothing otherwise.

rotland/src/train_play/turret.rs
pub fn step(dt: f32, actors: &mut ActorsState, train: &mut TrainWorld, wgen: &WorldGenerator) // Counts the turret cooldown down and fires when it is ready and the car owns the turret.

rotland/src/train_save.rs
pub const KEY: &str // The key in `systems.extra` (same as `game::train::SAVE_KEY`).
pub fn to_extra(train: &TrainWorld) -> Value // The save value for the current train.

rotland/src/traps/mod.rs

rotland/src/traps/place.rs
pub fn is_trap_part(part: &str) -> bool // True for the trap entries added to the build mode part list.
pub fn update_ghost(state: &mut BuildModeState, camera: &Camera, physics: &PhysicsWorld) // Aims the trap ghost at the physics hit under the camera and marks it placeable.
pub fn try_place(state: &mut BuildModeState, traps: &mut TrapPlay, inventory: Option<&mut Inventory>,) -> bool // Places the selected trap, taking its item from the bag.
pub fn try_remove(state: &mut BuildModeState, traps: &mut TrapPlay, inventory: Option<&mut Inventory>,) -> bool // Removes the trap under the ghost and gives its item back (a worn-out trap gives nothing).

rotland/src/traps/play.rs
pub struct TrapPlay { traps: Traps, lights: Vec<SpotLight>, cfg: Option<TrapConfigData>, timer: f32 } // The trap runtime: the pure trap state plus the loaded numbers, the frame timer and the lights.
TrapPlay::config(&mut self) -> Option<&TrapConfigData> // The trap numbers, read once from data/traps.json.
TrapPlay::check_delay(&mut self, dt: f32, every: f32) -> Option<f32> // Counts `dt` and returns the seconds since the last check once `every` is reached.
TrapPlay::place(&mut self, kind: &str, position: Vec3, yaw: f32) -> bool // Places a trap of `kind` (data) at a spot. False when the kind is unknown.
TrapPlay::remove_nearest(&mut self, at: Vec3) -> Option<String> // Removes the trap nearest `at` and returns the item to refund (empty when it was worn out).
TrapPlay::to_save(&self) -> serde_json::Value // The save value stored under `traps`.
TrapPlay::load_from_save(&mut self, value: &serde_json::Value) // Restores the placed traps from a save.
TrapPlay::reload_near(&mut self, at: Vec3, inventory: &mut game::Inventory) // Reloads turrets within reach of the player from the bag.
TrapPlay::placed(&self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary,) -> Vec<Placed> // The drawn traps this frame (spent ones are already gone from the list).

rotland/src/traps/step.rs
pub fn step(dt: f32, actors: &mut ActorsState, play: &mut PlaySide) // Steps the traps. Wired in `app/frame_sim.rs`.

rotland/src/trunk_play.rs
pub const INTERACT_RANGE: f32 // Maximum reach distance in meters from player to car trunk marker (scripts/Player/PlayerInteractor.cs:16).
pub const HALF_CONE_DEGREES: f32 // Half-cone angle in degrees for interaction targeting (scripts/Player/PlayerInteractor.cs:18).
pub const DEFAULT_TRUNK_LOCAL: Vec3 // Default local position of the car's trunk marker in Godot coordinates (test fallback).
pub const OPEN_TRUNK_PROMPT: &str // Prompt text for opening a car trunk (scripts/Vehicles/CarPoint.cs:33).
pub fn open_trunk_prompt() -> &'static str // Returns the prompt text for opening a car trunk ("[E] Open trunk").
pub fn trunk_in_front(cars: &Cars, player: Vec3, facing: Vec3, trunk_local: Vec3,) -> Option<String> // Finds the parked car whose trunk marker is within reach in front of the player.
pub fn trunk_in_front_default(cars: &Cars, player: Vec3, facing: Vec3) -> Option<String> // Finds the parked car using the default trunk marker local position.
pub fn apply_trunk_action(action: &HubAction, car: &mut Car, bag: &mut Inventory, items: &ItemRegistry,) -> Option<String> // Moves items between player bag and car trunk based on the action.
pub fn apply_storage_action(action: &HubAction, store: &mut Inventory, bag: &mut Inventory, items: &ItemRegistry,) -> Option<String> // Moves items between the player bag and any storage (car trunk, saddlebags, boat hold).

rotland/src/vehicle_bay/input.rs
pub const KEY: KeyCode // The key that opens the bay.
pub const PROMPT: &str // The prompt text shown while a parked car is in reach.
pub fn car_in_reach(actors: &ActorsState, ppos: Vec3) -> Option<String> // The id of the car in reach of the player when on foot (not driving or riding).
pub fn on_key(input: &Input, dev_typing: bool, actors: &ActorsState, ui: &mut UiState) // Y next to a parked car opens its bay (not while another screen is open or the player types).
pub fn draw(ctx: &egui::Context, ui: &mut UiState, actors: &mut ActorsState, play: &mut PlaySide) // Draws the open bay, applies the player's pick, and closes it on Esc or the close action.

rotland/src/vehicle_bay/mod.rs
pub mod input
pub mod play
pub mod view

rotland/src/vehicle_bay/play.rs
pub struct VehicleBayPlay { car_id: String, screen: VehicleBayUiState } // One open vehicle bay screen.
VehicleBayPlay::new(car_id: impl Into<String>) -> Self
pub fn apply(play: &mut VehicleBayPlay, car: &mut Car, bag: &mut Inventory, row: usize) -> String // Uses the picked row. Rows come first for the five wear parts, then the five armor pieces.

rotland/src/vehicle_bay/view.rs
pub fn build_view(car: &Car, bag: &Inventory, cfg: &VehicleArmorConfig) -> VehicleBayView // The panel: a header with hull and fuel, then one row per wear part and one per armor piece.

rotland/src/view_cull/buffer.rs
pub struct OcclusionBuffer { width: usize, height: usize, depth: Vec<f32>, view_proj: Mat4, near: f32 } // A conservative depth picture of this frame's occluders.
OcclusionBuffer::build(occluders: &[Occluder], view_proj: Mat4, near: f32, cfg: &CullConfig) -> Self // Rasterizes `occluders` into a `cfg.buffer_width` x `cfg.buffer_height` depth picture.
OcclusionBuffer::hides_aabb(&self, min: Vec3, max: Vec3) -> bool // True only when every pixel of the box's screen rectangle is covered by an occluder that
OcclusionBuffer::depth_at(&self, x: usize, y: usize) -> f32 // Stored depth at a pixel (tests read it to check the picture independently).
OcclusionBuffer::dimensions(&self) -> (usize, usize)
OcclusionBuffer::view_proj(&self) -> Mat4

rotland/src/view_cull/config.rs
pub struct CullConfig { occlusion: bool, buffer_width: usize, buffer_height: usize, max_occluders: usize, occluder_shrink: f32, min_occluder_size: f32, occluder_near: f32 } // Everything the occlusion pass needs to know, in one value so tests can pass their own.
CullConfig::validate(&self, origin: &str) // Checks the numbers make sense (an empty picture or a box bigger than its model is a bug).
pub fn config() -> &'static CullConfig // The occlusion settings from `data/view_culling.json`, read once.
pub struct OccluderNames { include: Vec<String>, exclude: Vec<String> } // Which models may occlude (V22-T4): a name must contain an `occluderNames` entry and no
OccluderNames::new(include: Vec<String>, exclude: Vec<String>) -> Self
OccluderNames::allows(&self, id: &str) -> bool // True when the model named `id` is a solid mass allowed to occlude.
pub fn occluder_names() -> &'static OccluderNames // The occluder name lists from `data/view_culling.json`, read once.

rotland/src/view_cull/mod.rs
pub struct OcclusionStats { cells: usize, objects: usize } // How much the occlusion pass skipped this frame (reported in `--stats`).

rotland/src/view_cull/occluder.rs
pub struct LocalBox { centre: Vec3, half: Vec3 } // An inner box in a model's own space (origin at its feet, like the pack models).
pub trait OccluderSource // What a model library can say about a model: its solid inner box, if it is an occluder.
OccluderSource::occluder_box(&self, model: usize) -> Option<LocalBox>
pub struct Occluder { min: Vec3, max: Vec3 } // A world-space axis-aligned occluder box.
Occluder::corners(&self) -> [Vec3 // The eight corners (min/max combinations).
pub fn collect_occluders<'a>(placed: impl Iterator<Item = &'a Placed>, source: &impl OccluderSource, camera: Vec3, cfg: &CullConfig,) -> Vec<Occluder> // Collects the nearest occluder boxes from `placed`, dropping tiny, far-away and camera-touching
pub fn merge_columns(boxes: Vec<Occluder>) -> Vec<Occluder> // Merges boxes that share a footprint centre (rounded to whole metres) and stand one on another
pub fn world_bounds(local_min: Vec3, local_max: Vec3, matrix: &Mat4) -> (Vec3, Vec3) // World-space AABB of a model's local bounds after `matrix` (all eight corners transformed).

rotland/src/war_hordes/config.rs
pub struct WarHordesConfig { territory_range_m: f32, big_horde_min: f32, min_move_size: f32, march_days: f32, standins_per_horde: f32, min_standins: usize, max_standins: usize, max_columns: usize, min_player_dist_m: f32, fade_start_dist_m: f32, max_draw_dist_m: f32, column_spacing_m: f32, column_half_width_m: f32, max_column_length_m: f32 } // Tuning numbers for distant horde columns (`data/war_view.json`, `"hordes"` object).
WarHordesConfig::from_json(text: &str) -> Result<Self, String> // Parses the `"hordes"` object from `data/war_view.json` text.
WarHordesConfig::cached() -> &'static Self // Cached `"hordes"` config from `data/war_view.json` (falls back to defaults on read error).

rotland/src/war_hordes/mod.rs
pub mod config
pub mod path
pub struct WarHordesState { marches: Vec<HordeMarch> } // Tracks active `HordeMoved` marches fed from `RegionPlay::advance`.
WarHordesState::on_event(&mut self, day: i32, ev: &RegionEvent) // Records `HordeMoved` events from a daily region tick on `day`.
WarHordesState::prune(&mut self, current_day: i32) // Drops marches whose 1-day walk has completed by `current_day`.
WarHordesState::clear(&mut self) // Clears active marches (when loading a different save).
pub fn collect_standins(region: &crate::region_play::RegionPlay, day: i32, hour: f32, player: Vec3, terrain_height: &dyn Fn(f32, f32) -> f32,) -> Vec<FarStandin> // Collects all visible far-zombie stand-ins for active `HordeMoved` marches and nearby big hordes.

rotland/src/war_hordes/path.rs
pub const PHASE_BUCKETS: usize // Number of shared walk animation phase slots for far stand-ins.
pub struct HordeMarch { from: String, to: String, size: f32, start_day: i32 } // One `HordeMoved` event recorded on the day it started marching.
pub struct ColumnSpec { from: Vec2, to: Vec2, progress: f32, count: usize, seed: u64 } // Resolved world-space endpoints and count for one active marching column.
pub struct FarStandin { position: Vec3, yaw: f32, fade: f32, phase_slot: usize } // One distant zombie stand-in to render with the far-LOD walker mesh.
pub fn day_progress(day: i32, hour: f32) -> f32 // Continuous day timestamp (`0.0` at Day 1 00:00, `1.0` at Day 2 00:00).
pub fn march_progress(start_day: i32, now_day_f: f32, march_days: f32) -> Option<f32> // Progress in `0.0..=1.0` for a march started at the start of `start_day`, or `None` once done.
pub fn standin_count(horde_size: f32, cfg: &WarHordesConfig) -> usize // Stand-in count for a horde strength, clamped to `[min_standins, max_standins]`.
pub fn player_fade(dist_m: f32, min_dist_m: f32, fade_start_m: f32) -> f32 // Opacity factor by player distance: `0.0` at/inside `min_dist_m`, `1.0` beyond `fade_start_m`.
pub fn collect_columns(marches: &[HordeMarch], region_cfg: &RegionConfig, state: &RegionState, now_day_f: f32, player_xz: Vec2, cfg: &WarHordesConfig,) -> Vec<ColumnSpec> // Collects active `HordeMoved` columns plus ambient big-horde columns within `territory_range_m`.
pub fn layout_column(col: &ColumnSpec, player_xz: Vec2, cfg: &WarHordesConfig, terrain_height: &dyn Fn(f32, f32) -> f32, out: &mut Vec<FarStandin>,) // Expands one marching column into ground-snapped, distance-culled `FarStandin` instances.

rotland/src/war_smoke/columns.rs
pub struct SmokeColumn { id: String, center: [f32; 2], strength: f32, thin: bool } // One active smoke column at a territory centre.
pub fn record_event(event_days: &mut HashMap<String, i32>, day: i32, ev: &RegionEvent) // Records the latest day a territory suffered fall, owner change, or raid.
pub fn prune_old(event_days: &mut HashMap<String, i32>, now_day: i32, fade_days: f32) // Drops event timestamps that have completely faded out (or lie in the future after a load).
pub fn active_columns(cfg: &RegionConfig, state: &RegionState, event_days: &HashMap<String, i32>, smoke: &SmokeConfig,) -> Vec<SmokeColumn> // Computes all active smoke columns and their strengths from region state and recent events.

rotland/src/war_smoke/config.rs
pub struct SmokeConfig { fade_days: f32, threat_threshold: f32, threat_strength: f32, height_m: f32, thin_height_scale: f32, thin_width_scale: f32, size_base_m: f32, size_top_m: f32, rise_speed_mps: f32, drift_m: f32, base_offset_m: f32, particles_per_column: usize, thin_particles_per_column: usize, max_columns: usize, alpha_max: f32, smoke_color_bottom: [f32; 3], smoke_color_top: [f32; 3], glow_particles: usize, glow_height_m: f32, glow_size_m: f32, glow_color: [f32; 3], glow_alpha: f32, night_start_hour: f32, night_end_hour: f32 } // Tuning numbers for distant territory smoke plumes and night base glow.
pub fn parse_config(raw: &str) -> Result<SmokeConfig, serde_json::Error> // Parses the `"smoke"` section from a `data/war_view.json` string.
pub fn config() -> &'static SmokeConfig // Cached smoke tuning loaded once from `data/war_view.json` (falls back to defaults on error).

rotland/src/war_smoke/mod.rs
pub const SAVE_KEY: &str // Save key for the recent event days (`systems.extra`).
pub fn save_value() -> serde_json::Value // Save value: the latest event day of each territory (`{ "<territory>": day }`).
pub fn restore(saved: Option<&serde_json::Value>) // Restores the event days. An old save has no key: no smoke until new events happen.
pub fn on_event(day: i32, ev: &RegionEvent) // Records OwnerChanged, Overrun, and Raided region events from `RegionPlay::advance`.
pub fn fill_particle_fx(fx: &mut ParticleFx, region: &RegionPlay, world_gen: Option<&WorldGenerator>, hour: f32, time: f32, player: Vec3, suppressed: bool,) // Fills `ParticleFx`'s distant war-smoke buffers for the current frame.

rotland/src/war_smoke/plume.rs
pub fn is_night_hour(hour: f32, cfg: &SmokeConfig) -> bool // True when `hour` (0..24) falls in the night glow window (wraps across midnight).
pub fn build_vertices(columns: &[SmokeColumn], cfg: &SmokeConfig, time: f32, is_night: bool, ground_y: impl Fn(f32, f32) -> f32, alpha_out: &mut Vec<ParticleVertex>, add_out: &mut Vec<ParticleVertex>,) // Fills `alpha_out` (dark grey tall smoke columns) and `add_out` (night orange base glow).

rotland/src/water_view.rs
pub fn init(args: &EngineArgs) // Initializes water test flag from CLI options.
pub fn is_enabled() -> bool // Whether the water test view is active.
pub fn test_patch(spawn: Vec3, ground_y: f32) -> WaterPatch // Constructs a 200 x 200 m test patch at the camp ground height + 0.3 m, 60 m in front of spawn.
pub fn draw(gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, light: &Lighting, time: f32, world: &WorldState, spawn: Vec3,)

rotland/src/weather_play.rs
pub fn weather_kind_index(kind: WeatherKind) -> u32 // Maps a [`WeatherKind`] to the shader `kind_index` (`0` clear .. `4` fog).
pub fn weather_particle_kind_index(kind: WeatherKind, blizzard: bool) -> u32 // Maps weather kind to the shader `kind_index`, drawing snow flakes instead of rain streaks during a blizzard.
pub struct WeatherPlay { state: WeatherState, data: WeatherData, renderer: WeatherRenderer, forced: Option<WeatherKind>, seed: i32, fronts: Option<FrontConfig>, wetness: Wetness, wet_cfg: WetnessConfig } // Active weather system for the running game session.
WeatherPlay::new(gpu: &Gpu, seed: i32, data: WeatherData) -> Self // Creates a new weather controller backed by `data/weather.json` and a GPU particle renderer.
WeatherPlay::force(&mut self, kind: WeatherKind) // Forces `kind` at full intensity (`1.0`) for the rest of the run (used by `--weather=<kind>`).
WeatherPlay::tick(&mut self, dt_game: f32, player_pos: Vec3, generator: &WorldGenerator, day_f: f32, hour: f32, season_weather: [f32 // Advances the weather unless locked by `--weather`. `day_f` is the game day with the hour as a
WeatherPlay::seed(&self) -> i32 // R88: the world seed.
WeatherPlay::wetness(&self) -> f32 // R88: wetness of the ground, 0..1.
WeatherPlay::wet_darken(&self) -> f32 // R88: how much the wet ground darkens (0 dry .. `wet_look_darken` soaked).
WeatherPlay::set_wetness(&mut self, value: f32) // R88: sets the wetness (scenes; the weather then dries or wets it from there).
WeatherPlay::raining(&self) -> bool // R89: true while rain or a storm is falling (fire goes out in it).
WeatherPlay::wind(&self) -> Vec2 // R88: the wind now (x, z in m/s), for the zombies' smell and sound.
WeatherPlay::params(&self, camera_pos: Vec3, time: f32, blizzard: bool) -> WeatherParams // Builds GPU shader parameters for the current weather frame.
WeatherPlay::light_overrides(&self, player_pos: Vec3, generator: &WorldGenerator) -> WeatherLight // Computes fog distance scaling and biome/weather colour tints for [`crate::light::at_hour_weather`].
WeatherPlay::visibility(&self) -> f32 // Current sight visibility factor (`0..1`) for zombie senses.
WeatherPlay::noise_mask(&self) -> f32 // Current noise masking factor (`0..1`) for zombie senses.
WeatherPlay::to_save(&self) -> WeatherSaveData // Snapshots the active weather for world save serialization.
WeatherPlay::apply_save(&mut self, saved: Option<&WeatherSaveData>) // Restores weather from a saved world snapshot (`None` loads as clear weather).
WeatherPlay::draw(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, time: f32, blizzard: bool,) // Draws weather particles after the water pass when active weather is visible.

rotland/src/weight_play.rs
pub fn config() -> &'static WeightConfig // `data/weight.json`, read once. A broken file falls back to the built-in numbers.
pub fn status(play: &PlayState) -> (f32, f32, Encumbrance) // The bag weight, the limit, and the speed step the player is in.
pub fn apply(player: &mut game::Player, play: &mut PlayState) // One call from the movement frame: sets the bag's real cap, slows the walk and
pub fn hud_info(play: &PlayState) -> Option<rotland_ui::hud::WeightHudInfo> // The small HUD line while heavy; `None` under the limit.
pub fn carry_view(play: &PlayState) -> rotland_ui::hub_ui::CarryView // The bag header numbers: total weight, carry limit and quick pouch slots.

rotland/src/wildlife.rs
pub const FIRST_ANIMAL_ID: u64 // Animal ids start here so they never meet zombie ids (zombies count up from 100).
pub struct Wildlife { sim: Animals, fights: AnimalFights, looks: Vec<Look>, look_index: HashMap<String, usize>, butchering: Option<u64> }
Wildlife::new(device: &wgpu::Device, pack: &pack::ModelPack, seed: i32) -> Result<Self, String>
Wildlife::update(&mut self, dt: f32, ctx: &AnimalUpdateContext, physics: &PhysicsWorld) -> AnimalFrame
Wildlife::pose(&self, bones: &mut Vec<Mat4>) -> Vec<SkinnedBatch<'_>> // Adds every animal's skin matrices to `bones` and returns one batch per model.
Wildlife::corpse_in_front(&self, player: Vec3, facing: Vec3) -> Option<(u64, String)> // The corpse in front of the player that can still be butchered: (id, species name).
Wildlife::butcher_tick(&mut self, dt: f32, pressed: bool, player: Vec3, facing: Vec3, bag: &mut Inventory, skills: &mut SkillSystem,) -> (Option<String>, Option<String>) // E on a corpse and the timer that follows. Returns the prompt to show and a toast when done.
pub struct Prey<'a> { zombies: &'a mut Zombies, animals: Option<&'a mut Animals>, animal_bonus: f32, horses: Option<&'a mut HorseView>, raiders: Option<&'a mut Raiders>, nests: Option<&'a mut crate::nests::NestPlay> } // Everything a swing or a bullet can hit this frame: the zombies, and the animals when there are any.

rotland/src/world_aging_view.rs
pub struct WorldAgingState { cfg: Option<WorldAgingConfig>, save: WorldAgingSave, last_day: i32, wall_cache: Vec<WallSpot>, wall_centre: Vec2, wall_day: i32 } // Runtime state kept on `PlaySide` (`world_aging`).
WorldAgingState::new() -> Self // Loads `data/world_aging.json`; a broken file turns the aging off (no crash).
WorldAgingState::load_from_save(&mut self, value: &serde_json::Value) // Restores the highest day seen (old saves have no key: day 0).
WorldAgingState::to_save(&self) -> serde_json::Value // The save block stored under `world_aging`.
WorldAgingState::tick(&mut self, day: i32) -> Option<String> // Once per frame with the game day. Returns the "World age" line on the first frame of a new day.
WorldAgingState::day(&self) -> i32 // The day the world is at (never lower than the last day seen).
WorldAgingState::lamp_dead(&self, pos: [f32 // True when the street or house lamp at `pos` is dead for good on the current day.
WorldAgingState::vines(&self, walls: &[WallSpot]) -> Vec<VineStrip> // Vine strips to draw on the current day for the given wall spots.
WorldAgingState::vine_props(&mut self, device: &wgpu::Device, pack: &pack::ModelPack, library: &mut PropLibrary, world_gen: &WorldGenerator, near: Vec3,) -> Vec<Placed> // The vine props to draw near `near` on the current day. The wall list is cached, so most
WorldAgingState::fresh_food(&self, base: f32) -> f32 // Chance that loot keeps fresh food, given its base chance.
pub fn wall_spots(world_gen: &WorldGenerator, near: Vec2, radius: f32) -> Vec<WallSpot> // Wall spots of the houses and ruins near `near`: town building lots and POI buildings within

rotland/src/world_events/mod.rs

rotland/src/world_events/play.rs
pub struct WorldEventsPlay { state: WorldEventsState, banner: Option<Banner>, banner_seconds: f32 } // Runtime of the curveball events: the calendar, the banner timer and the data-loaded config.
WorldEventsPlay::new(seed: i32) -> Self // Loads data/world_events.json and starts a fresh calendar for `seed`.
WorldEventsPlay::effects(&self) -> EventEffects // What the running event changes (neutral when none runs).
WorldEventsPlay::banner(&self) -> Option<WorldEventBannerInfo> // The short banner shown when an event starts (with its fade), if it is still up.
WorldEventsPlay::step(&mut self, dt: f32, day: i32) -> Vec<EventChange> // Once a frame: ticks the banner down and checks the day for a start or an end.
WorldEventsPlay::to_save(&self) -> serde_json::Value // The save value for `systems.extra["world_events"]`.
WorldEventsPlay::restore_save(&mut self, value: &serde_json::Value) // Reads a saved value back (old saves have no key and keep the fresh calendar).
pub fn lure_mega_herd(runtime: &mut MegaHerdRuntime, player: Vec2, extra: u32) // Sends the nearest mega herd toward the player and adds `extra` members to it.

rotland/src/zombies/combat_glue.rs
Zombies::hit(&mut self, id: u64, mut damage: DamageInfo, knockback: Vec3) -> bool // Applies a hit from the player. Returns true if it killed the zombie.
Zombies::shove(&mut self, id: u64, push: Vec3, stagger_seconds: f32, immune_kinds: &[String]) -> bool // A shove from the player: flat push and stagger, no damage. Returns false for dead or immune zombies.
Zombies::hit_unclaimed(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool // A hit that is not the player's (camp guards): a kill does not count for the player.
Zombies::take_kills(&mut self) -> Vec<(String, bool)> // (type, was a headshot) of each zombie the player killed since the last call.
Zombies::take_adapt_kills(&mut self) -> Vec<(u64, Vec3, game::adapt::KillMethod)> // (id, where it died, how it was killed) of each player kill since the last call,
Zombies::take_stealth_kills(&mut self) -> u32 // Number of stealth kills (unaware zombies killed by the player) since the last call.
Zombies::xp_for_kind(&self, kind: &str) -> f32 // Base Combat XP for killing a zombie of `kind` (`data/zombies.json` `xp`).
Zombies::targets(&self) -> Vec<game::melee::MeleeTarget> // Living zombies as melee targets.
Zombies::alive(&self) -> usize

rotland/src/zombies/debug_views.rs
pub const INFLUENCE_SHOW: f32 // Cells weaker than this are not drawn (the maps are faint far from their source).
pub const VIEW_RANGE: f32 // Zombies and arrows are drawn only this close to the player (metres).
pub const ARROW_STEP: f32 // Arrow grid: spacing in metres and how many cells each way from the player.
pub const ARROW_CELLS: i32
pub struct ViewFlags { colliders: bool, flow: bool, lod: bool, influence: bool, herd_routes: bool, tactics: bool } // Which views are on (from the F1 panel).
ViewFlags::any(&self) -> bool
pub struct InfluenceDot { pos: Vec3, kind: InfluenceKind, value: f32 } // One drawn cell of an influence map: where (ground, metres), which map and how strong (0..).
pub struct ZombieDot { pos: Vec3, far: bool, radius: f32 } // One zombie to draw: where, whether it is in the far (throttled) band, and its body radius.
pub enum TacticRouteKind { Main, Flank, WeakWall, Climb } // Route role colour selector for the R83 F1 tactics debug view.
pub struct TacticRouteLine { from: Vec3, waypoint: Option<Vec3>, to: Vec3, kind: TacticRouteKind } // One attacker route polyline (`from -> waypoint? -> to`) for the R83 F1 tactics debug view.
pub struct ZombieViews { dots: Vec<ZombieDot>, arrows: Vec<(Vec3, Vec3)>, influence: Vec<InfluenceDot>, herd_routes: Vec<(Vec3, Vec3)>, herd_markers: Vec<(Vec3, u32, bool)>, tactic_routes: Vec<TacticRouteLine>, weakest_wall: Option<Vec3>, pile_spots: Vec<(Vec3, usize, usize)> } // The filled view data for one frame.
ZombieViews::clear(&mut self)
Zombies::fill_debug_views(&self, player: Vec3, flags: ViewFlags, body_radius: f32, out: &mut ZombieViews) // Fills `out` for this frame. Clears it first; nothing is computed when every view is off.

rotland/src/zombies/gore_frame.rs
Zombies::take_gore_events(&mut self) -> Vec<GoreEvent> // Drains the blood-puff events of limbs that came off since the last call.

rotland/src/zombies/gore_hit.rs

rotland/src/zombies/gore_pose.rs

rotland/src/zombies/gore_state.rs
pub struct ZombieGore { wounds: WoundList, limbs: LimbState } // The wound marks and lost limbs of one zombie.
pub struct GoreEvent { pos: Vec3, dir: Vec3 } // A limb came off at `pos` (a blood puff). `dir` is the way the hit came from.
pub struct GoreDraws { fresh: Vec<Mat4>, dried: Vec<Mat4>, stumps: Vec<Mat4>, loose: Vec<Mat4>, acid: Vec<Mat4> } // World matrices for this frame's gore drawing, filled by the zombie pose.
pub struct GoreState { cfg: Arc<GoreConfig>, limb_loss: bool, per: HashMap<u64, ZombieGore>, loose: LooseLimbs, events: Vec<GoreEvent> }
GoreState::load() -> Self
GoreState::armless(&self, id: u64) -> bool // True when zombie `id` has lost a limb that is not lethal (an arm): it bites weaker.
GoreState::take_events(&mut self) -> Vec<GoreEvent> // The events since the last call (oldest first).

rotland/src/zombies/influence_glue.rs

rotland/src/zombies/mod.rs
pub mod debug_views
pub mod gore_state
pub mod types
pub struct Zombies { looks: Vec<Look>, list: Vec<Zombie>, defs: ZombieDefs, mover: CharacterMover, crawler_mover: CharacterMover, flow: FlowField, flow_timer: f32, next_id: u64, rng: u64, kills: Vec<(String, bool)>, stealth_kills: u32, spatial_grid: SpatialGrid, nearby_buf: Vec<game::zombie::HerdZombie>, corpses: ZombieCorpses, ragdolls: ragdoll_state::RagdollSystem, corpse_buf: Vec<Vec3>, game_time: f64, player_in_safe_zone: bool, player_unreachable: bool, hordes: game::horde::HordeSet, total_kills: u64, tracker: ZombieEventTracker, stalker_cfg: Option<game::zombie::StalkerConfig>, player_facing: glam::Vec3, camp_center: Option<Vec3>, camp_wall_radius: f32, influence: game::influence::InfluenceMaps, wind: glam::Vec2, wind_cfg: game::wind_carry::WindCarryConfig, noise_muffle: f32, player_visibility: f32, night_speed_mult: f32, night_hearing_mult: f32, special_cfg: Option<Arc<SpecialConfig>>, anim_cfg: game::zombie::anim_fade::ZombieAnimConfig, shove_cfg: game::springs::SpringConfig, far_cfg: game::far_lod::FarZombieConfig, frame_index: u64, tactics_cfg: game::horde_tactics::HordeTacticsConfig, siege_routes: std::collections::HashMap<u64, game::horde_tactics::AttackerRoute>, pile_tracker: game::horde_tactics::PileTracker, pile_overrides: std::collections::HashMap<u64, game::horde_tactics::PilePoseOverride>, pile_spots: Vec<game::horde_tactics::PileSpotInfo>, weakest_wall_spot: Option<Vec3>, hit_flash_duration: f32, boss_armor: std::collections::HashMap<u64, game::bosses::BossArmor>, blood_events: Vec<(Vec3, bool)>, gore: gore_state::GoreState, acid: game::zombie::AcidPuddles, acid_blobs: Vec<game::zombie::AcidBlob>, event_speed_mult: f32, adapt: std::collections::HashMap<u64, crate::rot_adapt_play::AdaptTraits>, adapt_kills: Vec<(u64, Vec3, game::adapt::KillMethod)> }
Zombies::new(device: &wgpu::Device, pack: &pack::ModelPack, defs: ZombieDefs) -> Self
Zombies::forget_flow(&mut self) // Invalidates cached flow/obstacle cells (call when doors or walls change).
Zombies::far_count(&self) -> usize // Number of living zombies currently in the far kinematic LOD band.
Zombies::take_blood_events(&mut self) -> Vec<(Vec3, bool)> // Drains queued `(position, died_now)` blood events from hits since the last call.

rotland/src/zombies/ragdoll.rs

rotland/src/zombies/ragdoll_state.rs
pub enum RagdollBody { Active, Frozen } // One zombie's body: live (driven by physics) or frozen (its last pose is kept).
pub struct RagdollSystem { cfg: Option<Arc<RagdollConfig>>, world: RagdollWorld, pool: RagdollPool, bodies: BTreeMap<u64, RagdollBody>, poses: BTreeMap<u64, Vec<Mat4>> } // Every ragdoll and corpse pose in the zombie world. Empty (and free) when `data/ragdoll.json`
RagdollSystem::new() -> Self // Loads `data/ragdoll.json`. A broken file turns ragdolls off (the cheap death stays).
RagdollSystem::live(&self) -> usize // Ragdolls alive now (physics bodies, not frozen corpses).
RagdollSystem::pose(&self, id: u64) -> Option<&Vec<Mat4>> // Joint matrices (world space) of zombie `id`'s body, live or frozen.
RagdollSystem::corpse_seconds(&self) -> f32 // How long a dead body stays in the world (data; 12 s if the file is missing).
RagdollSystem::sink(&self, dead_for: f32) -> f32 // How far a dead body has sunk into the ground (metres) after `dead_for` seconds.
RagdollSystem::set_quality(&mut self, quality: &str) // Sets the active ragdoll cap for a graphics preset (`low`, `medium`, `high`).

rotland/src/zombies/rendering.rs
Zombies::pose(&self, camera: Vec3, bones: &mut Vec<Mat4>, gore: &mut GoreDraws, lod_scale: f32) -> (Vec<SkinnedBatch<'_>>, Vec<SkinnedBatch<'_>>) // Adds every zombie's skin matrices to `bones`. Returns the main-view batches (per look, split
Zombies::pose_far_standins(&self, standins: &[crate::war_hordes::FarStandin], bones: &mut Vec<Mat4>,) -> Option<SkinnedBatch<'_>> // Poses distant marching horde stand-ins (V3 W5) using the walker far-LOD mesh and shared walk phases.

rotland/src/zombies/shove.rs

rotland/src/zombies/spawning.rs
Zombies::spawn_ring(&mut self, kind: &str, center: Vec3, count: usize, min: f32, max: f32, physics: &PhysicsWorld,) -> Vec<u64> // `count` zombies of type `kind` on a ring `min..max` metres around `center` (like BenchmarkZombies).
Zombies::adapt_roll(&mut self) -> f32 // One seeded roll in `0..1` (the spawner's RNG), for the adapted-variant pick.
Zombies::spawn_kind(&mut self, kind: &str, at: Vec3) -> Option<u64> // One zombie of type `kind` (e.g. "walker", "runner") at `at`, for the spawner. Returns its id.
Zombies::set_always_step(&mut self, id: u64) // Keeps `id` out of the far-zombie LOD skip from now on (see `Zombie::always_step`).
Zombies::spawn_kind_look(&mut self, kind: &str, at: Vec3, model: Option<&str>) -> Option<u64> // One zombie of type `kind` at `at` that draws `model` instead of the kind's own looks.
Zombies::spawn_idle_showcase(&mut self, kind: &str, at: Vec3, yaw: f32, idle_seconds: f32,) -> Option<u64> // Spawns one zombie of `kind` at `at`, facing `yaw`, locked idle for `idle_seconds`.
Zombies::spawn_in_front_of_player(&mut self, kind: &str, player_pos: Vec3, player_yaw: f32, physics: &PhysicsWorld,) -> Option<u64> // Spawns one zombie of `kind` 5 m in front of the player, facing them, idle for 3 s (`--spawn-zombie`).
Zombies::despawn(&mut self, ids: &[u64]) // Removes zombies the spawner says are too far away.
Zombies::active(&self) -> Vec<game::spawner_config::ActiveZombie> // Living zombies as the spawner sees them (a chasing zombie is kept farther away).

rotland/src/zombies/specials.rs
pub const SIGHT_EVERY: f32 // Line-of-sight checks for specials run this often (4 times a second). // new: DECISIONS 2026-11-23
pub const WALL_RATIO: f32 // A special that moved less than this share of its wanted distance hit a wall. // new: DECISIONS 2026-11-23
pub const LEGACY_CALL_RADIUS: f32 // Radius of the old, untuned screamer call. Only used when data/special_zombies.json fails to load.
pub const BLOATER_RADIUS: f32 // Default bloater toxic cloud radius in metres. // new: DECISIONS 2026-11-25
pub const BLOATER_DURATION: f32 // Default bloater toxic cloud duration in seconds. // new: DECISIONS 2026-11-25
pub const BLOATER_PLAYER_DPS: f32 // Default bloater toxic cloud damage per second to the player. // new: DECISIONS 2026-11-25
pub const BLOATER_ZOMBIE_DPS: f32 // Default bloater toxic cloud damage per second to other zombies. // new: DECISIONS 2026-11-25
pub struct PendingCall { source: u64, origin: Vec3, target: Vec3, radius: f32, max: usize } // A screamer call waiting for the end of the frame (all zombies have moved by then).
pub fn step(z: &mut Zombie, cfg: &SpecialConfig, physics: &PhysicsWorld, player: Vec3, dt: f32, roll: f32, out: &mut BrainOutput, frame: &mut ZombieFrame, calls: &mut Vec<PendingCall>,) // Runs a special zombie for one frame and applies its directive to `out`, `frame` and `calls`.
pub fn bloater_burst_at(position: Vec3) -> ToxicBurst // Builds a `ToxicBurst` at `position` with the standard bloater tuning values.
pub fn maybe_bloater_burst(z: &mut Zombie, on_fire: bool, frame: &mut ZombieFrame) // Emits a `ToxicBurst` once when a bloater dies or is struck by fire.
pub fn note_wall(z: &mut Zombie, walk: Vec3, new_position: Vec3, dt: f32) // Remembers after the move whether a special with a wish to move got blocked (for the charge rule).
pub fn apply_calls(list: &mut [Zombie], calls: &[PendingCall]) // Alerts the living zombies within each call's radius, closest first, at most `max` of them.
pub fn next_roll(state: &mut u64) -> f32 // Xorshift roll in [0, 1) for the crawler and husk lunge chance. Advances `state`.

rotland/src/zombies/stalker_eyes.rs
pub const EYE_SPOTS: [[f32 // Eye centres in glTF model space (Y up, metres, facing -Z), printed by `stalker_details.py`.
pub const EYE_RADIUS: f32
pub const GLOW_COLOR: [u8
pub fn eye_glow_vertices(head_bone: u8) -> Vec<PackVertex> // The two eye fans as vertices on `head_bone` (rest pose, model space).

rotland/src/zombies/stalker_spawn.rs
Zombies::count_kind(&self, kind: &str) -> usize // How many live stalkers there are now (dead ones on their corpse timer do not count).
Zombies::kind_allowed(&self, kind: &str, is_night: bool) -> bool // True when a zombie of `kind` may appear now. A stalker needs night and room under its cap;

rotland/src/zombies/step.rs
Zombies::update(&mut self, dt: f32, player: Option<Vec3>, noises: &[Noise], physics: &PhysicsWorld,) -> ZombieFrame // Runs every brain and body for one frame using stored safe zone / unreachable settings.
Zombies::update_world(&mut self, dt: f32, player: Option<Vec3>, noises: &[Noise], physics: &PhysicsWorld, player_unreachable: bool, player_in_safe_zone: bool, water_depth: Option<&dyn Fn(Vec3) -> f32>, terrain_height: Option<&dyn Fn(f32, f32) -> Option<f32>>,) -> ZombieFrame // Full update taking explicit unreachable/safe-zone flags, lake water depth, and fast terrain sampler.

rotland/src/zombies/step/body.rs

rotland/src/zombies/step/frame.rs

rotland/src/zombies/step/ground_lift.rs
pub fn lift_target(y: f32, terrain: Option<f32>, physics: impl FnOnce() -> Option<f32>) -> Option<f32> // The feet height to lift a sunk zombie to, or None when it is not sunk.

rotland/src/zombies/step/night_chase_glue.rs

rotland/src/zombies/types.rs
pub const GRAVITY: f32
pub const FLOW_EVERY: f32 // The flow field is rebuilt this often (it costs ~10 ms; zombies walk ~2.6 m/s, so 0.5 s is plenty).
pub const CORPSE_SECONDS: f32 // Dead bodies stay this long, then the slot is freed.
pub const BODY_RADIUS: f32 // Body half-width for melee and gun hits.
pub const FIRST_ID: u64 // Zombie ids start here (the player is 1).
pub struct Look { name: String, mesh: GpuMesh, rig: Rig, clips: Vec<pack::Clip>, eyes: Option<GpuMesh>, scale: f32 } // One zombie look: mesh, skeleton and clips.
Look::clip(&self, name: &str) -> Option<&pack::Clip>
Look::clip_by_key(&self, key: u64) -> Option<&pack::Clip>
pub struct Zombie { id: u64, kind: String, look: usize, def: ZombieDef, brain: ZombieBrain, health: Health, position: Vec3, velocity: Vec3, knock: Vec3, yaw: f32, on_floor: bool, gait: String, anim: AnimClip, anim_time: f32, anim_phase: f32, fade: AnimFade, last_knock: Vec3, dead_for: f32, death_impulse: Option<Vec3>, pending_hit: Option<DamageInfo>, is_far: bool, far_dt_acc: f32, always_step: bool, last_out: Option<BrainOutput>, special: Option<SpecialState>, special_vulnerable: bool, special_hit_wall: bool, special_los: bool, special_sight_timer: f32, bloater_burst_done: bool, idle_lock_timer: f32, herd_route: Option<u32>, hit_flash_timer: f32, shove: game::springs::Spring3 }
pub struct ToxicBurst { position: Vec3, radius: f32, duration: f32, player_dps: f32, zombie_dps: f32 } // A toxic cloud burst emitted when a bloater dies or is hit by fire.
pub struct ZombieFrame { bites: Vec<AttackHit>, special_hits: Vec<SpecialHit>, noises: Vec<Noise>, screams: Vec<Vec3>, toxic_bursts: Vec<ToxicBurst>, acid_blobs: Vec<game::zombie::AcidBlob>, acid_splashes: Vec<game::zombie::AcidSplash>, acid_player_dps: f32, acid_player_hit: f32, chill: f32, events: Vec<ZombieEvent> } // What happened to the world / player this frame.
pub enum ZombieEvent { HordeFormed, HordeNear, SpecialSeen, CampAttacked } // Events emitted by the zombie simulation during a frame.
pub fn is_notable_special_kind(kind: &str) -> bool // Returns true if `kind` triggers a "nearby!" special-zombie HUD alert.
pub struct ZombieEventTracker { known_hordes: std::collections::HashSet<u64>, warned_near_hordes: std::collections::HashSet<u64>, seen_specials: std::collections::HashSet<u64>, last_near_horde_pos: Option<Vec3> } // Tracks alerts for hordes, specials, and camp attacks to prevent spam.
ZombieEventTracker::new() -> Self
ZombieEventTracker::evaluate(&mut self, hordes: &[game::horde::Horde], zombies: &[Zombie], player: Option<Vec3>, player_in_safe_zone: bool, camp_center: Option<Vec3>, camp_wall_radius: f32, near_distance: f32, special_distance: f32, horde_min_size: usize, events: &mut Vec<ZombieEvent>,) // Evaluates horde formations, hordes near player, special sightings, and camp attacks.
pub fn clip_name(z: &Zombie) -> &str // The clip name for a zombie's current animation (ZombieVisual: gait for walking, the type's run clip).
