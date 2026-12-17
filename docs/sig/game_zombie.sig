game_zombie/src/adapt/mod.rs
pub const ADAPT_SAVE_ID: &str // Save key under systems.extra.
pub enum KillMethod { Fire, Gun, Melee, Stealth, Explosive } // How the player killed a zombie.
pub enum Variant { Normal, Charred, Armoured, Keen } // An adapted zombie kind layered on top of the base zombie.
pub struct AdaptConfig { fade_per_day: f32, min_total_pressure: f32, normal_floor: f32, charred_fire_mult: f32, charred_explosive_mult: f32, armoured_gun_mult: f32, keen_notice_mult: f32 } // Numbers for the adaptation rules (`data/rot_adapt.json`).
AdaptConfig::from_json(text: &str) -> Result<Self, String> // Parses the config text. Missing fields fall back to defaults.
AdaptConfig::from_repo() -> Result<Self, String> // Loads `data/rot_adapt.json` through the repo path helper.
pub struct AdaptState { pressure: BTreeMap<String, [f32; 5]> } // Per-territory kill pressure (index = KillMethod as usize), slowly fading each day.
AdaptState::record_kill(&mut self, territory: &str, method: KillMethod) // Counts one kill in `territory` ("" = wild / unknown).
AdaptState::day_passed(&mut self, cfg: &AdaptConfig) // Once per game day: every territory's pressure fades by `fade_per_day`.
AdaptState::variant_weights(&self, territory: &str, cfg: &AdaptConfig) -> Vec<(Variant, f32)> // Spawn weights for the variants in `territory` (always four entries, sums to 1).
AdaptState::damage_mult(variant: Variant, method: KillMethod, cfg: &AdaptConfig) -> f32 // Damage multiplier a variant takes from a kill method (1.0 = normal).
AdaptState::notice_mult(variant: Variant, cfg: &AdaptConfig) -> f32 // Multiplier on how far a variant notices the player (1.0 = normal).
AdaptState::to_save(&self) -> Value
AdaptState::from_save(v: &Value) -> Self // Old saves (no value) start empty.

game_zombie/src/bosses/config.rs
pub struct BossArmor { plain_front_mult: f32, back_mult: f32, ap_mult: f32 } // How a boss takes hits. Multipliers apply to the damage of one hit.
pub struct BossPhase { below_frac: f32, speed_mult: f32, damage_mult: f32, abilities: Vec<String> } // One health phase. The phase is the last one whose `below_frac` is at least the health fraction.
pub struct BossAbilities { charge_min_m: f32, charge_max_m: f32, charge_speed: f32, charge_damage: f32, charge_cooldown_s: f32, stomp_radius_m: f32, stomp_damage: f32, burrow_seconds: f32, scream_cooldown_s: f32, scream_call_count: u32, scream_radius_m: f32, heal_radius_m: f32, heal_per_s: f32 } // Ability tuning numbers. Every field has a default so each boss only sets what it uses.
pub struct BossDef { id: String, place: String, name: String, base_kind: String, scale: f32, tint: [f32; 3], max_health: f32, armor: BossArmor, phases: Vec<BossPhase>, ability: BossAbilities, unique_item: String, journal_id: String } // One boss: where it lives, what it looks like, and its phases.
pub struct BossConfig { bosses: Vec<BossDef> } // The whole of `data/bosses.json`.
BossConfig::from_json(text: &str) -> Result<Self, Box<dyn Error>> // Parses and validates the JSON text.
BossConfig::load(path: &Path) -> Result<Self, Box<dyn Error>> // Loads `data/bosses.json` from a file path.
BossConfig::load_default() -> Result<Self, Box<dyn Error>> // Loads `data/bosses.json` from the repo.
BossConfig::for_place(&self, place: &str) -> Option<&BossDef> // The boss guarding `place`, if any.
BossConfig::by_id(&self, id: &str) -> Option<&BossDef> // The boss with this id, if any.
BossConfig::validate(&self) -> Result<(), String> // Checks ids are unique, health is positive, and phases start at 1.0 and fall in order.

game_zombie/src/bosses/mod.rs
pub mod config
pub mod state

game_zombie/src/bosses/state.rs
pub fn hit_multiplier(armor: &BossArmor, from_back: bool, ap: bool) -> f32 // Hit multiplier for one hit. Armor-piercing rounds use `ap_mult` from any side; otherwise a hit
pub fn phase_index_for(def: &BossDef, frac: f32) -> usize // The phase index for a health fraction: the last phase whose `below_frac` is at least `frac`.
pub struct HitOutcome { dealt: f32, killed: bool } // What one hit did to the boss.
pub enum BossAction { Charge, Stomp, CallZombies, Heal, Burrow } // One thing a boss wants done this tick. The caller applies it to the world.
pub struct BossState { id: String, health: f32, max: f32, phase: usize, charge_cd: f32, scream_cd: f32, dead: bool } // Live state of one boss.
BossState::new(def: &BossDef) -> Self // A fresh boss at full health, phase 0, no cooldowns.
BossState::health(&self) -> f32
BossState::health_frac(&self) -> f32 // Health as `0..=1`.
BossState::is_dead(&self) -> bool
BossState::phase_index(&self) -> usize
BossState::phase<'a>(&self, def: &'a BossDef) -> &'a BossPhase // The active phase (index is kept inside the list by `apply_hit`).
BossState::apply_hit(&mut self, def: &BossDef, amount: f32, from_back: bool, ap: bool) -> HitOutcome // Takes one hit. Phases only move forward. A dead boss takes nothing.
BossState::sync_health(&mut self, def: &BossDef, health: f32) // Mirrors the boss zombie's health (armor is already applied to it by the zombie hit). Moves
BossState::restore_health(&mut self, def: &BossDef, health: f32) // Restores a saved health value (clamped to `0..=max`) and the phase that fits it. A boss saved
BossState::tick(&mut self, def: &BossDef, dt: f32, target_dist_m: f32) -> Vec<BossAction> // Advances cooldowns and returns the actions this phase allows. `target_dist_m` is the

game_zombie/src/chasing.rs
pub fn count_chasing_near(zombies: impl IntoIterator<Item = (Vec3, bool)>, pos: Vec3, radius: f32,) -> usize // Counts entries whose flag is true (chasing or attacking) and whose flat (XZ) distance to

game_zombie/src/crowd.rs
pub struct CrowdConfig { radius: f32, time_horizon: f32, neighbour_range: f32, max_neighbours: usize, max_push: f32, min_spacing: f32 } // Tuning for the crowd push (from data).
pub struct Neighbour { pos: Vec2, vel: Vec2 } // One other zombie as the crowd sees it: where it is and how fast it moves (m, m/s).
pub fn spread_velocity(me: Vec2, preferred: Vec2, others: &[Neighbour], cfg: &CrowdConfig, dt: f32) -> Vec2 // Sideways-corrected velocity for one zombie. Each neighbour counts with its own velocity. A push away
pub fn hold_pull(dist: f32, attack_range: f32, hold_fraction: f32, pull_per_metre: f32, speed: f32) -> f32 // The pull an attacker feels toward its target. Zero inside `attack_range * hold_fraction`, then it grows

game_zombie/src/director/config.rs
pub struct DirectorStateConfig { duration_day: f32, duration_night: f32, duration_city: f32, spawn_rate_multiplier: f32, max_active_multiplier: f32, special_chance: f32 } // State-specific pacing settings.
pub struct DirectorRulesConfig { low_health_threshold: f32, night_horde_delay: f32, night_horde_size: usize, night_horde_enabled: bool, wave_size_day: usize, wave_size_night: usize, wave_size_city: usize, wave_size_noise: usize } // Global rules for waves and night hordes.
pub struct SpecialZombieConfig { structure_damage: Option<f32>, call_radius: Option<f32>, hitbox_scale: Option<f32> } // Extra parameters for special zombie behaviors.
pub struct HordeConfigData { speed: f32, spacing: f32, max_distance: f32, merge_distance: f32, cohesion_weight: f32, separation_weight: f32, alignment_weight: f32 } // Formation and movement parameters for hordes.
pub struct DirectorConfig { states: HashMap<String, DirectorStateConfig>, rules: DirectorRulesConfig, special_zombies: HashMap<String, SpecialZombieConfig>, horde: HordeConfigData, pressure: super::pressure::PressureConfig } // Full schema of `data/director.json`.
DirectorConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parse JSON string.
DirectorConfig::load(path: &Path) -> Result<Self, Box<dyn Error>> // Load director configuration from given path.
DirectorConfig::load_default() -> Result<Self, Box<dyn Error>> // Load default director configuration from `data/director.json`.

game_zombie/src/director/mod.rs
pub mod pressure

game_zombie/src/director/pressure.rs
pub struct PressureConfig { memory_seconds: f32, kills_full: f32, noise_full: f32, near_full: f32, kills_weight: f32, noise_weight: f32, near_weight: f32, night_weight: f32, spawn_min: f32, spawn_max: f32, calm_longest: f32, calm_shortest: f32 }
pub struct PressureMemory { kills: f32, noise: f32 } // Recent kills and noise, faded each tick.
PressureMemory::tick(&mut self, dt: f32, cfg: &PressureConfig, new_kills: u32, new_noise: f32) // Fades the memory by `dt` and adds this tick's new kills and noise.
PressureMemory::level(&self, cfg: &PressureConfig, zombies_near: usize, is_night: bool) -> f32 // The 0..1 pressure level now.
pub fn blend(level: f32, low: f32, high: f32) -> f32 // Linear blend from `low` (level 0) to `high` (level 1).

game_zombie/src/director/state.rs
pub enum DirectorState { Calm, Building, Wave, Relax } // State of the AI director pacing cycle.
pub enum WaveKind { Night, City, Noise } // Category of wave triggered by the director.
pub enum DirectorEvent { WaveStart, CampAttack } // Events emitted by the director to coordinate game pressure and horde spawns.
pub enum HordeEvent { HordeIncoming, CampAttack, PhaseChange } // Events exposed to the HUD and camp systems.
pub struct DirectorSaveState { state: DirectorState, timer: f32, night_timer: f32, night_horde_triggered: bool, was_night: bool } // Save state struct that preserves director pacing across game saves.

game_zombie/src/director/system.rs
pub struct DirectorInput { dt: f32, is_night: bool, player_health: f32, recent_kills: u32, zombies_near: usize, in_city: bool, player_in_camp: bool, noise_events: usize } // Input per frame/tick to drive the director state machine.
DirectorInput::new(dt: f32) -> Self
pub struct DirectorOutput { spawn_rate_multiplier: f32, max_active_multiplier: f32, special_chance: f32, events: Vec<DirectorEvent>, horde_events: Vec<HordeEvent> } // Output computed by the director each tick.
pub struct Director { config: DirectorConfig, state: DirectorState, timer: f32, night_timer: f32, night_horde_triggered: bool, was_night: bool, pressure: PressureMemory } // Paces zombie pressure across Calm, Building, Wave, and Relax states.
Director::new(config: DirectorConfig) -> Self
Director::state(&self) -> DirectorState // Current pacing state.
Director::config(&self) -> &DirectorConfig // Access configuration.
Director::spawn_rate_multiplier(&self) -> f32 // Spawn rate multiplier for the current state.
Director::max_active_multiplier(&self) -> f32 // Maximum active zombies multiplier for the current state.
Director::special_chance(&self) -> f32 // Probability that a spawned zombie is a special variant.
Director::to_save_state(&self) -> DirectorSaveState // Export current progress for save games.
Director::from_save_state(&mut self, save: &DirectorSaveState) // Restore state from saved data.
Director::update(&mut self, input: &DirectorInput) -> DirectorOutput // Advance the director simulation by dt and evaluate events.

game_zombie/src/far_lod/config.rs
pub struct FarZombieConfig { why: String, enter_distance_m: f32, exit_distance_m: f32, tier2_distance_m: f32, tier3_distance_m: f32, tier1_stride: u32, tier2_stride: u32, tier3_stride: u32, body_radius_m: f32, max_terrain_snap_delta_m: f32 } // Distance thresholds, tick strides, and terrain-snap limits for cheap far zombies.
FarZombieConfig::from_json(text: &str) -> Result<Self, Box<dyn Error>> // Parses `data/far_zombies.json` and validates hysteresis and stride monotonicity.
FarZombieConfig::load(path: &Path) -> Result<Self, Box<dyn Error>> // Loads `FarZombieConfig` from a file path.
FarZombieConfig::load_default() -> Result<Self, Box<dyn Error>> // Loads `data/far_zombies.json` via `paths::repo_path`.
FarZombieConfig::validate(&self) -> Result<(), String> // Ensures hysteresis (`exit < enter`), ordered tiers, positive radii, and strides >= 1.

game_zombie/src/far_lod/lod.rs
pub enum FarStepDecision { Skip, Step } // Result of advancing a zombie's LOD schedule for the current frame.
pub struct FarMoveOutput { position: Vec3, velocity: Vec3, on_floor: bool } // Result of one kinematic far-zombie movement step.
pub fn update_far_flag(currently_far: bool, distance_m: Option<f32>, cfg: &FarZombieConfig) -> bool // Updates the `far` flag with hysteresis (`None` distance keeps near mode).
pub fn throttle_stride(distance_m: f32, is_far: bool, cfg: &FarZombieConfig) -> u32 // Returns the tick stride (`1` when near; `2..=4` by distance when far).
pub fn should_step_tick(frame_index: u64, zombie_id: u64, stride: u32) -> bool // Deterministic staggered tick selector: spreads far zombies evenly across frames by `zombie_id`.
pub fn advance_schedule(is_far: &mut bool, far_dt_acc: &mut f32, distance_m: Option<f32>, dt: f32, frame_index: u64, zombie_id: u64, force_step: bool, cfg: &FarZombieConfig,) -> FarStepDecision // Advances hysteresis and accumulated `dt`, returning whether to step this frame and with what `dt`.
pub fn walk_direction_kinematic(from: Vec3, goal: Vec3, speed: f32, water: Option<&dyn Fn(Vec3) -> f32>,) -> (Vec3, bool) // Straight-line walk velocity for far brains (avoids Rapier feeler raycasts).
pub fn kinematic_step(pos: Vec3, velocity_xz: Vec3, dt: f32, cfg: &FarZombieConfig, is_blocked: &mut dyn FnMut(Vec3) -> bool, terrain_height: &dyn Fn(f32, f32) -> Option<f32>,) -> FarMoveOutput // Moves a far zombie kinematically along `velocity_xz * dt`, checking blocked cells and snapping Y

game_zombie/src/far_lod/mod.rs
pub mod config
pub mod lod

game_zombie/src/flowfield.rs
pub struct FlowField { cell: f32, half_size: usize, side: usize, min: (i32, i32), scan: ScanGrid, prev_scan: ScanGrid, dist: Vec<u32>, searched: bool, buckets: Vec<Vec<u32>>, target: Vec3, target_idx: usize, cache: std::collections::HashMap<(i32, i32), bool> } // A square grid of cells centred on the target, with each cell's walking distance to the target.
FlowField::new(cell_size: f32, half_size: usize) -> Self
FlowField::rebuild(&mut self, physics: &PhysicsWorld, target: Vec3) // Centres the grid on `target`, marks the blocked cells from the physics world and searches
FlowField::scan_only(&mut self, physics: &PhysicsWorld, target: Vec3) // Updates only the blocked-cell scan grid around `target` without running Dijkstra.
FlowField::is_cell_blocked(&mut self, physics: &PhysicsWorld, pos: Vec3) -> bool // Cheap cell-level obstacle check for far kinematic zombies.
FlowField::forget(&mut self) // Forgets the remembered obstacle answers. Call when something solid appears or disappears in a
FlowField::direction(&self, from: Vec3) -> Option<Vec3> // Walking direction (flat, unit length) for a walker at `from`. None outside the grid, on a cell

game_zombie/src/flowfield_scan.rs
pub const MAX_FLOOR_ANGLE_DEG: f32 // Steepest floor a walker climbs. Steeper cells count as walls for the flow field.
pub fn cell_centre(min: (i32, i32), i: usize, j: usize, cell: f32) -> (f32, f32) // World (x, z) of the centre of cell (i, j) of a grid whose lowest cell is `min` (in cell units).
pub struct ScanGrid { min: Option<(i32, i32)>, blocked: Vec<bool>, known: Vec<bool> } // The grid of the previous scan: its lowest cell plus its answers, so cells still inside the new
ScanGrid::new(count: usize) -> Self
pub fn scan_blocked(physics: &PhysicsWorld, min: (i32, i32), cell: f32, side: usize, prev: &ScanGrid, out: &mut ScanGrid, cache: &mut HashMap<(i32, i32), bool>,) -> bool // Fills `out` (row-major, `side * side` cells, index = j * side + i) for the grid at `min`.

game_zombie/src/horde/boids.rs
pub fn flat_unit(v: Vec3) -> Vec3 // Flat (XZ) unit vector of `v`, or `Vec3::ZERO` if too short.
pub fn steer_leader(leader_pos: Vec3, target_pos: Option<Vec3>, speed: f32, flow_dir_at: impl Fn(Vec3) -> Option<Vec3>,) -> Vec3 // Computes desired velocity for a horde leader.
pub fn steer_follower(member_pos: Vec3, leader_pos: Vec3, leader_dir: Vec3, spacing: f32, max_distance: f32, speed: f32, cohesion_weight: f32, separation_weight: f32, alignment_weight: f32,) -> Vec3 // Computes desired velocity for a follower relative to the leader.

game_zombie/src/horde/formation.rs
pub struct Horde { leader: u64, members: Vec<u64>, leader_pos: Vec3, target_pos: Option<Vec3>, speed: f32, spacing: f32, max_distance: f32, cohesion_weight: f32, separation_weight: f32, alignment_weight: f32 } // State of a single zombie horde with a designated leader and followers.
Horde::new(leader: u64, members: Vec<u64>) -> Self // Create a new horde with a leader and follower members.
Horde::set_leader_pos(&mut self, pos: Vec3) // Set leader's current position.
Horde::set_target_pos(&mut self, target: Option<Vec3>) // Set navigation fallback target when flow field cell is unavailable.
Horde::member_count(&self) -> usize // Total count including leader and members.
Horde::contains(&self, id: u64) -> bool // Checks if a zombie id belongs to this horde.
Horde::steer(&self, member_pos: Vec3, flow_dir_at: impl Fn(Vec3) -> Option<Vec3>) -> Vec3 // Steers a member based on position and flow field query.
Horde::steer_member(&self, member_id: u64, member_pos: Vec3, flow_dir_at: impl Fn(Vec3) -> Option<Vec3>,) -> Vec3 // Steers a specific member by ID.

game_zombie/src/horde/mod.rs

game_zombie/src/horde/set.rs
pub struct HordeSaveState { hordes: Vec<Horde> } // Save state representation for active hordes.
pub struct HordeSet { hordes: Vec<Horde> } // Manages multiple zombie hordes, creating them from wave events,
HordeSet::new() -> Self
HordeSet::create_horde(&mut self, leader: u64, members: Vec<u64>, leader_pos: Vec3) -> usize // Creates and registers a new horde with specified leader and members.
HordeSet::create_from_wave(&mut self, event: &DirectorEvent, ids: &[u64], leader_pos: Vec3,) -> Option<usize> // Creates a horde from a director wave or camp attack event and assigned zombie IDs.
HordeSet::remove_dead(&mut self, dead_id: u64) // Removes a dead zombie from all hordes. Promotes a new leader if the leader died,
HordeSet::remove_dead_with(&mut self, is_alive: impl Fn(u64) -> bool) // Removes dead zombies using a liveness predicate.
HordeSet::merge_meeting(&mut self, merge_distance: f32) // Merges two hordes if their leaders come within `merge_distance`.
HordeSet::count(&self) -> usize // Number of active hordes.
HordeSet::total_zombies(&self) -> usize // Total count of zombies across all hordes.
HordeSet::hordes(&self) -> &[Horde] // Access active hordes.
HordeSet::hordes_mut(&mut self) -> &mut [Horde] // Mutable access to active hordes.
HordeSet::to_save_state(&self) -> HordeSaveState // Export active hordes into save state.
HordeSet::from_save_state(&mut self, save: &HordeSaveState) // Restore hordes from save state.

game_zombie/src/horde_tactics/config.rs
pub struct RunnerTacticsConfig { flank_share: f32, flank_waypoint_out_m: f32, waypoint_reach_m: f32, flank_spread_m: f32 } // Runner flanking configuration.
pub struct BruteTacticsConfig { target_weakest: bool, route_margin_m: f32 } // Brute weak-wall targeting configuration.
pub struct CrawlerTacticsConfig { hitbox_height_m: f32, hitbox_radius_m: f32, head_radius_m: f32, guard_miss_bonus: f32 } // Crawler low-profile hitbox and guard evasion configuration.
pub struct DefenceWeightsConfig { wall_health_weight: f32, guard_weight: f32, tower_guard_weight: f32, guard_cover_range_m: f32, base_part_weight: f32, base_part_range_m: f32 } // Sector defence weighting for walls, guards, and player base parts.
pub struct PileTacticsConfig { cluster_radius_m: f32, wall_band_m: f32, min_count_to_stack: usize, max_stack_height_m: f32, wood_wall_height_m: f32, metal_wall_height_m: f32, concrete_wall_height_m: f32, climb_rate_mps: f32, fall_rate_mps: f32, cross_speed_mps: f32, inside_inset_m: f32, max_active_climbers: usize, max_climbers_per_spot: usize, max_climb_overs_per_siege: usize, spot_cooldown_sec: f32, layer_step_m: f32 } // Wall pile-up and climbing limits and speeds.
PileTacticsConfig::wall_height_for_level(&self, walls_level: u8) -> f32 // Returns the wall climb height (metres) for camp `walls_level` (capped at `max_stack_height_m`).
pub struct LearningTacticsConfig { focus_share: f32, max_focus_share: f32, min_focus_share: f32, hit_weight: f32, weakness_weight: f32, side_decay: f32, hint_template: String, side_labels: HashMap<String, String> } // Siege learning weights and pre-siege hint strings.
LearningTacticsConfig::clamped_focus_share(&self) -> f32 // Clamped share of siege attackers sent from the learned focus side (never 100%).
pub struct HordeTacticsConfig { runner: RunnerTacticsConfig, brute: BruteTacticsConfig, crawler: CrawlerTacticsConfig, defence: DefenceWeightsConfig, pile: PileTacticsConfig, learning: LearningTacticsConfig } // Top-level horde tactics config loaded from `data/horde_tactics.json`.
HordeTacticsConfig::from_json(json: &str) -> Result<Self, serde_json::Error> // Parses configuration from JSON text.
HordeTacticsConfig::load_default() -> Result<Self, String> // Loads `data/horde_tactics.json` from the repository root.

game_zombie/src/horde_tactics/mod.rs
pub mod config
pub mod pile
pub mod tactics

game_zombie/src/horde_tactics/pile.rs

game_zombie/src/horde_tactics/pile/helpers.rs

game_zombie/src/horde_tactics/pile/tracker.rs
pub struct PileTracker { roles: HashMap<u64, PileRole>, climbed_over_count: usize, spot_cooldowns: Vec<(Vec3, f32)> } // Tracks active wall pile-ups and enforces climb-over caps across a siege.
PileTracker::new() -> Self
PileTracker::reset(&mut self)
PileTracker::climbed_over_count(&self) -> usize // Total zombies that have climbed over a camp wall in the current siege.
PileTracker::active_climber_count(&self) -> usize // Number of zombies currently mid-climb or crossing a wall.
PileTracker::role_of(&self, id: u64) -> Option<PileRole> // Role of a specific zombie, if any.
PileTracker::is_climbed_over(&self, id: u64) -> bool // Set of zombie IDs that have climbed over a wall this siege.
PileTracker::step(&mut self, dt: f32, members: &[PileMember], walls_up: bool, wall_height: f32, camp_center: Vec3, camp_yaw: f32, wall_radius: f32, cfg: &PileTacticsConfig,) -> PileStepOut // Steps pile-up formation, climbing, support-loss collapse, and wall crossing.

game_zombie/src/horde_tactics/pile/types.rs
pub struct PileMember { id: u64, kind: String, position: Vec3, ground_y: f32, banging: bool, staggered: bool, dead: bool } // Snapshot of one zombie passed into [`PileTracker::step`](super::PileTracker::step).
pub enum PileRole { Rising, Crossing, Descending, ClimbedOver } // Active climbing role for one zombie.
pub struct PilePoseOverride { position: Vec3, yaw: f32, crossing: bool } // Per-frame position and animation override for a zombie actively climbing or descending.
pub struct PileSpotInfo { pos: Vec3, base_count: usize, climber_count: usize } // Visual pile cluster marker for the F1 debug view.
pub struct PileStepOut { overrides: HashMap<u64, PilePoseOverride>, newly_climbed_over: Vec<u64>, spots: Vec<PileSpotInfo> } // Output of one [`PileTracker::step`](super::PileTracker::step) call.

game_zombie/src/horde_tactics/tactics.rs

game_zombie/src/horde_tactics/tactics/camp_side.rs
pub enum CampSide { North, East, South, West } // Four cardinal sides of the square camp wall ring.
CampSide::parse(raw: &str) -> Option<Self> // Parses `"north"`, `"east"`, `"south"`, or `"west"` (case-insensitive).
CampSide::key(self) -> &'static str // Lowercase side key (`"north"`, `"east"`, `"south"`, `"west"`).
CampSide::index(self) -> usize // Index in `0..4`.
CampSide::from_index(idx: usize) -> Self // Converts a `0..4` index back to `CampSide`.
CampSide::local_normal(self) -> Vec2 // Outward unit normal in camp-local XZ (`North = (0, -1)`).
CampSide::local_angle(self) -> f32 // Camp-local angle (radians, `0 = +X`, `-PI/2 = -Z` North).
CampSide::from_local(local: Vec2) -> Self // Nearest camp side to a camp-local `(x, z)` offset.
CampSide::adjacent_sides(self) -> (Self, Self) // Left and right adjacent wall sides (90 degrees around the perimeter).
pub fn to_camp_local(center: Vec3, yaw: f32, p: Vec3) -> Vec2 // Converts a world point into camp-local XZ (`Vec2(x, z)`).
pub fn to_camp_world(center: Vec3, yaw: f32, x: f32, z: f32) -> Vec3 // Converts camp-local XZ back into world space at `center.y`.
pub fn side_wall_spot(center: Vec3, yaw: f32, wall_radius: f32, side: CampSide, lateral: f32, out_m: f32,) -> Vec3 // Target point `out_m` outside a specific `CampSide` with signed lateral offset along the wall.
pub fn outer_corner_waypoint(center: Vec3, yaw: f32, wall_radius: f32, from_side: CampSide, to_side: CampSide, margin_m: f32, go_clockwise: bool,) -> Option<Vec3> // Outer corner waypoint `(±(R + margin), ±(R + margin))` for routing around camp from `from_side` to `to_side`.
pub fn count_by_side(positions: &[Vec3], camp_center: Vec3, camp_yaw: f32) -> [usize // Counts attackers by nearest camp side `[North, East, South, West]`.

game_zombie/src/horde_tactics/tactics/defence.rs
pub struct DefenceGuard { position: Vec3, is_tower: bool } // Guard defence input for [`compute_sector_defences`].
pub struct DefenceInputs<'a> { camp_center: Vec3, camp_yaw: f32, wall_radius: f32, walls_level: u8, wall_hp_frac: f32, guards: &'a [DefenceGuard], base_part_positions: &'a [Vec3] } // Snapshot of camp defences used to populate `CampSectors` and choose the weakest wall.
pub fn sector_local_dir(sector: usize, count: usize) -> Vec2 // Maps sector index `0..count` of `CampSectors` to its camp-local direction `(cos, sin)`.
pub fn sector_to_side(sector: usize, count: usize) -> CampSide // Maps a sector index `0..count` to the nearest `CampSide`.
pub fn compute_sector_defences(sectors: &mut CampSectors, input: &DefenceInputs<'_>, cfg: &DefenceWeightsConfig,) // Computes defence score for each sector in `sectors` from wall HP, guards/towers, and base parts.
pub fn side_defences_from_sectors(sectors: &CampSectors) -> [f32 // Returns `[North, East, South, West]` aggregated defence scores from `CampSectors`.
pub fn crawler_evades_far_shot(dist_m: f32, roll_0_to_1: f32, cfg: &CrawlerTacticsConfig,) -> bool // Deterministic check for whether a crawler's low profile causes a distant guard shot to miss.

game_zombie/src/horde_tactics/tactics/routing.rs
pub enum RouteRole { Main, Flank, WeakWall } // Role of an attacker's tactical route (also used by F1 debug view).
pub struct AttackerRoute { role: RouteRole, target_side: CampSide, waypoint: Option<Vec3>, wall_spot: Vec3 } // Planned route for one siege attacker: optional corner waypoint then target wall spot.
pub fn id_unit_hash(id: u64) -> f32 // Deterministic unit hash in `[0, 1)` from `zombie_id`.
pub fn plan_attacker_route(zombie_id: u64, kind: &str, spawn_pos: Vec3, camp_center: Vec3, camp_yaw: f32, wall_radius: f32, attack_spot_out_m: f32, main_side: CampSide, weakest_side: CampSide, cfg: &HordeTacticsConfig,) -> AttackerRoute // Plans an attacker's tactical route by zombie kind (`runner` flanks, `brute` hits weakest wall).
pub fn siege_side_counts(total: usize, focus_side: Option<CampSide>, cfg: &HordeTacticsConfig,) -> [usize // Computes the count of attackers to spawn on each side `[North, East, South, West]`

game_zombie/src/horse_target.rs
pub struct TargetConfig { why: Option<String>, aggro_range_m: f32, hit_range_m: f32, min_attack_cooldown_sec: f32, wild_horses_ignored: bool } // Config from `data/horse_targeting.json`.
TargetConfig::from_json(text: &str) -> Result<Self, String> // Parses the config from JSON text.
TargetConfig::from_repo() -> Result<Self, String> // Loads `data/horse_targeting.json` through the repo path helper.
pub enum ZombieTarget { Player, Horse } // Who a zombie goes for.
pub fn pick_target(zombie_xz: [f32 // `Horse` only when the horse is not in camp, it is within `aggro_range_m` of the zombie,
pub fn in_hit_reach(zombie_xz: [f32 // True when the zombie is within `hit_range_m` (planar) of the horse.
pub fn horse_hit_per_second(attack_damage: f32, attack_cooldown: f32, min_cooldown: f32) -> f32 // Damage per second a zombie does to a horse: `attack_damage / max(attack_cooldown, min_cooldown)`.

game_zombie/src/influence/config.rs
pub struct GridNumbers { cell_metres: f32, half_size_metres: f32 }
pub struct ScentNumbers { drop_every_metres: f32, radius_metres: f32, amount: f32, decay_per_second: f32 }
pub struct NoiseNumbers { amount_per_radius_metre: f32, max_amount: f32, decay_per_second: f32 }
pub struct KillZoneNumbers { radius_metres: f32, amount: f32, decay_per_second: f32, avoid_weight: f32 }
pub struct CampSectorNumbers { count: usize, wall_band_metres: f32, breach_per_second: f32, decay_per_second: f32 }
pub struct HuntNumbers { min_strength: f32, goal_metres: f32 }
pub struct InfluenceConfig { grid: GridNumbers, update_seconds: f32, scent: ScentNumbers, noise: NoiseNumbers, kill_zone: KillZoneNumbers, camp_sectors: CampSectorNumbers, hunt: HuntNumbers } // The whole of `data/influence.json`.
InfluenceConfig::from_json(text: &str) -> Result<Self, serde_json::Error>
InfluenceConfig::load(path: &Path) -> Result<Self, Box<dyn Error>>
InfluenceConfig::load_default() -> Result<Self, Box<dyn Error>> // The real game data (`data/influence.json`), found at run time.

game_zombie/src/influence/grid.rs
pub struct Grid { cell: f32, n: usize, origin: (i64, i64), values: Vec<f32> }
Grid::new(centre: Vec2, half_size: f32, cell: f32) -> Self // A window covering `half_size` metres each way from `centre`, with cells of `cell` metres.
Grid::follow(&mut self, centre: Vec2) // Moves the window so it is centred on `centre`. Cells that stay in the window keep their values.
Grid::cells_per_side(&self) -> usize
Grid::cell_size(&self) -> f32
Grid::cell_centre(&self, ix: usize, iz: usize) -> Vec2 // The world position of the centre of window cell (ix, iz).
Grid::value(&self, ix: usize, iz: usize) -> f32 // The value in window cell (ix, iz), or 0 outside the window.
Grid::sample(&self, p: Vec2) -> f32 // The value at world point `p` (its cell), 0 outside the window.
Grid::gradient(&self, p: Vec2) -> Vec2 // Which way the value grows at `p`, in value per metre (central difference over the neighbours).
Grid::add_cone(&mut self, centre: Vec2, radius: f32, amount: f32) // Adds a cone centred on `centre`: `amount` at the centre, falling to 0 at `radius` metres.
Grid::scale(&mut self, factor: f32) // Multiplies every value by `factor` (0..1 for decay).
Grid::max_value(&self) -> f32 // The largest value in the window (0 when empty).

game_zombie/src/influence/maps.rs
pub enum InfluenceKind { Scent, Noise, KillZone } // Which map to look at (the F1 view shows each in its own colour).
pub struct InfluenceMaps { cfg: InfluenceConfig, scent: Grid, noise: Grid, kills: Grid, sectors: CampSectors, last_drop: Option<Vec2>, pending: f32 }
InfluenceMaps::new(cfg: InfluenceConfig, centre: Vec3) -> Self // Empty maps, the windows centred on `centre` (the player).
InfluenceMaps::config(&self) -> &InfluenceConfig
InfluenceMaps::grid(&self, kind: InfluenceKind) -> &Grid
InfluenceMaps::sectors(&self) -> &CampSectors
InfluenceMaps::sectors_mut(&mut self) -> &mut CampSectors // Mutable access to camp wall sectors so callers can feed wall health and guard defence.
InfluenceMaps::on_player(&mut self, pos: Vec3) // The player is at `pos`: leave a scent drop each `drop_every_metres` walked.
InfluenceMaps::on_noise(&mut self, pos: Vec3, radius: f32) // A sound of `radius` metres was made at `pos` (gunshot, car, scream). Louder (bigger radius) is
InfluenceMaps::on_kill(&mut self, pos: Vec3) // A zombie died at `pos`: the spot becomes a kill zone.
InfluenceMaps::on_breach(&mut self, offset: Vec2, dt: f32) // A zombie stands at `offset` from the camp centre (x, z) for `dt` seconds, within the wall band.
InfluenceMaps::update(&mut self, dt: f32, player: Option<Vec3>) // Per-frame step: every `update_seconds` decays all maps and moves the windows to follow `player`
InfluenceMaps::hunt_goal(&self, pos: Vec3) -> Option<Vec3> // Where a zombie at `pos` should walk to hunt: up the scent and noise, away from kill zones. None when

game_zombie/src/influence/mod.rs

game_zombie/src/influence/sectors.rs
pub struct CampSectors { breaches: Vec<f32>, defence: Vec<f32> }
CampSectors::new(count: usize) -> Self
CampSectors::count(&self) -> usize
CampSectors::sector_of(&self, offset_x: f32, offset_z: f32) -> usize // The sector index of an offset from the camp centre (x, z). Sector 0 starts at -x and turns
CampSectors::add_breach(&mut self, sector: usize, amount: f32)
CampSectors::set_defence(&mut self, sector: usize, defence: f32) // Sets how well a sector is defended (guards, turrets, wall pieces). Not used for decay.
CampSectors::breaches(&self, sector: usize) -> f32
CampSectors::defence(&self, sector: usize) -> f32 // Current defence value for `sector` (0 if out of range).
CampSectors::sector_scores(&self) -> (&[f32], &[f32]) // Slices of `(breaches, defence)` across all sectors.
CampSectors::scale(&mut self, factor: f32)
CampSectors::weakest(&self) -> Option<usize> // The sector with the most breach pressure above its defence, or None when no sector has any.
CampSectors::weakest_or_least_defended(&self) -> usize // Returns the weakest sector even when no breaches exceed defence yet (picks the lowest

game_zombie/src/lib.rs
pub mod adapt
pub mod director
pub mod flowfield
pub mod horse_target
pub mod horde
pub mod metro_spawn
pub mod mine_spawn
pub mod night_chase
pub mod nests
pub mod poi_zombies
pub mod spawner
pub mod spawner_config
pub mod street_herds
pub mod stadium_horde
pub mod zombie
pub mod zombie_voices
pub mod bosses
pub mod chasing
pub mod crowd
pub mod far_lod
pub mod horde_tactics
pub mod influence
pub mod wandering_herds

game_zombie/src/metro_spawn.rs
pub enum MetroZone { Edge, Midtown, Core } // District ring in New Halden, mirroring `world::MetroDistrict`.
pub struct ZoneSpawn { density: f32, max_active: u32, special_bonus: f32, day: Vec<TypeWeight>, night: Vec<TypeWeight> } // Spawn settings for one New Halden district in `data/spawning.json` `metro.zones`.
pub struct MetroZones { edge: ZoneSpawn, midtown: ZoneSpawn, core: ZoneSpawn } // All three New Halden district blocks in `data/spawning.json` `metro.zones`.
pub struct PlaceDanger { why: Option<String>, radius: f32, density_mult: f32, special_bonus: f32, brute_at_army_line: bool } // Extra danger around the R42 big places, from `data/spawning.json` `metro.placeDanger`.
pub struct ParkCalm { why: Option<String>, density_mult: f32, special_bonus: f32 } // Calm inside the R45 wild park, from `data/spawning.json` `metro.parkCalm`.
pub struct MetroSpawnConfig { why: Option<String>, zones: MetroZones, night_max_active_multiplier: f32, place_danger: Option<PlaceDanger>, park_calm: Option<ParkCalm> } // Top-level `metro` block in `data/spawning.json`.
MetroSpawnConfig::zone(&self, zone: MetroZone) -> &ZoneSpawn // Returns the config for the requested metro district.
MetroSpawnConfig::brute_at_army_line(&self) -> bool // True when `data/spawning.json` asks for a brute at the army line (read by R42-09).
pub struct MetroSpawnProfile { density: f32, max_active: u32, types: Vec<TypeWeight>, special_chance_bonus: f32 } // Resolved spawn profile for a single tick in New Halden.
pub fn metro_profile(cfg: &MetroSpawnConfig, zone: MetroZone, is_night: bool,) -> MetroSpawnProfile // Builds the active spawn profile for `zone` and `is_night` from `cfg`: the R41 numbers.
pub fn metro_profile_near_place(cfg: &MetroSpawnConfig, zone: MetroZone, is_night: bool, near_place: bool,) -> MetroSpawnProfile // Like [`metro_profile`], but while the player is within `metro.placeDanger.radius` of one of the
pub fn metro_profile_near_park(cfg: &MetroSpawnConfig, zone: MetroZone, is_night: bool, in_park: bool,) -> MetroSpawnProfile // Like [`metro_profile`], but while the player stands inside the R45 wild park the zone gets

game_zombie/src/mine_spawn.rs
pub struct MineZombieConfig { min_from_entrance_m: f32, spacing_m: f32, max_awake: u32, respawn_days: u32, kind: String, level_depth_m: Vec<f32>, per_level: Vec<u32> } // The `zombies` block of `data/mine.json`: counts, spacing, awake cap and respawn days.
MineZombieConfig::load() -> Result<Self, String> // Reads the `zombies` block from `data/mine.json`.
pub struct MineSpawnPoint { id: String, part: usize, level: u32, local: Vec3 } // One selected mine zombie spawn point, in mine-local metres (the mouth is the origin).
pub fn mine_spawn_points(cfg: &MineConfig, outside_parts: &[String], seed: i32, z: &MineZombieConfig,) -> Vec<MineSpawnPoint> // Selects the deterministic spawn points for a mine.

game_zombie/src/nests/config.rs
pub struct NestLootEntry { item: String, count: u32 } // One loot drop of a destroyed nest (`loot` in data/nests.json).
pub struct NestConfigData { per_town: u32, per_city: u32, city_radius_fraction: f32, town_margin_m: f32, min_spacing_m: f32, place_tries: u32, max_hp: f32, wave_bands: u32, wave_zombies: u32, wave_kinds: Vec<String>, wave_radius_m: f32, spawn_kind: String, spawn_every_s: f32, max_spawned: u32, active_range_m: f32, spawn_radius_m: f32, threat_per_day: f64, threat_relief: f64, marker_seen_m: f32, body_radius_m: f32, body_height_m: f32, model: String, loot: Vec<NestLootEntry> } // Every nest number and list (data/nests.json).
NestConfigData::from_repo() -> Result<Self, String> // Reads data/nests.json from the repo.
NestConfigData::from_json(text: &str) -> Result<Self, String> // Parses and checks the nest numbers.
NestConfigData::validate(&self) -> Result<(), String> // Checks the numbers are usable (a bad file turns nests off instead of panicking).
NestConfigData::wave_kind(&self, n: u32) -> &str // Zombie kind for the `n`-th zombie of a defense wave (kinds cycle, empty uses spawnKind).

game_zombie/src/nests/mod.rs

game_zombie/src/nests/place.rs
pub struct NestAnchor { id: String, center: Vec2, radius: f32 } // A place nests may be put in: an outer town or the city square.
pub struct NestSpot { id: String, town: String, position: Vec2 } // One nest placed in the world (XZ metres).
pub fn place_nests(seed: i32, towns: &[NestAnchor], city: Option<&NestAnchor>, cfg: &NestConfigData,) -> Vec<NestSpot> // Places `perTown` nests in every town and `perCity` in the city, deterministic from the seed.

game_zombie/src/nests/state.rs
pub const NESTS_SAVE_ID: &str // Save key in `systems.extra` for the nest HP/dead/seen map.
pub struct Nest { id: String, town: String, position: Vec2, max_hp: f32, hp: f32, destroyed: bool, seen: bool, bands_passed: u32, loot: Vec<(String, u32)>, rewarded: bool } // One nest in the world.
pub struct NestHit { wave: u32, destroyed: bool } // What one hit did to a nest.
pub struct NestReward { id: String, town: String, position: Vec2, loot: Vec<(String, u32)> } // The reward of a destroyed nest, for the game to hand out once.
pub struct Nests { list: Vec<Nest>, last_pressure_day: Option<u32> } // Every nest and the last day the town pressure was added.
pub fn wave_offsets(count: u32, radius: f32) -> Vec<Vec2> // Even ring offsets for one defense wave (XZ around the nest).
Nests::new(spots: &[NestSpot], cfg: &NestConfigData) -> Self // Fresh nests at the placed spots.
Nests::alive(&self) -> usize // Nests still standing.
Nests::alive_in_town(&self, town: &str) -> usize // Nests still standing in `town` (V10 N6: a town is freed once none are left).
Nests::hit(&mut self, index: usize, amount: f32, cfg: &NestConfigData) -> Option<NestHit> // One hit on nest `index`. None when the index is wrong, the nest is dead or the damage is bad.
Nests::daily_pressure(&mut self, day: u32, cfg: &NestConfigData) -> Vec<(String, f64)> // Threat added for each alive nest, once per day (empty on the same day again).
Nests::mark_seen(&mut self, player: Vec2, cfg: &NestConfigData) -> Vec<(String, Vec2)> // Marks every nest within `markerSeenM` of the player as seen. Returns the newly seen ones.
Nests::take_rewards(&mut self) -> Vec<NestReward> // Rewards of destroyed nests not handed out yet (each once).
Nests::to_save(&self) -> serde_json::Value // The save value stored under [`NESTS_SAVE_ID`].
Nests::load_save(&mut self, value: &serde_json::Value, cfg: &NestConfigData) // Restores HP, dead and seen by nest id. Unknown ids and bad entries are skipped.

game_zombie/src/night_chase/chase.rs
pub struct ChaseInput { dt: f32, hour: f32, gunshot: bool, sprinting: bool, zombies_near: usize, seen: bool, indoors: bool } // What the game knows about this frame.
pub struct ChaseOutput { is_night: bool, level: u8, heat_fraction: f32, speed_mult: f32, hearing_mult: f32, call_radius_m: f32, call_now: bool, runners: usize, xp_multiplier: f32 } // What the chase does this frame.
pub struct NightChase { heat: Heat, call_timer: f32, runners_spawned: bool } // The chase state carried across frames. Resets at dawn.
NightChase::update(&mut self, input: ChaseInput, cfg: &NightChaseConfig) -> ChaseOutput // Advances one frame and reports the level and its effects.
NightChase::level(&self, cfg: &NightChaseConfig) -> u8 // Current level (0..4).
NightChase::heat_fraction(&self, cfg: &NightChaseConfig) -> f32 // Current heat as 0..1 of the maximum.
NightChase::heat(&self) -> f32 // Current heat value.
NightChase::reset(&mut self) // Back to a fresh night (dawn).

game_zombie/src/night_chase/config.rs
pub struct NightChaseConfig { night: NightRule, heat: HeatRule, levels: LevelRule } // The whole file: night hours, heat rules and what each level does.
pub struct NightRule { start_hour: f32, dawn_hour: f32, xp_multiplier: f32 } // When night is, and the XP multiplier it gives.
pub struct HeatRule { max: f32, shot_fill: f32, sprint_fill_per_second: f32, seen_fill_per_second: f32, near_radius_m: f32, seen_radius_m: f32, gunshot_min_radius_m: f32, cool_per_second: f32, quiet_cool_per_second: f32, indoor_cool_per_second: f32, level_steps: [f32; 4] } // How fast the heat fills from loud acts and how fast it cools again.
pub struct LevelRule { speed_multipliers: [f32; 5], hearing_multipliers: [f32; 5], call_radius_m: [f32; 5], call_every_seconds: f32, runner_group: [usize; 5], runner_ring_min_m: f32, runner_ring_max_m: f32 } // What each chase level (0..4) does.
NightChaseConfig::from_json(text: &str) -> Result<Self, String> // Reads the numbers from JSON text and checks them.
NightChaseConfig::load_default() -> Result<Self, String> // Reads `data/night_chase.json`.
NightChaseConfig::validate(&self) -> Result<(), String> // Checks the numbers are usable: a sane night window, a meter that can reach every step,
pub fn is_night(hour: f32, cfg: &NightChaseConfig) -> bool // True when `hour` (0..24) is inside the night window (it wraps past midnight).
pub fn night_xp_multiplier(hour: f32, cfg: &NightChaseConfig) -> f32 // The XP multiplier at `hour`: the night bonus at night, plain 1 by day.

game_zombie/src/night_chase/heat.rs
pub struct Heat { value: f32 } // The chase heat meter, from 0 up to the configured maximum.
Heat::new() -> Self
Heat::value(&self) -> f32 // The heat right now.
Heat::add(&mut self, amount: f32, max: f32) // Adds heat, clamped to `max`. Ignores non-finite or non-positive amounts.
Heat::cool(&mut self, amount: f32) // Takes heat away, never below 0. Ignores non-finite or non-positive amounts.
Heat::reset(&mut self) // Back to 0 (dawn).
Heat::level(&self, steps: &[f32 // 0..4: how many level steps the heat has passed.
Heat::fraction(&self, max: f32) -> f32 // The meter as 0..1 of `max` (for the HUD bar).

game_zombie/src/night_chase/mod.rs
pub mod chase
pub mod config
pub mod heat

game_zombie/src/poi_zombies/manager.rs
pub const DEFAULT_APPROACH_DISTANCE: f32 // Default approach distance in metres if config is unavailable (matches data/poi.json).
pub const DEFAULT_MAX_ACTIVE_ZOMBIES: usize // Default cap on active zombies from buildings (matches data/poi.json).
pub const DEFAULT_DESPAWN_DISTANCE: f32 // Default despawn distance in metres (matches data/spawning.json / PoiManager.cs).
pub struct PoiZombies { world_seed: i32, approach_distance: f32, max_active_zombies: usize, despawn_dist: f32, is_night: bool, visited: HashSet<String>, remaining: HashMap<String, usize>, pending_spawns: HashMap<String, usize>, zombie_to_poi: HashMap<u64, String>, awake: HashSet<u64>, config: PoiConfigData, spawn_config: Option<SpawnConfig>, spawner_rng: SpawnerRng } // Pure logic manager for zombies waiting inside and around POI buildings.
PoiZombies::new(world_seed: i32) -> Self // Creates a manager loading configuration from `data/poi.json` and `data/spawning.json`.
PoiZombies::with_config(world_seed: i32, config: PoiConfigData) -> Self // Creates a manager with custom POI configuration.
PoiZombies::is_visited(&self, poi_id: &str) -> bool // True if the building has woken before or was loaded from a visit save.

game_zombie/src/poi_zombies/manager/clear.rs
PoiZombies::is_cleared(&self, poi_id: &str) -> bool // True once the building has woken and none of its zombies are left alive.
PoiZombies::visited_ids(&self) -> Vec<String> // Returns sorted list of all visited POI ids.
PoiZombies::remaining_zombies(&self, poi_id: &str) -> usize // Total alive or pending zombies for a specific POI.
PoiZombies::awake_count(&self) -> usize // Number of awake zombies currently tracked.
PoiZombies::mark_woken_for_test(&mut self, poi_id: &str, zombies: usize) // Test hook: marks a building woken with this many zombies, without spawning any.
PoiZombies::on_zombie_died(&mut self, zombie_id: u64) -> Option<String> // Handles a zombie death. If this was the last zombie of a building, returns `Some(cleared_poi_id)`.
PoiZombies::on_zombie_despawned(&mut self, zombie_id: u64) -> Option<String> // Despawns a building zombie that fell too far behind. Returns `Some(cleared_poi_id)` if all are gone.
PoiZombies::check_despawns(&self, player: Vec3, zombie_positions: &[(u64, Vec3)]) -> Vec<u64> // Identifies tracked zombies that are farther than `despawn_dist` from `player`.

game_zombie/src/poi_zombies/manager/save.rs
PoiZombies::to_save(&self) -> Value // Serializes visited POIs matching Godot WorldState save format.
PoiZombies::from_save(&mut self, data: &Value) // Loads visited POIs matching Godot WorldState load format.

game_zombie/src/poi_zombies/manager/spawn.rs
PoiZombies::update(&mut self, player: Vec3, sites: &[PoiZombieSite], alive_zombies: usize,) -> Vec<PoiSpawn> // Wakes buildings within wake range that are not yet visited.
PoiZombies::on_zombie_spawned(&mut self, poi_id: &str, zombie_id: u64) // Registers a newly spawned zombie for a building lot.
PoiZombies::pick_kind(&mut self) -> String // Picks a zombie type id using SpawnerRng and SpawnConfig.

game_zombie/src/poi_zombies/mod.rs

game_zombie/src/poi_zombies/save.rs
pub const POI_ZOMBIES_SAVE_ID: &str // Godot system id for WorldState, which owns visited POIs.
pub const POI_ZOMBIES_SAVE_KEY: &str // Exact Godot key within WorldState save data for visited POI ids.
pub fn to_save_visited_pois(visited: &HashSet<String>) -> Value // Serializes a set of visited POI ids into the Godot-compatible WorldState JSON structure.
pub fn from_save_visited_pois(data: &Value) -> HashSet<String> // Loads visited POI ids from a Godot save value.

game_zombie/src/poi_zombies/types.rs
pub struct PoiZombieSite { poi_id: String, building_id: String, position: Vec3, yaw: f32, spawn_points: Vec<Vec3> } // Lightweight description of a POI building site for zombie wake and spawn checks.
PoiZombieSite::new(poi_id: impl Into<String>, building_id: impl Into<String>, position: Vec3, yaw: f32, spawn_points: Vec<Vec3>,) -> Self
PoiZombieSite::world_spawn_point(&self, index: usize) -> Option<Vec3> // Computes the world position of the spawn marker at index `i` (modulo `spawn_points.len()`).
pub struct PoiSpawn { poi_id: String, position: Vec3, kind: String, model: Option<String> } // A request to spawn one zombie inside or around a building.
PoiSpawn::new(poi_id: impl Into<String>, position: Vec3, kind: impl Into<String>) -> Self
PoiSpawn::with_model(mut self, model: Option<String>) -> Self // Same spawn with a chosen look (`spawn_kind_look` draws it, the stats stay the kind's).

game_zombie/src/spawner.rs
pub const MAX_SPAWN_SLOPE_DEG: f32
pub const SLOPE_PROBE_DIST: f32
pub const CLEARANCE_HEIGHT: f32
pub const FLOOR_OFFSET: f32
pub const SPAWN_ATTEMPTS_PER_TICK: usize
pub const CHASE_KEEP_FACTOR: f32 // A chasing zombie is kept this much farther than the normal despawn distance.
pub struct SpawnContext<'a> { player_position: Vec3, player_forward: Vec3, is_night: bool, alive_zombies: &'a [ActiveZombie], settlements: &'a [SettlementSite], settlement_config: Option<&'a SettlementConfigData>, physics: &'a PhysicsWorld, ground_check: Option<&'a dyn Fn(Vec3) -> Option<Vec3>>, zombie_amount: f32, biome_name: Option<&'a str>, tier_mult: f32, in_city: bool, in_city_core: bool, in_town: bool, spawn_rate_multiplier: f32, max_active_multiplier: f32, special_chance: f32, metro: Option<MetroSpawnProfile> } // Snapshot of the game state needed to place or despawn zombies this tick.
SpawnContext<'a>::new(player_position: Vec3, physics: &'a PhysicsWorld, alive_zombies: &'a [ActiveZombie], settlements: &'a [SettlementSite],) -> Self
SpawnContext<'a>::with_multipliers(mut self, rate: f32, max_active: f32, special: f32) -> Self
SpawnContext<'a>::with_in_city(mut self, in_city: bool) -> Self
SpawnContext<'a>::with_in_city_core(mut self, in_city_core: bool) -> Self
SpawnContext<'a>::with_in_town(mut self, in_town: bool) -> Self
SpawnContext<'a>::with_night(mut self, is_night: bool) -> Self
SpawnContext<'a>::with_forward(mut self, forward: Vec3) -> Self
SpawnContext<'a>::with_zombie_amount(mut self, amount: f32) -> Self
SpawnContext<'a>::with_biome(mut self, biome: &'a str) -> Self
SpawnContext<'a>::with_biome_id(mut self, biome: BiomeId) -> Self
SpawnContext<'a>::with_tier_mult(mut self, tier_mult: f32) -> Self
pub fn nearest_camp_distance(point: Vec3, settlements: &[SettlementSite]) -> f32 // Distance in metres ignoring height from the point to the nearest camp centre.
pub fn in_no_spawn_zone(point: Vec3, settlements: &[SettlementSite], cfg: Option<&SettlementConfigData>,) -> bool // True when the point is within the safe zone plus the spawn padding.
pub fn try_ground_physics(physics: &PhysicsWorld, point: Vec3) -> Option<Vec3> // Queries PhysicsWorld: finds ground height, checks slope limit and body clearance.
pub struct Spawner { config: SpawnConfig, rng: SpawnerRng, play_time: f32, spawn_timer: f32, start_delay: f32, spawn_interval: f32, max_active: u32, ignore_biome_density: bool } // Open world zombie spawner pure logic state machine.
Spawner::new(config: SpawnConfig, seed: u64) -> Self
Spawner::scaled_max_active(&self, zombie_amount: f32) -> u32 // Active cap scaled by the difficulty's zombie multiplier.
Spawner::calculate_cap(&self, ctx: &SpawnContext) -> usize // Full spawn cap taking difficulty, biome, danger tier, night factor, camp proximity and city into account.
Spawner::pick_spawn_type_id<'a>(&'a mut self, biome_name: Option<&str>, is_night: bool, in_city: bool, in_city_core: bool, special_chance: f32, metro: Option<&'a MetroSpawnProfile>,) -> &'a str // Picks the zombie type id for a single spawn: metro profile, else biome special, then global special, then table.
Spawner::update(&mut self, dt: f32, ctx: &SpawnContext) -> SpawnOrders // Advances time, issues despawns for out-of-range zombies, and attempts spawning up to the cap.

game_zombie/src/spawner_config.rs
pub struct SpawnConfig { max_active: u32, hard_cap: usize, min_spawn_dist: f32, max_spawn_dist: f32, despawn_dist: f32, spawn_interval: f32, start_delay: f32, out_of_view_angle_deg: f32, biome_density: HashMap<String, f32>, biome_specials: HashMap<String, Vec<BiomeSpecialEntry>>, night_max_active_multiplier: f32, camp_density: CampDensityRule, types: SpawnTypeTable, city: Option<CitySpawnConfig>, town_density: f32, metro: Option<MetroSpawnConfig> } // Shape of data/spawning.json.
pub struct BiomeSpecialEntry { kind: String, share: f32 } // One biome-specific special spawn share entry in `data/spawning.json` `biomeSpecials`.
pub struct CitySpawnConfig { density: f32, max_active: u32, core_night_types: Vec<SpawnTypeEntry> }
pub struct CampDensityRule { radius: f32, factor: f32 }
pub struct SpawnTypeTable { day: Vec<SpawnTypeEntry>, night: Vec<SpawnTypeEntry> }
pub struct SpawnTypeEntry { id: String, weight: f32 }
SpawnConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parse raw JSON text. Missing fields or unknown fields produce errors.
SpawnConfig::load(path: &Path) -> Result<Self, Box<dyn Error>> // Load the configuration file at the specified filesystem path.
SpawnConfig::load_default() -> Result<Self, Box<dyn Error>> // Load default configuration from data/spawning.json via repository root path.
SpawnConfig::camp_factor_for(&self, distance_to_camp: f32, night: bool) -> f32 // Lighter daytime spawning near a camp, so a new player can get going.
SpawnConfig::density_for(&self, biome_name: &str) -> f32 // Biome density multiplier; unknown biomes count as 1.
SpawnConfig::density_for_biome(&self, biome: BiomeId) -> f32 // Biome density multiplier for a typed `BiomeId`.
SpawnConfig::pick_biome_special<'a>(&'a self, rng: &mut SpawnerRng, biome_name: &str,) -> Option<&'a str> // Rolls a biome-specific special zombie kind for `biome_name`, if configured.
SpawnConfig::all_type_ids(&self) -> Vec<String> // Every zombie type id that either table can spawn.
SpawnConfig::pick_type_id<'a>(&'a self, rng: &mut SpawnerRng, night: bool) -> &'a str // Picks a zombie type id by weight from the day or night table.
SpawnConfig::pick_type_id_core<'a>(&'a self, rng: &mut SpawnerRng, night: bool, in_city_core: bool,) -> &'a str // Picks a zombie type id by weight taking day/night and city core into account.
SpawnConfig::pick_from_slice<'a>(rng: &mut SpawnerRng, table: &'a [SpawnTypeEntry]) -> &'a str // Picks a zombie type id by weight from a slice of entries.
pub struct SpawnerRng(u64) // Deterministic xorshift64 random generator for reproduction across platforms.
SpawnerRng::new(seed: u64) -> Self
SpawnerRng::next_u64(&mut self) -> u64
SpawnerRng::next_f32(&mut self) -> f32
SpawnerRng::range(&mut self, lo: f32, hi: f32) -> f32
SpawnerRng::next_bool(&mut self) -> bool
pub struct ActiveZombie { id: u64, position: Vec3, is_chasing: bool } // Position and state of one active zombie, used to check despawns.
ActiveZombie::new(id: u64, position: Vec3) -> Self
ActiveZombie::chasing(id: u64, position: Vec3) -> Self
pub struct SpawnOrder { type_id: String, position: Vec3 }
pub struct SpawnOrders { spawns: Vec<SpawnOrder>, despawns: Vec<u64> }

game_zombie/src/stadium_horde.rs
pub struct StadiumHordeConfig { why: Option<String>, total: usize, inside_hour: f32, leave_start_hour: f32, outside_hour: f32, return_start_hour: f32, active_radius_m: f32, despawn_radius_m: f32, roam_radius_m: f32, roam_arrive_m: f32 } // Config from `data/stadium_horde.json`.
StadiumHordeConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the config. Returns a readable error when a rule is broken.
StadiumHordeConfig::from_repo() -> Result<Self, String> // Loads `data/stadium_horde.json` through the repo path helper.
pub enum HordePhase { Inside, Leaving, Outside, Returning } // Where the horde is in its day.
pub struct HordeSplit { inside: usize, outside: usize } // How many virtual members are on the pitch and how many are out on the streets.
pub fn phase_at(hour: f32, cfg: &StadiumHordeConfig) -> HordePhase // Phase of the horde at `hour` (game clock, wraps past 24).
pub fn split_counts(hour: f32, cfg: &StadiumHordeConfig) -> HordeSplit // Splits `total` into inside and outside counts at `hour`. Always `inside + outside == total`.
pub fn gate_for_member(member: usize, gates: usize) -> usize // Gate index (0..gates) for a member. Members are dealt to gates in turn. With no gates, 0.
pub fn wants_real(dist_m: f32, cfg: &StadiumHordeConfig) -> bool // True when a member this far from the player should become a real zombie.
pub fn roam_point(gate: glam::Vec2, centre: glam::Vec2, unit: f32, cfg: &StadiumHordeConfig) -> glam::Vec2 // Next roam point for an outside member: `roam_radius_m` out from `gate`, away from the stadium
pub fn may_despawn(dist_m: f32, chasing: bool, cfg: &StadiumHordeConfig) -> bool // True when a real horde zombie may be removed: never while it is chasing.

game_zombie/src/street_herds.rs
pub struct StreetHerdOrders { spawn: Vec<(u32, Vec<Vec3>)>, despawn_routes: Vec<u32> } // Orders emitted by `StreetHerds::update` for `rotland/` to spawn or despawn horde zombies.
pub struct StreetHerdsSaveState { killed_on_day: Vec<(u32, i32)> } // Serializable state for killed herds (stored in save `extra`).
pub struct StreetHerds { routes: Vec<HerdRoute>, by_id: HashMap<u32, usize>, states: Vec<HerdState>, cfg: HerdsConfig } // Manages dormant/active/killed states for all avenue zombie herds in New Halden.
StreetHerds::new(routes: Vec<HerdRoute>, cfg: HerdsConfig) -> Self // Creates a new `StreetHerds` manager with all routes starting dormant.
StreetHerds::update(&mut self, world_time: f64, player: Vec3, alive: &dyn Fn(u32) -> usize, ground: &dyn Fn(f32, f32) -> f32,) -> StreetHerdOrders // Updates all herds for `world_time` (real seconds) and `player` world position.
StreetHerds::update_with_day(&mut self, world_time: f64, day: i32, player: Vec3, alive: &dyn Fn(u32) -> usize, ground: &dyn Fn(f32, f32) -> f32,) -> StreetHerdOrders // Same as `update`, using an explicit in-game day number from the clock.
StreetHerds::leader_target(&self, route: u32, world_time: f64) -> Vec3 // Next world position a walking herd's leader should head toward at `world_time`.
StreetHerds::on_noticed(&mut self, route: u32) // Marks that a member of `route` noticed the player, putting the herd into chasing state.
StreetHerds::is_chasing(&self, route: u32) -> bool // True if at least one member of `route` has noticed the player while active.
StreetHerds::is_whole_herd_aggro(&self, route: u32) -> bool // True once at least `aggroShare` of the herd's members have noticed the player.
StreetHerds::to_save_state(&self) -> StreetHerdsSaveState // Exports only the per-route killed-on-day list for saving.
StreetHerds::from_save_state(&mut self, state: &StreetHerdsSaveState) // Restores killed-on-day states from a save (other routes become dormant).
pub fn herd_column_m(cfg: &HerdsConfig, size: u32) -> f32 // Length of a herd's walking column: `columnPerZombieM` per zombie, at least `spreadM`.

game_zombie/src/wandering_herds/config.rs
pub struct TypeWeight { id: String, weight: f32 } // Weighted zombie kind entry inside `mega_herds.json`.
pub struct MegaHerdConfig { why: Option<String>, herd_count: usize, size_min: u32, size_max: u32, speed_min_mps: f32, speed_max_mps: f32, lure_speed_multiplier: f32, chase_speed_mps: f32, min_dist_from_camp_m: f32, camp_safe_padding_m: f32, min_dist_from_start_m: f32, min_spacing_between_herds_m: f32, coarse_step_seconds: f32, node_spacing_m: f32, junction_merge_m: f32, waypoint_arrive_m: f32, active_radius_m: f32, despawn_radius_m: f32, column_per_zombie_m: f32, spread_m: f32, noise_hear_multiplier: f32, noise_max_lure_dist_m: f32, noise_min_radius_m: f32, noise_min_heat: f32, noise_lure_duration_s: f32, lure_arrive_m: f32, warning_radius_m: f32, warning_cooldown_s: f32, warning_text: String, hud_banner_text: String, map_label_text: String, type_mix: Vec<TypeWeight> } // All tuning numbers and warning text templates for wandering mega-herds.
MegaHerdConfig::from_json(text: &str) -> Result<Self, String>
MegaHerdConfig::load(path: &Path) -> Result<Self, Box<dyn Error>>
MegaHerdConfig::load_default() -> Result<Self, Box<dyn Error>>
MegaHerdConfig::pick_kind(&self, roll: f32) -> &str // Picks a zombie kind id using a unit roll in `[0, 1)`.
MegaHerdConfig::format_warning(&self, count: u32, dir: &str) -> String
MegaHerdConfig::format_hud_banner(&self, count: u32) -> String
MegaHerdConfig::format_map_label(&self, count: u32) -> String

game_zombie/src/wandering_herds/manager.rs
pub struct MegaHerdSpawn { herd_id: u32, positions: Vec<Vec3>, kinds: Vec<String>, target: Vec3, speed: f32 } // Spawn order emitted when a mega-herd activates or refills from virtual reserve.
pub struct MegaHerdOrders { spawns: Vec<MegaHerdSpawn>, despawn_herds: Vec<u32> } // Orders emitted each tick for `rotland/` to materialize or merge back real zombies.
pub struct MegaHerdWarning { herd_id: u32, position: Vec2, size: u32 } // Warning snapshot for a nearby living mega-herd.
pub struct MegaHerdManager { cfg: MegaHerdConfig, graph: RouteGraph, herds: Vec<MegaHerd>, camp_center: Option<Vec2>, camp_excl_radius_m: f32, rng_state: u64, far_accum: f32 } // Coordinates all wandering mega-herds in a world.
MegaHerdManager::new(cfg: MegaHerdConfig, graph: RouteGraph, seed: u64, player_start: Vec2, camp_center: Option<Vec2>, safe_zone_half: f32,) -> Self // Deterministically initializes `cfg.herd_count` wandering mega-herds along `graph`.
MegaHerdManager::config(&self) -> &MegaHerdConfig
MegaHerdManager::graph(&self) -> &RouteGraph
MegaHerdManager::herds(&self) -> &[MegaHerd]
MegaHerdManager::herds_mut(&mut self) -> &mut [MegaHerd]
MegaHerdManager::camp_exclusion_radius(&self) -> f32

game_zombie/src/wandering_herds/manager/goals.rs

game_zombie/src/wandering_herds/manager/noise.rs
MegaHerdManager::apply_noises(&mut self, noises: &[(Vec3, f32)], noise_grid: Option<&Grid>) // Feeds frame noises (shots, cars, boats, screams) and the R79 noise heat map to lure nearby herds.
MegaHerdManager::nearby_warnings(&self, player: Vec2) -> Vec<MegaHerdWarning> // Returns living mega-herds within `warningRadiusM` of `player`, sorted nearest first.

game_zombie/src/wandering_herds/manager/rng.rs

game_zombie/src/wandering_herds/manager/save.rs
MegaHerdManager::to_save_state(&self) -> MegaHerdSaveState // Exports group state for saving in `systems.extra["mega_herds"]`.
MegaHerdManager::from_save_state(&mut self, save: &MegaHerdSaveState) // Restores herds from a save. An empty list (e.g. default/old save) keeps initial herds.

game_zombie/src/wandering_herds/manager/spawn.rs
MegaHerdManager::reconcile_spawned(&mut self, herd_id: u32, requested: usize, actual: usize) // Reconciles virtual reserve if fewer real zombies were spawned than requested (e.g. cap edge).

game_zombie/src/wandering_herds/manager/step.rs
MegaHerdManager::step(&mut self, dt: f32, player: Vec2, alive_in_herd: &dyn Fn(u32) -> u32, hard_cap: usize, total_alive: usize, ground: &dyn Fn(f32, f32) -> f32,) -> MegaHerdOrders // Advances far herds in coarse throttled steps and handles spawn-in / merge-back with hysteresis.
MegaHerdManager::sync_active_centroid(&mut self, herd_id: u32, centroid: Vec2, heading: Option<f32>) // Keeps active herd centroid synced with real zombies (clamped outside camp exclusion).
MegaHerdManager::leader_target(&self, herd_id: u32) -> Option<(Vec2, f32)> // Current steering target `(xz, speed)` for an active herd's leader.

game_zombie/src/wandering_herds/mod.rs
pub mod config
pub mod manager
pub mod route
pub mod state

game_zombie/src/wandering_herds/route.rs
pub struct RouteGraph { nodes: Vec<Vec2>, adj: Vec<Vec<(usize, u64)>>, edges: Vec<(usize, usize)>, town_nodes: Vec<usize> } // Graph of map road waypoints connecting outer towns and highways, excluding the camp safe zone.
RouteGraph::from_world(roads: &RoadNetwork, towns: &[TownSite], extra_roads: &[&[Vec2]], cfg: &MegaHerdConfig, camp_center: Option<Vec2>, safe_zone_half: f32,) -> Self // Builds the route graph from the world's `RoadNetwork`, `TownSite`s, and optional extra roads
RouteGraph::build(polylines: &[&[Vec2]], town_centers: &[Vec2], node_spacing_m: f32, junction_merge_m: f32, camp_center: Option<Vec2>, camp_excl_radius_m: f32,) -> Self // Builds a route graph from arbitrary XZ polylines and town centres.
RouteGraph::shortest_path(&self, start: usize, goal: usize) -> Option<Vec<usize>> // Shortest path from `start` to `goal` using `pathfinding::prelude::astar`.
RouteGraph::nodes(&self) -> &[Vec2]
RouteGraph::edges(&self) -> &[(usize, usize)]
RouteGraph::town_nodes(&self) -> &[usize]
RouteGraph::node_pos(&self, idx: usize) -> Option<Vec2>
RouteGraph::nearest_node(&self, pos: Vec2) -> Option<usize>
RouteGraph::distance_to_route(&self, pos: Vec2) -> f32 // Shortest Euclidean distance from `pos` to any edge (or node) of the route graph.

game_zombie/src/wandering_herds/state.rs
pub const MEGA_HERD_SAVE_VERSION: u32
pub struct MegaHerd { id: u32, position: Vec2, heading: f32, speed: f32, route_nodes: Vec<usize>, route_cursor: usize, goal_node: usize, lure_target: Option<Vec2>, lure_timer: f32, active: bool, virtual_reserve: u32, spawned_real: u32 } // One wandering mega-herd tracked as cheap group data when far, and real zombies when near.
MegaHerd::total_size(&self) -> u32 // Total living members (spawned real zombies + unspawned virtual reserve).
MegaHerd::is_lured(&self) -> bool
pub struct MegaHerdRecord { id: u32, position: [f32; 2], heading: f32, size: u32, speed: f32, goal_node: usize, lure_target: Option<[f32; 2]>, lure_timer: f32 } // Serializable snapshot of a single mega-herd for `systems.extra["mega_herds"]`.
pub struct MegaHerdSaveState { version: u32, herds: Vec<MegaHerdRecord> } // Serializable state of all mega-herds; defaults cleanly when absent in old saves.
pub fn yaw_from_dir(dir: Vec2) -> f32 // Converts a 2D XZ direction into Godot yaw (`forward = (-sin yaw, -cos yaw)`).
pub fn dir_from_yaw(yaw: f32) -> Vec2 // Converts a Godot yaw into a unit 2D XZ direction `(x, z)`.

game_zombie/src/zombie/acid.rs
pub struct AcidBlob { from: Vec3, to: Vec3, elapsed: f32, travel_seconds: f32, damage: f32, radius: f32, seconds: f32, player_dps: f32, zombie_dps: f32 } // One acid blob in flight: the two ends, how long it has flown, and what its splash leaves.
AcidBlob::from_spit(spit: SpecialSpit, from: Vec3) -> Self // A blob launched from `from` (the spitter's mouth) that lands where `spit` aimed.
AcidBlob::progress(&self) -> f32 // Flight progress in `0..=1`.
AcidBlob::step(&mut self, dt: f32) -> (Vec3, bool) // Advances the blob by `dt`. Returns its position this frame and whether it landed (last step).
AcidBlob::splash(&self) -> AcidSplash // The puddle this blob leaves when it lands.
pub struct AcidSplash { pos: Vec3, from: Vec3, radius: f32, seconds: f32, damage: f32, player_dps: f32, zombie_dps: f32 } // Where an acid blob landed and what it does there.
AcidSplash::hits(&self, point: Vec3) -> bool // True when `point` is inside the splash (flat distance, so height does not matter).
pub struct AcidPuddle { pos: Vec3, radius: f32, remaining: f32, duration: f32, player_dps: f32, zombie_dps: f32 } // One puddle on the ground, fading as its seconds run out.
AcidPuddle::alpha(&self) -> f32 // Remaining lifetime fraction in `0.0..=1.0` (for the ground disc's fade).
AcidPuddle::contains(&self, point: Vec3) -> bool // True when `point` stands in the puddle (flat distance).
pub struct AcidPuddles { puddles: Vec<AcidPuddle> } // Every live acid puddle: spawned by spitter splashes, ticked once a frame.
AcidPuddles::new() -> Self
AcidPuddles::spawn(&mut self, splash: AcidSplash) // Adds a puddle from a landed splash. Bad numbers (not finite, no radius or time) are ignored.
AcidPuddles::update(&mut self, dt: f32) // Ages every puddle by `dt` and drops the expired ones.
AcidPuddles::damage_at(&self, pos: Vec3) -> (f32, f32) // `(player_dps, zombie_dps)` at `pos`: the strongest puddle covering it.
AcidPuddles::active(&self) -> &[AcidPuddle] // The live puddles, for drawing.
AcidPuddles::len(&self) -> usize
AcidPuddles::is_empty(&self) -> bool
AcidPuddles::clear(&mut self)

game_zombie/src/zombie/anim_fade.rs
pub struct ZombieAnimConfig { fade_default: f32, fade_into_attack: f32, fade_into_hit: f32, fade_into_death: f32, fade_between_locomotion: f32, min_rate: f32, max_rate: f32, blend_max_distance: f32, death_angle_deg: f32, ref_speeds: BTreeMap<String, f32> }
ZombieAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error>
ZombieAnimConfig::from_repo() -> Option<Self>
ZombieAnimConfig::ref_speed(&self, clip: &str) -> Option<f32>
ZombieAnimConfig::fade_seconds_for(&self, prev: AnimClip, next: AnimClip) -> f32
pub struct AnimFade { initialized: bool, current_key: u64, current_time: f32, prev_key: u64, prev_time: f32, fade_left: f32, fade_total: f32 } // Per-zombie visual animation state (Copy). Clips are identified by a u64 key (hash of the clip name).
AnimFade::update(&mut self, dt: f32, key: u64, rate: f32, fade_seconds: f32) // Call every frame with the clip chosen this frame. Starts a fade when the key changes.
AnimFade::time(&self) -> f32
AnimFade::blend(&self) -> Option<(u64, f32, f32)> // (previous key, previous time, weight of the CURRENT clip 0..1) while fading, else None.
pub fn clip_key(name: &str) -> u64 // Stable FNV-1a 64-bit hash for clip names.
pub fn locomotion_rate(speed: f32, ref_speed: f32, cfg: &ZombieAnimConfig) -> f32 // Playback rate for a locomotion clip from ground speed (clamped by config).
pub fn death_clip(knock_dir: Vec3, yaw: f32) -> &'static str // Death clip from the hit direction (flat knockback) and the zombie's yaw (forward = (-sin yaw, 0, -cos yaw)).

game_zombie/src/zombie/attack.rs
pub const BITE_REACH_MARGIN: f32 // Extra reach past `attack_range`, so a bite does not miss by a few centimetres.
pub struct AttackHit { damage: f32 } // A bite that landed. The caller applies the damage to the target.
pub struct ZombieAttack { windup: f32, cooldown: f32, reach: f32, damage: f32, phase: Phase, timer: f32 } // One zombie's bite. `start` begins an attack; `update` times it and reports a bite.
ZombieAttack::new(def: &ZombieDef) -> Self
ZombieAttack::start(&mut self) // Starts a new attack. The bite lands once the windup time has passed.
ZombieAttack::is_active(&self) -> bool // True from `start` until the cooldown after the bite has ended.
ZombieAttack::update(&mut self, dt: f32, distance_to_target: f32) -> Option<AttackHit> // Advance by `dt` seconds. `distance_to_target` is the horizontal distance in metres (height is

game_zombie/src/zombie/brain.rs
pub struct ZombieBrain { state: ZombieState, numbers: Numbers, home: Vec3, senses: Senses, attack: ZombieAttack, steering: ZombieSteering, rng: Rng, time_in_state: f32, timer: f32, looking_around: bool, goal: Vec3, look_point: Option<Vec3>, walk_velocity: Vec3, stagger_timer: f32, crawler: bool, leg_hits: u32, scream_chance: f32, hideout_override: Option<bool>, bang_on_arrive: bool, herd_timer: f32, horde: Option<Arc<Mutex<ZombieHorde>>>, just_screamed: bool, eat_chance_override: Option<f32>, is_screamer: bool, has_screamed: bool, horde_steer: Option<Vec3>, lure: Option<Vec3>, stalker: Option<StalkerConfig>, player_facing: Vec3, motion: MotionNumbers, hunt_goal: Option<Vec3>, ring_angle: f32, far_kinematic: bool, ignores_safe_zone: bool, base_wander_speed: f32, base_chase_speed: f32 } // One zombie's brain. Build with `new`, then call `update` once per frame.

game_zombie/src/zombie/brain/construct.rs
ZombieBrain::new(def: &ZombieDef, tuning: &ZombieBehaviourDef, home: Vec3, seed: u64) -> Self
ZombieBrain::state(&self) -> ZombieState
ZombieBrain::home(&self) -> Vec3
ZombieBrain::last_seen(&self) -> Vec3 // Last seen target spot known to this zombie's senses.
ZombieBrain::stagger_for(&mut self, seconds: f32) // Staggers the zombie for at least `seconds` (a shove): no moving or attacking until it ends.
ZombieBrain::set_wander_speed(&mut self, speed: f32) // Overrides the wander speed (used by slow avenue herds).

game_zombie/src/zombie/brain/input.rs
pub struct BrainInput<'a> { position: Vec3, yaw: f32, on_floor: bool, target: Option<Vec3>, heard: &'a [Noise], flow_dir: Option<Vec3>, took_damage: Option<DamageInfo>, is_dead: bool, world: &'a PhysicsWorld, nearby_zombies: &'a [HerdZombie], corpses: &'a [Vec3], target_unreachable: bool, leg_hit: bool, player_in_safe_zone: bool, water_depth: Option<&'a dyn Fn(Vec3) -> f32> } // What the caller knows this frame. The brain reads it and returns a `BrainOutput`.
BrainInput<'a>::new(position: Vec3, yaw: f32, world: &'a PhysicsWorld) -> Self
pub enum AnimClip { Idle, Walk, Run, Attack, Hit, Die, Scream, Eat, Bang, Crawl } // Which body clip should play. The caller maps it to the animation name.
pub struct BrainOutput { velocity: Vec3, yaw: f32, state: ZombieState, attack_hit: Option<AttackHit>, anim: AnimClip, staggered: bool, scream: bool, teleport: Option<Vec3> } // What the body should do this frame.

game_zombie/src/zombie/brain/update.rs
ZombieBrain::update(&mut self, ctx: &BrainInput<'_>, dt: f32) -> BrainOutput

game_zombie/src/zombie/brain_actions.rs

game_zombie/src/zombie/brain_extras.rs
ZombieBrain::is_crawler(&self) -> bool
ZombieBrain::set_crawler(&mut self, crawler: bool)
ZombieBrain::is_screamer(&self) -> bool
ZombieBrain::set_screamer(&mut self, screamer: bool)
ZombieBrain::has_screamed(&self) -> bool
ZombieBrain::set_horde_steer(&mut self, steer: Option<Vec3>)
ZombieBrain::set_hunt_goal(&mut self, goal: Option<Vec3>) // R79: the point scent and noise lead this zombie to this frame, or None.
ZombieBrain::set_far_kinematic(&mut self, far: bool) // R81: switches far kinematic mode (skips feeler raycasts and ORCA while far).
ZombieBrain::set_player_visibility(&mut self, visibility: f32) // V10 C1: how visible the player is (0..1), scaling this zombie's notice range.
ZombieBrain::set_night_chase(&mut self, speed_mult: f32, hearing_mult: f32) // V10 W6 Z6: the night chase scales walking speed and hearing (1.0 = off).
ZombieBrain::set_ignores_safe_zone(&mut self, on: bool) // R83: allows a zombie that climbed over intact camp walls to target the player inside camp.
ZombieBrain::alert_chase(&mut self, target_pos: Vec3)
ZombieBrain::set_lure(&mut self, spot: Option<Vec3>) // R53: walk to `spot` instead of the player (None = back to the player). Set by the horse danger pass.
ZombieBrain::lure(&self) -> Option<Vec3> // R53: the point this zombie is lured to, if any.
ZombieBrain::set_scream_chance(&mut self, chance: f32)
ZombieBrain::set_eat_chance_override(&mut self, chance: Option<f32>)
ZombieBrain::set_horde(&mut self, horde: Option<Arc<Mutex<ZombieHorde>>>)
ZombieBrain::is_escaping(&self) -> bool
ZombieBrain::lose_sight_for_test(&mut self, last_seen: Vec3) // Test hook: the zombie loses sight of the player long ago, last seen at `last_seen`.
ZombieBrain::goal(&self) -> Vec3 // Test hook: where the zombie is walking to.
ZombieBrain::set_goal_for_test(&mut self, goal: Vec3) // Test hook: sets where the zombie is walking to.
ZombieBrain::force_state_for_test(&mut self, state: ZombieState) // Test hook: forces the zombie straight into a state.
ZombieBrain::walk_to_spot(&mut self, spot: Vec3) // Sends the zombie walking to `spot` (state Wander). Used by the stadium horde at night.
ZombieBrain::bang_at(&mut self, spot: Vec3) // R58: walk to spot (ignoring the player on the way), then bang there (camp wall attacks).
ZombieBrain::is_chasing(&self) -> bool // True while the zombie chases or attacks the player (V3.1: the sweep checks these for stuck ones).

game_zombie/src/zombie/brain_helpers.rs

game_zombie/src/zombie/brain_motion.rs

game_zombie/src/zombie/brain_stalker.rs
pub const REPICK_KIND: &str // The kind a stalker is swapped for when it may not spawn now (a plain day zombie).
pub fn pick_or_repick(kind: &str, allowed: bool) -> &str // Returns `kind` when it may spawn (or is not a stalker); a stalker that may not spawn becomes
pub fn stalker_wish(step: StalkerStep, dir: Vec2) -> Vec3 // The walk velocity for one stalker step. `dir` is the flat direction to walk in (toward the player).
ZombieBrain::set_stalker(&mut self, cfg: StalkerConfig) // Makes this brain a night stalker: no screams, and movement from `stalker_step`.
ZombieBrain::set_player_facing(&mut self, facing: Vec3) // The player's flat facing this frame (unit vector on the ground). Used for the stalker's view cone.

game_zombie/src/zombie/corpses.rs
pub struct ZombieCorpses { spots: Vec<(Vec3, f64)> } // Remembers recent zombie death spots for eating behaviours.
ZombieCorpses::new() -> Self
ZombieCorpses::record(&mut self, position: Vec3, time: f64) // Record a corpse position at the given game time in seconds.
ZombieCorpses::near_recent(&self, point: Vec3, radius: f32, seconds: f32, now: f64) -> bool // True when a zombie died within `radius` (flat distance) of `point` in the last `seconds`.
ZombieCorpses::clear(&mut self)
ZombieCorpses::recent_positions(&self, seconds: f32, now: f64, out: &mut Vec<Vec3>) // Fills `out` with all corpse positions recorded within `seconds` of `now`.

game_zombie/src/zombie/defs.rs
pub struct ZombieDef { max_health: f32, wander_speed: f32, chase_speed: f32, sight_range: f32, sight_fov_deg: f32, hearing_multiplier: f32, attack_range: f32, attack_damage: f32, attack_windup: f32, attack_cooldown: f32, lose_target_time: f32, xp: f32, color: String, models: Vec<String>, run_clip: Option<String>, clips: std::collections::HashMap<String, String> } // Stats for one zombie type.
pub struct ZombieBehaviourDef { gaits: Vec<String>, speed_variation_min: f32, speed_variation_max: f32, max_accel: f32, max_brake: f32, max_turn_rate: f32, crowd_radius: f32, crowd_time_horizon: f32, crowd_neighbour_range: f32, crowd_max_neighbours: usize, crowd_max_push: f32, crowd_min_spacing: f32, attack_hold_fraction: f32, attack_pull_per_metre: f32, hunt_chance_on_idle: f32, attack_ring_fraction: f32, attack_ring_zone_metres: f32, strong_hit_damage: f32, stagger_fallback_seconds: f32, leg_hit_height: f32, leg_hits_to_crawl: u32, crawler_speed: f32, crawler_radius: f32, crawler_height: f32, scream_chance: f32, scream_seconds: f32, scream_alert_radius: f32, eat_min_seconds: f32, eat_max_seconds: f32, eat_random_chance: f32, eat_near_corpse_chance: f32, corpse_spot_radius: f32, corpse_spot_seconds: f32, look_around_seconds: f32, herd_radius: f32, herd_check_seconds: f32, horde_chance: f32, horde_min: u32, horde_max: u32, horde_spacing: f32, bang_seconds: f32, stuck_seconds: f32, stuck_distance: f32, escape_seconds: f32, escape_tries_before_teleport: u32, teleport_metres: f32, blocked_memory: u32, blocked_radius: f32 } // Shared tuning numbers for zombie behaviour (the `behaviour` block of the JSON).
pub struct ZombieDefs { types: BTreeMap<String, ZombieDef>, behaviour: ZombieBehaviourDef } // The whole of `data/zombies.json`: zombie types by id, plus the shared behaviour numbers.
ZombieDefs::from_json(text: &str) -> Result<Self, serde_json::Error> // Parse the JSON text. Used by `load` and by tests that want data without a file.
ZombieDefs::load(path: &Path) -> Result<Self, Box<dyn Error>> // Read a zombies JSON file from `path`.
ZombieDefs::load_default() -> Result<Self, Box<dyn Error>> // The real game data (`data/zombies.json` in the project). Found at run time, never baked in.
ZombieDefs::get(&self, id: &str) -> Option<&ZombieDef> // The zombie type with this id ("walker", "runner"...), if it exists.
ZombieDefs::ids(&self) -> impl Iterator<Item = &str> // Every zombie type id, in alphabetical order.

game_zombie/src/zombie/grid.rs
pub struct SpatialGrid { cell_size: f32, buckets: Vec<Option<u32>>, entries: Vec<GridEntry> } // A 2D spatial hash grid with fixed buckets and entry pooling.
SpatialGrid::new(cell_size: f32, bucket_count: usize) -> Self // Creates a spatial grid with the given cell size (meters) and bucket count.
SpatialGrid::clear(&mut self) // Clears entries and resets buckets without deallocating vector capacity.
SpatialGrid::insert(&mut self, zombie: HerdZombie) // Inserts a zombie into the grid based on its XZ ground position.
SpatialGrid::query_nearby(&self, pos: Vec3, out: &mut Vec<HerdZombie>) // Queries all zombies in the 3x3 cells surrounding `pos`, writing them into `out`.

game_zombie/src/zombie/herd.rs
pub struct HerdZombie { position: Vec3, state: ZombieState, last_seen: Vec3, velocity: Vec3 } // Info about another active zombie nearby for herd decisions.
HerdZombie::new(position: Vec3, state: ZombieState, last_seen: Vec3) -> Self
HerdZombie::with_velocity(self, velocity: Vec3) -> Self // The same zombie with its walk velocity set.
HerdZombie::is_chasing(&self) -> bool // Whether this zombie is currently chasing or attacking (matches Zombie.IsChasing).
pub fn find_chasing_near(self_pos: Vec3, zombies: &[HerdZombie], radius: f32,) -> Option<HerdZombie> // The nearest other zombie within radius (flat distance) that is chasing or attacking, or None.
pub struct ZombieHorde { wander_target: Option<Vec3> } // A night group sharing a wander target (port of ZombieHorde.cs).
ZombieHorde::new() -> Self

game_zombie/src/zombie/hideouts.rs
pub fn is_under_roof(target: Vec3, world: &PhysicsWorld) -> bool // Tells whether a player/target is under a roof (inside a building) in a way zombies cannot reach directly.

game_zombie/src/zombie/mod.rs
pub mod anim_fade
pub mod attack
pub mod brain
pub mod corpses
pub mod defs
pub mod grid
pub mod herd
pub mod hideouts
pub mod senses
pub mod specials
pub mod specials_biome
pub mod stalker
pub mod smooth
pub mod state
pub mod steering
pub mod variation
pub mod water_rule

game_zombie/src/zombie/rng.rs

game_zombie/src/zombie/senses.rs
pub const CHECK_INTERVAL: f32 // Sight is checked this often, not every frame, to save ray casts.
pub const ALWAYS_SEE_RANGE: f32 // Within this flat distance the field-of-view cone is ignored: a zombie senses behind it up close.
pub const EYE_HEIGHT: f32 // The sight ray starts at the zombie's eyes and ends at the target's chest.
pub const CHEST_HEIGHT: f32
pub struct Noise { position: Vec3, radius: f32 } // A sound. Zombies within `radius * hearing_multiplier` of `position` hear it.
pub struct SenseMultipliers { sight_mult: f32, hearing_mult: f32 } // Environment multipliers applied to zombie sight range and hearing radius (e.g. weather).
SenseMultipliers::from_weather(visibility: f32, noise_mask: f32) -> Self // Builds multipliers from weather `visibility` and `noise_mask` (both `0..1`).
pub fn hears(feet: Vec3, noise: &Noise, hearing_multiplier: f32) -> bool // True when a zombie with feet at `feet` hears `noise` (3D distance, same as the Godot rule).
pub struct Senses { sight_range: f32, sight_fov_deg: f32, lose_target_time: f32, sight_mult: f32, stealth_mult: f32, hearing_mult: f32, night_hearing_mult: f32, timer: f32, can_see: bool, last_seen: Vec3, time_since_seen: f32 } // Sight and memory for one zombie. Call `update` every frame.
Senses::new(def: &ZombieDef) -> Self
Senses::can_see(&self) -> bool
Senses::last_seen(&self) -> Vec3
Senses::time_since_seen(&self) -> f32
Senses::set_multipliers(&mut self, mults: SenseMultipliers) // Sets weather/environment multipliers for sight range and hearing radius.
Senses::set_player_visibility(&mut self, visibility: f32) // V10 C1: how visible the player is (0..1). The notice range is multiplied by it,
Senses::set_night_hearing(&mut self, mult: f32) // V10 W6 Z6: the night chase hearing scale (1.0 = off).
Senses::hears(&self, feet: Vec3, noise: &Noise, hearing_multiplier: f32) -> bool // True when this zombie hears `noise`, factoring in both its base `hearing_multiplier`
Senses::memory_expired(&self) -> bool // The zombie has lost sight for longer than `lose_target_time`. It then walks to `last_seen`
Senses::notice_at(&mut self, position: Vec3) // A hit tells the zombie where its attacker is, even when sight fails.
Senses::reset(&mut self) // Forget everything. Used when a pooled zombie is handed out again.
Senses::forget_for_test(&mut self, last_seen: Vec3) // Test hook: the zombie has lost sight of the player long ago, last seen at `last_seen`.
Senses::update(&mut self, dt: f32, feet: Vec3, facing: Vec3, target: Option<Vec3>, world: &PhysicsWorld,) // `feet` is the zombie's position on the ground, `facing` the way it faces (height is ignored),

game_zombie/src/zombie/smooth.rs
pub fn steer_velocity(current: Vec3, wish: Vec3, accel: f32, brake: f32, max_turn: f32, dt: f32) -> Vec3 // Steers the flat velocity `current` toward `wish` (R78 S5). The speed ramps by at most `accel` (speeding
pub fn turn_toward(yaw: f32, target: f32, max_turn: f32, dt: f32) -> f32 // Turns `yaw` toward `target` by at most `max_turn * dt` radians (shortest way round).

game_zombie/src/zombie/specials.rs
pub enum SpecialKind { Brute, Screamer, Crawler, Frozen, Husk, Bloater, Spitter, Riot } // Special zombie archetypes that carry a [`SpecialState`].
SpecialKind::from_id(id: &str) -> Option<Self> // Returns the special kind for known special ids; walkers and runners return `None`.
pub enum SpecialPose { Normal, Windup, Charge, Stunned, Lurk, Lunge, Recover, Scream, Retreat, Spit } // Visual pose hint produced by [`SpecialState::tick`] for animation mapping.
pub struct SpecialHit { amount: f32, knockback: Vec3 } // One-frame melee/impact hit emitted when a brute charge or crawler/husk lunge connects.
pub struct SpecialCall { target: Vec3, radius: f32, max_zombies: u32 } // One-frame horde call emitted when a screamer finishes its wind-up.
pub struct SpecialSpit { target: Vec3, damage: f32, travel_seconds: f32, puddle_radius: f32, puddle_seconds: f32, player_dps: f32, zombie_dps: f32 } // One-frame acid spit emitted by a spitter: where the blob flies and what it leaves there.
pub struct SpecialDirective { velocity: Option<Vec3>, face: Option<Vec3>, pose: SpecialPose, damage: Option<SpecialHit>, call: Option<SpecialCall>, spit: Option<SpecialSpit>, stunned: bool, vulnerable: bool } // Per-frame output from [`SpecialState::tick`]. Plain `Copy`, zero allocations.
pub struct SpecialConfig { vulnerable_multiplier: f32, brute: BruteConfig, screamer: ScreamerConfig, crawler: CrawlerConfig, frozen: FrozenConfig, husk: HuskConfig, bloater: BloaterConfig, spitter: SpitterConfig, riot: RiotConfig } // Tuning numbers loaded from `data/special_zombies.json`.
pub struct BruteConfig { charge_min_range: f32, charge_max_range: f32, windup_seconds: f32, charge_seconds: f32, charge_speed: f32, turn_rate_deg: f32, hit_range: f32, hit_damage: f32, knockback_speed: f32, stun_seconds: f32, cooldown_seconds: f32 } // Tuning numbers for the brute charge behaviour.
pub struct ScreamerConfig { trigger_range: f32, windup_seconds: f32, call_radius: f32, call_max_zombies: u32, call_cooldown_seconds: f32, retreat_seconds: f32, retreat_speed: f32 } // Tuning numbers for the screamer call and retreat behaviour.
pub struct CrawlerConfig { lurk_range: f32, lunge_trigger_range: f32, lunge_speed: f32, lunge_seconds: f32, hit_range: f32, lunge_damage: f32, lunge_chance: f32, recover_seconds: f32, retry_seconds: f32 } // Tuning numbers for the crawler lurk, lunge and recovery behaviour.
pub struct SpitterConfig { min_range: f32, spit_range: f32, windup_seconds: f32, recover_seconds: f32, cooldown_seconds: f32, blob_speed: f32, blob_damage: f32, puddle_radius: f32, puddle_seconds: f32, player_dps: f32, zombie_dps: f32, speed_mult: f32, health_mult: f32 } // Tuning numbers for the spitter's ranged acid attack (`data/special_zombies.json` `spitter`).
pub struct RiotConfig { body_damage_mult: f32, head_damage_mult: f32, torso_top_m: f32, health_mult: f32, speed_mult: f32 } // Tuning numbers for the riot zombie's armoured torso (`data/special_zombies.json` `riot`).
SpecialConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses `special_zombies.json` text.
SpecialConfig::from_repo() -> Result<Self, std::io::Error> // Loads `data/special_zombies.json` from the repository root.
pub struct SpecialState { kind: SpecialKind, phase: Phase, timer: f64, cooldown: f64, dir: Vec3, hit_done: bool, burst_emitted: bool, killed: bool } // Per-zombie special behaviour state, allocated only for [`SpecialKind`] zombies.
SpecialState::new(kind: SpecialKind) -> Self // Creates a fresh state locked to `kind`.
SpecialState::kind(&self) -> SpecialKind // Returns the special archetype this state belongs to.
SpecialState::on_hit(&mut self, killed: bool) // Notifies the special state of an incoming hit; lethal hits cancel an active screamer wind-up.
SpecialState::tick(&mut self, cfg: &SpecialConfig, own: Vec3, player: Vec3, los: bool, hit_wall: bool, dt: f32, roll: f32,) -> SpecialDirective // Advances the special state machine by `dt` seconds without allocating or panicking.

game_zombie/src/zombie/specials_biome.rs
pub struct FrozenConfig { chill_on_bite: f32, speed_mult: f32, health_mult: f32 } // Tuning numbers for the frozen biome zombie (`data/special_zombies.json` `frozen`).
pub struct HuskConfig { lurk_range: f32, lunge_trigger_range: f32, lunge_speed: f32, lunge_seconds: f32, hit_range: f32, lunge_damage: f32, lunge_chance: f32, recover_seconds: f32, retry_seconds: f32, speed_mult: f32, health_mult: f32 } // Tuning numbers for the desert husk biome zombie (`data/special_zombies.json` `husk`).
HuskConfig::to_crawler_config(&self) -> CrawlerConfig // Converts husk lunge numbers into a [`CrawlerConfig`] so crawler lunge logic is reused directly.
pub struct BloaterConfig { cloud_radius: f32, cloud_seconds: f32, player_dps: f32, zombie_dps: f32, speed_mult: f32, health_mult: f32, burst_on_fire: bool } // Tuning numbers for the swamp bloater biome zombie (`data/special_zombies.json` `bloater`).
pub struct BiteEffect { chill: Option<f32> } // Extra status effects carried when a special zombie's melee bite connects.
pub struct ToxicBurst { pos: Vec3, radius: f32, seconds: f32, player_dps: f32, zombie_dps: f32 } // One-frame toxic burst emitted when a bloater dies or is hit by fire.
pub enum SpecialEvent { ToxicBurst } // Special zombie events reported outside per-frame movement directives.
pub fn bite_effect(kind: SpecialKind, cfg: &SpecialConfig) -> BiteEffect // Computes extra effects when a zombie of `kind` lands a melee bite.
SpecialState::on_attack_landed(&self, cfg: &SpecialConfig) -> BiteEffect // Returns extra effects when this zombie's melee attack lands (e.g., frozen chill).
SpecialState::on_hit_at(&mut self, cfg: &SpecialConfig, pos: Vec3, killed: bool, is_fire: bool,) -> Option<SpecialEvent> // Handles a hit at `pos`, returning any triggered [`SpecialEvent`] (such as bloater burst).
SpecialState::on_death(&mut self, cfg: &SpecialConfig, pos: Vec3) -> Option<ToxicBurst> // Handles death at `pos`, returning a [`ToxicBurst`] once if this zombie is a bloater.
pub struct ToxicCloud { pos: Vec3, radius: f32, remaining: f32, duration: f32, player_dps: f32, zombie_dps: f32 } // One active toxic cloud spawned by a bloater burst.
ToxicCloud::alpha(&self) -> f32 // Remaining lifetime fraction in `0.0..=1.0`.
ToxicCloud::contains(&self, point: Vec3) -> bool // True if `point` lies within this cloud's horizontal radius.
pub struct ToxicClouds { clouds: Vec<ToxicCloud> } // Pure list of active toxic clouds with spawn, expiry, and DPS lookup.
ToxicClouds::new() -> Self
ToxicClouds::spawn(&mut self, burst: ToxicBurst) // Spawns a new cloud from a [`ToxicBurst`] event.
ToxicClouds::update(&mut self, dt: f32) // Advances cloud lifetimes by `dt` seconds and removes expired clouds.
ToxicClouds::damage_at(&self, pos: Vec3) -> (f32, f32) // Returns `(player_dps, zombie_dps)` at `pos`, taking the highest DPS among overlapping clouds.
ToxicClouds::active(&self) -> &[ToxicCloud] // Read-only slice of active clouds for rendering.
ToxicClouds::len(&self) -> usize
ToxicClouds::is_empty(&self) -> bool
ToxicClouds::clear(&mut self)

game_zombie/src/zombie/specials_brute.rs

game_zombie/src/zombie/specials_crawler.rs

game_zombie/src/zombie/specials_riot.rs
pub fn riot_hit_multiplier(cfg: &RiotConfig, headshot: bool, height_above_feet: f32) -> f32 // Damage share of one hit on a riot zombie.

game_zombie/src/zombie/specials_screamer.rs

game_zombie/src/zombie/specials_spitter.rs

game_zombie/src/zombie/stalker.rs
pub const STALKER_ID: &str // The zombie type id of the night stalker (a name, not a number).
pub fn is_stalker(kind: &str) -> bool // True for the night stalker id.
pub struct StalkerConfig { sneak_speed: f32, rush_speed: f32, rush_range: f32, seen_cone_deg: f32, max_alive: usize } // Tuning numbers for the stalker, from the `"stalker"` block of the JSON.
StalkerConfig::from_json(text: &str) -> Result<Self, String> // Reads the `"stalker"` block from JSON text (`data/stalker.json` or `data/special_zombies.json`).
StalkerConfig::validate(&self) -> Result<(), String> // Checks the numbers are usable: positive speeds and range, cone 0..=180, 1..=10 alive.
pub struct StalkerStep { rush: bool, speed: f32 } // What the stalker does this frame.
pub fn stalker_step(cfg: &StalkerConfig, to_player_xz: Vec2, player_forward_xz: Vec2, dist: f32,) -> StalkerStep // Decides one frame of stalker movement.
pub fn may_spawn(alive: usize, max_alive: usize, is_night: bool) -> bool // True when another stalker may appear: only at night, and only while under the cap.

game_zombie/src/zombie/state.rs
pub enum ZombieState { Idle, Wander, Investigate, Chase, Attack, Dead, Scream, Eat, Bang } // Behaviour states. Every state the Godot ZombieState enum has, in the same order.
ZombieState::ignores_noise(self) -> bool // Chase, Attack, Scream and Dead ignore new noises; the others go and investigate.

game_zombie/src/zombie/steering.rs
pub const FEELER_LENGTH: f32
pub const FEELER_ANGLE_DEG: f32
pub const KNEE_HEIGHT: f32
pub const SIDESTEP_MEMORY: f32
pub const ARRIVE_DISTANCE: f32
pub const GROUND_PROBE_ABOVE: f32
pub const GROUND_PROBE_BELOW: f32
pub const BOXED_CLEARANCE: f32
pub const ESCAPE_PROBE: f32 // Length of short rays used to pick an escape direction.
pub const ESCAPE_DIRECTIONS: usize
pub const ESCAPE_BLOCKED_PENALTY: f32
pub const ANKLE_HEIGHT: f32
pub const STEP_PROBE: f32 // Step check lookahead distance and max ledge height the body cannot climb.
pub const STEP_RISE: f32
pub const STEP_RAY_TOP: f32
pub const STEP_RAY_BELOW: f32
pub const FAILED_DIRECTION_COS: f32 // Directions within ~60 degrees of the one that just failed count as blocked (cos 60 = 0.5).
pub const STEER_INTERVAL: f32
pub struct ZombieSteering { rng: Rng, target: Vec3, last_dir: Vec3, memory_timer: f32, memory_sign: f32, escape_timer: f32, escape_tries: u32, escape_dir: Vec3, stuck_timer: f32, stuck_anchor: Vec3, steer_timer: f32, blocked_spots: Vec<Vec3>, teleport_pending: Option<Vec3>, stuck_seconds: f32, stuck_distance: f32, escape_seconds: f32, escape_tries_before_teleport: u32, teleport_metres: f32, blocked_memory: usize, blocked_radius: f32 } // Feeler ray steering and stuck recovery for one zombie.
ZombieSteering::new(seed: u64, stuck_seconds: f32, stuck_distance: f32, escape_seconds: f32, escape_tries_before_teleport: u32, teleport_metres: f32, blocked_memory: usize, blocked_radius: f32,) -> Self
ZombieSteering::set_target(&mut self, position: Vec3)
ZombieSteering::reset(&mut self)
ZombieSteering::is_escaping(&self) -> bool // True while actively following an escape direction.
ZombieSteering::take_teleport(&mut self) -> Option<Vec3> // Returns and clears any teleport position requested by the stuck recovery.
ZombieSteering::follow(&mut self, pos: Vec3, speed: f32, dt: f32, world: &PhysicsWorld, water: Option<&dyn Fn(Vec3) -> f32>,) -> (Vec3, bool) // Follow toward `self.target`. Returns the flat wish velocity and whether arrived.
pub fn rotate_y(dir: Vec3, radians: f32) -> Vec3 // Rotates a 3D horizontal direction around +Y by `radians`.

game_zombie/src/zombie/variation.rs
pub fn hash_unit(seed: u64, salt: u64) -> f32 // splitmix64 step, mapped to [0, 1). One seed plus one salt gives one stable number.
pub fn speed_scale(seed: u64, min: f32, max: f32) -> f32 // Walk and chase speed multiplier for one zombie, in [min, max].
pub fn keeps_phase(clip: AnimClip) -> bool // Looping clips keep the zombie's own phase when the clip changes; one-shot clips start at 0.

game_zombie/src/zombie/water_rule.rs
pub struct ZombieWade { max_depth_m: f32, grab_reach_m: f32 } // How far zombies may wade into the lake, and how far they reach to hit.
pub fn water_step_allowed(depth_at_target_m: f32, wade: &ZombieWade) -> bool // True when a zombie may step onto a cell with this water depth (land is depth 0).
pub fn can_strike_from_water(zombie_depth_m: f32, player_dist_m: f32, wade: &ZombieWade) -> bool // True when a zombie standing at `zombie_depth_m` may hit a player `player_dist_m` away.

game_zombie/src/zombie_voices/mod.rs

game_zombie/src/zombie_voices/system.rs
pub const SCAN_INTERVAL: f32 // Interval in seconds between zombie voice scans (ZombieVoices.ScanInterval).
pub const MIN_GROAN_GAP: f32 // Minimum gap in seconds between subsequent groans for a zombie (ZombieVoices.MinGroanGap).
pub const MAX_GROAN_GAP: f32 // Maximum gap in seconds between subsequent groans for a zombie (ZombieVoices.MaxGroanGap).
pub const AUDIBLE_RANGE: f32 // Maximum distance in meters at which zombie vocalizations are audible (ZombieVoices.AudibleRange).
pub const AUDIBLE_RANGE_SQ: f32 // Squared audible distance threshold (ZombieVoices.AudibleRangeSq).
pub const MAX_VOICES: usize // Default maximum number of concurrent 3D spatial voices (AudioManager.SpatialVoices / VoicePool).
pub const GROAN_DURATION: f32 // Estimated playback duration in seconds for zombie_groan WAV.
pub const ATTACK_DURATION: f32 // Estimated playback duration in seconds for zombie_attack WAV.
pub struct ActiveVoice { sound_id: String, position: Vec3, remaining: f32 } // An actively playing voice tracked to enforce the concurrent voice cap.
pub struct ZombieVoices { rng: DotnetRandom, records: HashMap<u64, Record>, next_records: HashMap<u64, Record>, clock: f32, scan_timer: f32, max_voices: usize, active_voices: Vec<ActiveVoice> } // Periodic scanner and state machine for zombie groans and attack snarls.
ZombieVoices::new(seed: i32) -> Self // Creates a new `ZombieVoices` state machine with a given RNG seed.
ZombieVoices::with_max_voices(seed: i32, max_voices: usize) -> Self // Creates a new `ZombieVoices` state machine with a specific max voice cap.
ZombieVoices::update(&mut self, dt: f32, player: Vec3, zombies: &[VoiceZombie],) -> Vec<VoiceEvent> // Advances the voice clock and scan timer, evaluating zombies when the scan interval elapses.
ZombieVoices::clock(&self) -> f32 // Current accumulated time on the zombie voice clock.
ZombieVoices::scan_timer(&self) -> f32 // Current timer since the last scan.
ZombieVoices::active_voices(&self) -> usize // Number of actively playing voice slots tracked.
ZombieVoices::max_voices(&self) -> usize // Maximum concurrent voice cap.
ZombieVoices::set_seed(&mut self, seed: i32) // Resets the RNG with a new seed.
ZombieVoices::records_count(&self) -> usize // Number of live tracked zombie records.
ZombieVoices::has_record(&self, id: u64) -> bool // Returns whether a record exists for the given zombie id.
ZombieVoices::record_next_groan_at(&self, id: u64) -> Option<f32> // Returns the scheduled next groan time for a given zombie id, if tracked.

game_zombie/src/zombie_voices/types.rs
pub enum VoiceState { Idle, Wander, Chase, Attack, Dead } // Zombie behavior state from the perspective of the voice system.
pub struct VoiceZombie { id: u64, position: Vec3, state: VoiceState } // A snapshot of a zombie used for audio voice evaluation.
VoiceZombie::new(id: u64, position: Vec3, state: VoiceState) -> Self
pub struct VoiceEvent { sound_id: String, position: Vec3 } // An audio event emitted by the zombie voice system to be played by the audio engine.
VoiceEvent::new(sound_id: impl Into<String>, position: Vec3) -> Self
