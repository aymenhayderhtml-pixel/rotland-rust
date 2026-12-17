game_camp/src/blood_moon/config.rs
pub struct BloodHeatConfig { generator_per_sec: f32, gunshot: f32, decay_per_sec: f32, max: f32 } // Heat numbers: what running generators and gunfire at the camp add.
pub struct BloodRewardEntry { item: String, count: u32 } // One item of the dawn reward crate.
pub struct BloodMoonConfig { every_nights: i32, dusk_hour: f32, dawn_hour: f32, waves: u32, wave_size: Vec<usize>, grow_per_day: f32, max_awake: usize, special_from_wave: u32, special_share: f32, special_kinds: Vec<String>, spawn_dist_m: f32, heat: BloodHeatConfig, sky_tint: [f32; 3], sky_strength: f32, reward: Vec<BloodRewardEntry> } // Tuning loaded from `data/blood_moon.json`.
BloodMoonConfig::from_json(json: &str) -> Result<Self, serde_json::Error> // Parses Blood Moon configuration from JSON text.
BloodMoonConfig::from_repo() -> Result<Self, String> // Loads Blood Moon configuration from `data/blood_moon.json`.

game_camp/src/blood_moon/mod.rs
pub mod config
pub mod rules
pub mod runtime

game_camp/src/blood_moon/rules.rs
pub fn is_blood_moon_night(night_day: i32, every: i32) -> bool // True when `night_day` is a Blood Moon night (every `every` nights; night 0 never).
pub fn is_blood_window(hour: f32, dusk: f32, dawn: f32) -> bool // True from dusk until dawn (`dusk` > `dawn` wraps over midnight).
pub fn tint_strength(hour: f32, dusk: f32, dawn: f32) -> f32 // Red sky strength (0..1): fades in over one hour from dusk, full at night, out to dawn.
pub fn wave_size(wave: usize, day: i32, cfg: &BloodMoonConfig) -> usize // Zombies in one wave: the wave's base size grows with the days survived.
pub fn wave_specials(wave: usize, size: usize, cfg: &BloodMoonConfig) -> usize // Special zombies in one wave: later waves only, a share of the wave rounded.
pub fn spawn_now(queued: usize, awake: usize, max_awake: usize) -> usize // Zombies that may spawn now: the wave queue capped by the awake limit.
pub fn heat_zombies(heat: f32) -> usize // Extra zombies from the camp's heat (running generators, gunfire).
pub fn tint_color(base: Vec3, tint: Vec3, strength: f32) -> Vec3 // Colours `base` toward `tint` by `strength` (0..1), never brighter than `base`.

game_camp/src/blood_moon/runtime.rs
pub enum BloodMoonEvent { Dusk, Started, Ended } // Events the Blood Moon sends to the camp-night messages.
pub struct BloodMoonInput { dt: f32, day: i32, hour: f32, player_near: bool } // One tick's inputs for the Blood Moon.
pub struct BloodMoonOut { events: Vec<BloodMoonEvent> } // What one tick produced.
pub struct BloodWavePlan { wave: usize, size: usize, specials: usize } // One wave's spawn plan, already capped by the awake limit.
pub struct BloodMoonHud { text: String, danger: bool } // HUD line for the Blood Moon.
pub struct BloodMoon { cfg: BloodMoonConfig, night: Option<i32>, wave: usize, queued: usize, heat: f32, generators_running: bool, pending_shots: u32, reward: bool, dusk_warned: bool, tint: f32, hud: Option<BloodMoonHud> } // Blood Moon state kept inside `CampNights`.
BloodMoon::new(cfg: BloodMoonConfig) -> Self // Creates the Blood Moon state with the given tuning.
BloodMoon::config(&self) -> &BloodMoonConfig
BloodMoon::set_heat_inputs(&mut self, generators_running: bool, gunshots: u32) // Feeds this frame's heat sources (running generators, gunshots at the camp).
BloodMoon::active(&self) -> bool // The assault is running (the player was at the camp during a Blood Moon night).
BloodMoon::tint(&self) -> f32 // Red sky strength this frame (0 by day).
BloodMoon::hud(&self) -> Option<&BloodMoonHud> // HUD line for this frame, if any.
BloodMoon::heat(&self) -> f32 // Heat collected so far (extra zombies at the next wave).
BloodMoon::wave(&self) -> usize // Waves started tonight (1-based after the first spawn).
BloodMoon::reward_pending(&self) -> bool // The reward crate is waiting for the player.
BloodMoon::tick(&mut self, input: BloodMoonInput) -> BloodMoonOut // Advances the calendar, heat, warning and HUD by one frame.
BloodMoon::begin_wave(&mut self, day: i32, awake: usize) -> Option<BloodWavePlan> // Starts the next wave: spawns what fits under the awake cap and queues the rest.
BloodMoon::reinforce(&mut self, awake: usize) -> Option<(usize, usize)> // Spawns the next queued batch of the current wave once there is room.
BloodMoon::wave_cleared(&self) -> bool // Every zombie of the current wave has spawned.
BloodMoon::wants_next_wave(&self) -> bool // The running Blood Moon has another wave to start.

game_camp/src/bounties/board.rs
pub struct BountyBoard { position: Vec3 } // The notice board in camp (port of scripts/Bounties/BountyBoard.cs).
BountyBoard::new(position: Vec3) -> Self
BountyBoard::prompt() -> &'static str
BountyBoard::can_interact(&self) -> bool
BountyBoard::offered<'a>(&self, manager: &'a BountyManager) -> &'a [BountyDef] // Returns the bounties currently offered on the board.
BountyBoard::refresh(&self, manager: &mut BountyManager, day: i32, hour: f32) // Refreshes the board's offered bounties for the given day and hour.

game_camp/src/bounties/config.rs
pub const KILL_ZOMBIES: &str
pub const KILL_AT_NIGHT: &str
pub const CLEAR_POI: &str
pub const LOOT_CRATES: &str
pub const DELIVER_ITEMS: &str
pub const HUNT_ANIMALS: &str
pub struct BountyTemplateData { id: String, bounty_type: String, text: String, count: [i32; 2], dollars: [i32; 2], xp: [i32; 2], skill: String, zombie: Option<String>, item: Option<String>, animal: Option<String>, buildings: Vec<String> } // One bounty template loaded from data/bounties.json.
pub struct BountyConfigData { reset_hour: i32, daily_count: i32, weekly_days: i32, max_active: i32, daily: Vec<BountyTemplateData>, weekly: Vec<BountyTemplateData> } // Shape of data/bounties.json.
pub enum BountyLoadError { Io, Parse, Validation }
pub struct BountyConfig // Loader and validator for data/bounties.json.
BountyConfig::from_repo() -> Result<BountyConfigData, BountyLoadError> // Loads and validates configuration from the repo's data/bounties.json.
BountyConfig::load(path: &Path) -> Result<BountyConfigData, BountyLoadError> // Reads and validates a bounties.json file at `path`.
BountyConfig::from_json(text: &str) -> Result<BountyConfigData, BountyLoadError> // Parses bounties.json text and validates the configuration.
BountyConfig::validate(d: &BountyConfigData) -> Result<(), BountyLoadError> // Validates bounty ranges, counts, and template structures.

game_camp/src/bounties/def.rs
pub struct BountyReward { dollars: i32, xp: i32, skill: String }
pub enum BountyAcceptError { Gone, LimitReached }
pub enum BountyClaimError { NotFound, NotFinished }
pub enum BountySaveError { MissingField, InvalidValue }
pub struct BountyDef { id: String, bounty_type: String, text: String, target: i32, progress: i32, dollars: i32, xp: i32, skill: String, zombie: Option<String>, animal: Option<String>, item: Option<String>, building: Option<String>, poi_id: Option<String>, target_x: f32, target_z: f32, expires_on: i32, weekly: bool } // One bounty on the board (offered) or in hand (active).
BountyDef::is_done(&self) -> bool
BountyDef::target_xz(&self) -> Vec2
BountyDef::to_save(&self) -> serde_json::Value
BountyDef::from_save(data: &serde_json::Value) -> Result<Self, BountySaveError>

game_camp/src/bounties/manager.rs
pub struct BountyManager { seed: i32, config: BountyConfigData, offered: Vec<BountyDef>, active: Vec<BountyDef>, claimed: HashSet<String>, daily_day: i32, week: i32 } // Manages offered bounties, accepted active bounties, claimed bounties, and progress tracking.
BountyManager::new(seed: i32, config: BountyConfigData) -> Self
BountyManager::from_repo(seed: i32) -> Result<Self, BountyLoadError> // Loads the configuration from data/bounties.json and initializes the manager with `seed`.
BountyManager::seed(&self) -> i32
BountyManager::set_seed(&mut self, seed: i32)
BountyManager::config(&self) -> &BountyConfigData
BountyManager::offered(&self) -> &[BountyDef]
BountyManager::active(&self) -> &[BountyDef]
BountyManager::claimed(&self) -> &HashSet<String>
BountyManager::daily_day(&self) -> i32
BountyManager::week(&self) -> i32
BountyManager::max_active(&self) -> usize
BountyManager::refresh(&mut self, day: i32, hour: f32) // Re-rolls the daily and weekly lists when the day or week has changed, and drops expired bounties.
BountyManager::refresh_bounty_day(&mut self, bounty_day: i32) // Refresh based directly on the current bounty day.
BountyManager::on_hour_changed(&mut self, day: i32, hour: f32)
BountyManager::accept(&mut self, id: &str) -> Result<BountyDef, BountyAcceptError> // Takes an offered bounty. Returns the accepted bounty or an error.
BountyManager::take(&mut self, id: &str) -> Result<BountyDef, BountyAcceptError> // Alias for `accept`.
BountyManager::accept_with_poi(&mut self, id: &str, poi_id: Option<String>, target_x: f32, target_z: f32,) -> Result<BountyDef, BountyAcceptError> // Takes an offered bounty, optionally supplying POI details for `clear_poi`.
BountyManager::abandon(&mut self, id: &str) -> bool // Drops an active bounty. No penalty. Returns true if removed.
BountyManager::claim(&mut self, id: &str) -> Result<BountyReward, BountyClaimError> // Pays a finished bounty: returns rewards (dollars, xp, skill).
BountyManager::complete(&mut self, id: &str) -> Result<BountyReward, BountyClaimError> // Alias for `claim`.
BountyManager::add_active_for_test(&mut self, bounty: BountyDef)
BountyManager::to_save(&self) -> serde_json::Value
BountyManager::from_save(&mut self, data: &serde_json::Value) -> Result<(), BountySaveError>

game_camp/src/bounties/mod.rs

game_camp/src/bounties/progress.rs
BountyManager::on_zombie_killed(&mut self, kind: &str) -> usize // Plain call when a zombie is killed.
BountyManager::on_zombie_killed_night(&mut self, kind: &str, is_night: bool) -> usize // Plain call when a zombie is killed with night indicator.
BountyManager::on_zombie_killed_opt(&mut self, kind: Option<&str>, is_night: bool) -> usize // Plain call for zombie kills with optional kind filter and night status.
BountyManager::on_item_delivered(&mut self, item_id: &str, count: i32) -> usize // Plain call when items are delivered or acquired.
BountyManager::sync_bag_progress(&mut self, count: &dyn Fn(&str) -> u32) -> usize // Sets every active deliver bounty to what the bag holds (capped at its target).
BountyManager::on_animal_killed(&mut self, species: &str) -> usize // Plain call when a wild animal is killed.
BountyManager::on_crate_looted(&mut self) -> usize // Plain call when a loot crate is searched.
BountyManager::on_poi_cleared(&mut self, poi_id: &str) -> usize // Plain call when a specific POI site is cleared of zombies.

game_camp/src/bounties/roller.rs
pub struct BountyRoller // Pure rules for the board: which bounty day it is, and what the daily and weekly lists hold.
BountyRoller::bounty_day(day: i32, hour: f32, cfg: &BountyConfigData) -> i32 // The bounty day in force: a new one starts at the reset hour, so 02:00 still belongs to yesterday.
BountyRoller::week_of(bounty_day: i32, cfg: &BountyConfigData) -> i32
BountyRoller::week_end(week: i32, cfg: &BountyConfigData) -> i32 // The last bounty day of a week. Weekly bounties are lost after it.
BountyRoller::roll_daily(seed: i32, bounty_day: i32, cfg: &BountyConfigData) -> Vec<BountyDef> // Deterministically rolls the daily bounties offered for `bounty_day`.
BountyRoller::roll_weekly(seed: i32, week: i32, cfg: &BountyConfigData) -> BountyDef // Deterministically rolls the weekly bounty offered for `week`.

game_camp/src/bounties/save.rs
pub fn to_save_bounty(bounty: &BountyDef) -> serde_json::Value // Serializes a BountyDef into a Godot save dictionary format.
pub fn from_save_bounty(data: &serde_json::Value) -> Result<BountyDef, BountySaveError> // Deserializes a BountyDef from a Godot save dictionary format.
pub fn to_save_manager(manager: &BountyManager) -> serde_json::Value // Serializes BountyManager state into Godot save dictionary format.
pub fn from_save_manager(manager: &mut BountyManager, data: &serde_json::Value,) -> Result<(), BountySaveError> // Deserializes BountyManager state from Godot save dictionary format.

game_camp/src/bounties/turn_in.rs
pub fn turn_in_deliver(bounty: &BountyDef, bag: &mut Inventory, item_name: &str) -> Result<(), String> // Checks a deliver bounty is finished and takes its items out of the bag.

game_camp/src/building/breach/boards.rs
pub fn max_hp(def_hp: f32, boards: u32, cfg: &BreachConfig) -> f32 // Largest health a part can have: its build health plus `board_hp` for each board (boards capped).
pub enum BreachError { NotAllowed, DoorOpen, Full, NeedWood, NothingToRepair } // Why a boarding or repair step did not happen.
pub struct BoardOutcome { wood_used: u32, boards: u32 } // Result of boarding up one layer.
pub struct RepairOutcome { wood_used: u32, hp_restored: f32 } // Result of a repair with wood.
pub fn board_up(base: &mut BaseState, build: &BuildConfig, cfg: &BreachConfig, part_id: u32, wood: u32,) -> Result<BoardOutcome, BreachError> // Adds one board to a window or door, if the bag has `board_wood` wood. Each board adds
pub fn remove_board(base: &mut BaseState, build: &BuildConfig, cfg: &BreachConfig, part_id: u32) -> Option<u32> // Takes the top board off a part and returns the wood it gives back (`board_wood`), or `None`
pub fn repair_with_wood(base: &mut BaseState, build: &BuildConfig, cfg: &BreachConfig, part_id: u32, wood: u32,) -> Result<RepairOutcome, BreachError> // Repairs a breakable part (window, door, barricade) with wood: `repair_hp_per_wood` per wood,

game_camp/src/building/breach/config.rs
pub struct BoardVisual { board_base_y: f32, board_step_y: f32, board_length_m: f32, board_thickness_m: f32, board_height_m: f32, plank_size: [f32; 3], crack_tilt: f32, bent_tilt: f32 } // How boards and planks are drawn (`data/breaching.json` "visual"): sizes are metres.
pub struct BreachConfig { push_bonus_per_extra: f32, max_pushers: u32, push_bonus_cap: f32, kind_damage_mult: HashMap<String, f32>, boardable: Vec<String>, cracked_below: f32, bent_below: f32, board_hp: f32, max_boards: u32, board_wood: u32, board_seconds: f32, repair_hp_per_wood: f32, reach_m: f32, facing_dot: f32, part_names: HashMap<String, String>, visual: BoardVisual, messages: HashMap<String, String>, prompts: HashMap<String, String> } // Settings for group pushing, boards and repair on base doors, windows and barricades.
BreachConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses breaching settings from JSON text.
BreachConfig::from_repo() -> Result<Self, std::io::Error> // Loads `data/breaching.json` from the repository root via `paths::repo_path`.
BreachConfig::kind_mult(&self, part_id: &str) -> Option<f32> // Incoming damage multiplier for a breakable part id, or `None` when the part does not
BreachConfig::is_boardable(&self, part_id: &str) -> bool // True when the player can board this part up from inside.
BreachConfig::part_name<'a>(&'a self, part_id: &'a str) -> &'a str // Plain name for a part in prompts; falls back to the part id.
BreachConfig::text(&self, key: &str) -> &str // Text for a prompt or message key; an empty string when the key is missing from the data.
BreachConfig::broken_message(&self, part_id: &str) -> String // Toast text for a part that broke; a generic line when the data has none.
pub fn fill(template: &str, pairs: &[(&str, String)]) -> String // Fills `{name}` placeholders in a template. Unknown placeholders stay as written.

game_camp/src/building/breach/crowd.rs
pub fn push_multiplier(pushers: u32, cfg: &BreachConfig) -> f32 // Damage multiplier for `pushers` zombies on one part. One pusher gives `1.0`; each extra pusher
pub fn hit_amount(base: f32, kind_mult: f32, pushers: u32, cfg: &BreachConfig) -> f32 // Damage of one hit on a part: `base` (the zombie's hit) times the part's kind multiplier times
pub fn count_pushers(targets: &[Option<u32>], out: &mut HashMap<u32, u32>) // Counts how many attackers push on each part. `targets` holds the part each attacker is hitting.

game_camp/src/building/breach/job.rs
pub struct BoardingJob { part_id: u32, elapsed: f32, total: f32 } // One boarding in progress on a part.
BoardingJob::start(part_id: u32, total: f32) -> Self // A job on `part_id` that takes `total` seconds.
BoardingJob::advance(&mut self, dt: f32) -> bool // Adds `dt` seconds. True once the job is done.
BoardingJob::percent(&self) -> u32 // Progress from 0 to 100, for the prompt.

game_camp/src/building/breach/mod.rs
pub mod boards
pub mod config
pub mod crowd
pub mod job
pub mod states

game_camp/src/building/breach/states.rs
pub enum DamageState { Intact, Cracked, Bent, Broken } // How damaged a part looks. `Broken` parts are removed from the base, so it is only a limit.
pub fn damage_state(hp: f32, max: f32, cfg: &BreachConfig) -> DamageState // Damage state for `hp` out of `max` health, using the cut-offs in `breaching.json`.

game_camp/src/building/def.rs
pub enum SnapTarget { Cell, Edge } // Snap target of a build part: either placed in a cell or along a cell edge.
pub struct BuildPartDef { id: String, name: String, snap: SnapTarget, footprint: Vec<[i32; 2]>, height: f32, hp: f32, cost: HashMap<String, u32>, blocks_zombies: bool, is_door: bool, is_floor: bool, is_roof: bool } // Definition of one placeable building part from data/build_parts.json.
pub struct BuildConfig { grid_size: f32, floor_height: f32, max_floors: u32, max_slope: f32, only_near_camp: bool, camp_radius: f32, camp_pos: [f32; 2], refund_share: f32, parts: HashMap<String, BuildPartDef>, tiers: TiersConfig } // Overall building configuration from data/build_parts.json.
BuildConfig::get(&self, part_id: &str) -> Option<&BuildPartDef> // Gets a building part definition by its ID.
BuildConfig::camp_pos_vec2(&self) -> Vec2 // Camp position as a 2D vector (X, Z).
BuildConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> // Loads configuration from a JSON file.
BuildConfig::from_json(json: &str) -> Result<Self, serde_json::Error> // Parses configuration from a JSON string.
BuildConfig::load_default() -> Result<Self, std::io::Error> // Loads the default build_parts.json using paths::repo_path.

game_camp/src/building/mod.rs
pub mod breach
pub mod siege

game_camp/src/building/plan.rs
pub enum Invalid { UnknownPart, OverlappingPart, NeedsFloorBelow, SlopeTooSteep, Blocked, TooFarFromCamp, MaxFloorsExceeded } // Reasons why a part placement is invalid.
pub struct Placement { part: String, cell: IVec2, floor: u32, rot: u8, position: Vec3, yaw: f32, hp: f32, cost: HashMap<String, u32> } // Successful placement plan output.
Placement::world_transform(&self) -> (Vec3, f32) // World position and yaw transform.
pub fn rot_to_yaw(rot: u8) -> f32 // Converts a 90-degree rotation index (0..4) into Godot yaw angle in radians.
pub fn neighbor_cell(cell: IVec2, rot: u8) -> IVec2 // Returns the neighbor cell reached across the edge specified by rot.
pub struct CanonicalEdge { floor: u32, cell_a: IVec2, cell_b: IVec2 } // Canonical undirected edge key connecting two adjacent cells at a floor.
pub fn canonical_edge(floor: u32, cell: IVec2, rot: u8) -> CanonicalEdge // Returns the canonical undirected edge between `cell` and its neighbor via `rot`.
pub struct BuildPlan // Planner for placement validation.
BuildPlan::check(state: &BaseState, cfg: &BuildConfig, part: &str, cell: IVec2, floor: u32, rot: u8, ground: impl Fn(f32, f32) -> f32, blocked: impl Fn(Vec2, Vec2) -> bool,) -> Result<Placement, Invalid> // Checks if a part can be placed at the given grid cell, floor, and rotation.

game_camp/src/building/siege.rs

game_camp/src/building/siege/config.rs
pub struct SiegeConfig { active_range: f32, reach: f32, hit_interval: f32, door_multiplier: f32, alert_seconds: f32, max_attackers: usize, damage: HashMap<String, f32>, default_damage: f32 } // Configuration for zombie attacks on player-built base parts, loaded from `data/siege.json`.
SiegeConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a siege configuration from JSON text.
SiegeConfig::from_repo() -> Result<Self, std::io::Error> // Loads `data/siege.json` from the repository root via `paths::repo_path`.
SiegeConfig::damage_for(&self, kind: &str) -> f32 // Returns the base hit damage for a zombie type, falling back to `default_damage`.

game_camp/src/building/siege/system.rs
pub struct SiegeAttacker<'a> { id: u32, kind: &'a str, position: Vec3, chasing: bool } // Snapshot of a single zombie that may attack the player's base during a tick.
pub enum SiegeEvent { Hit, Broken, Collapsed } // Event emitted during a base-siege simulation tick.
pub struct SiegeFrame { events: Vec<SiegeEvent>, geometry_changed: bool, broken_parts: Vec<String> } // Result of one [`SiegeSystem::tick`] call.
pub struct SiegeSystem { cfg: SiegeConfig, timers: HashMap<u32, (f32, u64)>, candidates: Vec<(usize, f32)>, alert_remaining: f32, tick_stamp: u64, breach: BreachConfig, targets: Vec<Option<u32>>, pushers: HashMap<u32, u32> } // Tracks per-zombie hit cadence and the player's base-under-attack alert timer.
SiegeSystem::new(cfg: SiegeConfig) -> Self // Creates a new siege simulation system with the given configuration.
SiegeSystem::with_breach(mut self, breach: BreachConfig) -> Self // Turns on R84 group pushing and kind multipliers (from `data/breaching.json`).
SiegeSystem::tick(&mut self, base: &mut BaseState, build: &BuildConfig, attackers: &[SiegeAttacker<'_>], player: Vec3, dt: f32,) -> SiegeFrame // Advances base-siege timers, applies hits to blocking parts, and returns frame events.
SiegeSystem::alert_fraction(&self) -> f32 // Alert fade factor: `1.0` immediately after a hit, fading linearly to `0.0`.
SiegeSystem::clear(&mut self) // Resets all per-attacker timers and clears the alert (call on player death or save load).

game_camp/src/building/siege/system/helpers.rs

game_camp/src/building/siege/targeting.rs

game_camp/src/building/state.rs
pub fn is_edge_part(part_name: &str) -> bool // Helper to identify edge-placed parts (walls, doors, windows, half walls).
pub struct PlacedPart { id: u32, part: String, cell: IVec2, floor: u32, rot: u8, hp: f32, door_open: bool, position: Vec3, yaw: f32, boards: u32, tier: String } // One placed building part instance.
PlacedPart::tier_id(&self) -> &str // Material tier id; an empty value from an old save means the first tier.
PlacedPart::max_hp(&self, build: &BuildConfig) -> f32 // Maximum health of this part at its tier (board bonuses are added by the breach code).
pub struct BaseState { next_id: u32, parts: Vec<PlacedPart> } // Serialized state of player-built base parts.
BaseState::len(&self) -> usize // Number of placed parts in the base.
BaseState::is_empty(&self) -> bool // True if no parts have been placed.
BaseState::get(&self, part_id: u32) -> Option<&PlacedPart> // Look up a placed part by ID.
BaseState::get_mut(&mut self, part_id: u32) -> Option<&mut PlacedPart> // Look up a mutable placed part by ID.
BaseState::place(&mut self, placement: Placement) -> u32 // Places a checked placement into the state and assigns it a unique ID.
BaseState::place_part(&mut self, mut part: PlacedPart) -> u32 // Directly inserts a PlacedPart, updating next_id if needed.
BaseState::remove(&mut self, cfg: &BuildConfig, part_id: u32) -> Option<HashMap<String, u32>> // Removes a placed part by ID, returns refunded materials, and collapses unsupported parts.
BaseState::remove_simple(&mut self, part_id: u32) -> bool // Removes a part without refund calculation, collapsing unsupported parts.
BaseState::damage(&mut self, part_id: u32, amount: f32) -> bool // Inflicts damage on a placed part. Destroys it if HP reaches 0 and collapses unsupported parts.
BaseState::repair(&mut self, cfg: &BuildConfig, part_id: u32) -> bool // Repairs a placed part back to its maximum HP (at its material tier).
BaseState::repair_amount(&mut self, cfg: &BuildConfig, part_id: u32, amount: f32) -> bool // Repairs a placed part by a specific amount, capped at its maximum HP.
BaseState::toggle_door(&mut self, part_id: u32) -> bool // Toggles door open/closed state. Returns the new open state, or false if not found.
BaseState::is_door_open(&self, part_id: u32) -> bool // Checks if a door is currently open.
BaseState::parts_in_radius(&self, p: Vec3, r: f32) -> Vec<&PlacedPart> // Finds all placed parts within a given 3D radius.
BaseState::parts_in_radius_ids(&self, p: Vec3, r: f32) -> Vec<u32> // Finds all placed part IDs within a given 3D radius.
BaseState::raycast_part(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<u32> // Finds the placed part nearest to a ray from `origin` along direction `dir` within `max_dist`.
BaseState::world_transform(&self, part: &PlacedPart) -> (Vec3, f32) // Returns the world transform (position, yaw) for drawing and colliders.
BaseState::world_transform_id(&self, part_id: u32) -> Option<(Vec3, f32)> // Returns the world transform (position, yaw) for a part ID.
BaseState::has_floor_at(&self, cell: IVec2, floor: u32) -> bool // Checks whether a floor exists at the given cell and floor index.
BaseState::has_roof_at(&self, cell: IVec2, floor: u32) -> bool // Checks whether a roof exists at the given cell and floor index.
BaseState::has_object_at(&self, cell: IVec2, floor: u32) -> bool // Checks whether an object (furniture/non-floor/non-roof/non-edge) exists at cell and floor.
BaseState::has_edge_part_at(&self, floor: u32, cell: IVec2, rot: u8) -> bool // Checks whether an edge part exists along the canonical edge of (floor, cell, rot).
BaseState::is_supported(&self, part: &PlacedPart) -> bool // Checks whether a placed part currently has valid structural support.
BaseState::collapse_unsupported(&mut self) -> Vec<u32> // Iteratively destroys all placed parts that have lost their support.
BaseState::blocks_zombies(&self, cfg: &BuildConfig, part_id: u32) -> bool // Checks whether a placed part blocks zombie movement. Open doors do not block.

game_camp/src/building/tier.rs
pub const DEFAULT_TIER: &str // Tier of every new part, and of parts from saves made before tiers existed.
pub struct TierDef { name: String, hp_mult: f32, upgrade_cost: HashMap<String, u32> } // One tier from `data/building_tiers.json`:
pub struct TiersConfig { order: Vec<String>, tiers: HashMap<String, TierDef> } // All building tiers and their strength order, from `data/building_tiers.json`.
TiersConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses the tiers from JSON text.
TiersConfig::from_repo() -> Result<Self, std::io::Error> // Loads `data/building_tiers.json` from the repository root via `paths::repo_path`.
TiersConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> // Loads tiers from a JSON file.
TiersConfig::tier(&self, tier_id: &str) -> Option<&TierDef> // Definition of one tier.
TiersConfig::name<'a>(&'a self, tier_id: &'a str) -> &'a str // Display name of a tier; the id itself when the data has none.
TiersConfig::hp_mult(&self, tier_id: &str) -> f32 // HP multiplier of a tier; 1.0 (the base HP) for an unknown tier.
TiersConfig::max_hp(&self, def_hp: f32, tier_id: &str) -> f32 // Maximum HP of a part at a tier.
TiersConfig::next(&self, tier_id: &str) -> Option<&str> // The next stronger tier, or `None` at the top (or for a tier the data no longer has).
pub enum UpgradeError { NotAllowed, MaxTier, NeedMaterials } // Why an upgrade did not happen.
pub struct UpgradeOutcome { tier: String, cost: HashMap<String, u32>, max_hp: f32 } // Result of one successful upgrade.
pub fn upgrade_part(base: &mut BaseState, build: &BuildConfig, part_id: u32, bag: &mut Inventory,) -> Result<UpgradeOutcome, UpgradeError> // Upgrades one placed part to the next tier when the bag has the materials.

game_camp/src/camp/chat.rs
pub struct CampChatBubble { text: String, total: f32, fade: f32, left: f32 } // Speech bubble state for a speaking resident (Godot: CampChatBubble.cs).
CampChatBubble::new() -> Self
CampChatBubble::say(&mut self, line: impl Into<String>, seconds: f32, fade_seconds: f32) // Shows a line for the given seconds, with the fade taken from the end of that time.
CampChatBubble::tick(&mut self, dt: f32) // Counts the line down.
CampChatBubble::is_saying(&self) -> bool // True while a line is still active.
CampChatBubble::alpha(&self) -> f32 // Opacity calculation matching Godot fade.
CampChatBubble::text(&self) -> Option<&str> // Active text line if still displaying.
pub struct CampChat { id: usize, a_index: usize, b_index: usize, timer: f32, swap: f32, wait: f32, started: bool, talker: Option<usize>, lines_spoken: u32 } // Two residents conversing (Godot: CampChat.cs).
CampChat::new(id: usize, a_index: usize, b_index: usize, timer: f32) -> Self
CampChat::tick(&mut self, dt: f32, residents: &mut [CampResident], data: &CampLifeData, rng: &mut DotnetRandom,) -> bool // Advances the talk. Returns true when the chat is over and the planner should end it.

game_camp/src/camp/config.rs
pub struct CampLifeData { resident_count: usize, walk_speed: f32, idle_min_seconds: f32, idle_max_seconds: f32, chat_min_seconds: f32, chat_max_seconds: f32, chat_swap_min_seconds: f32, chat_swap_max_seconds: f32, chat_range: f32, chat_half_gap: f32, bubble_seconds: f32, bubble_fade_seconds: f32, bubble_range: f32, greet_range: f32, greet_seconds: f32, far_range: f32, fire_hour_from: f32, fire_hour_to: f32, fire_seats: usize, seat_radius: f32, day_sit_chance: f32, day_chat_chance: f32, day_work_chance: f32, fire_seconds: [f32; 2], work_seconds: [f32; 2], wander_points: Vec<[f32; 2]>, bed_points: Vec<[f32; 2]>, chop_stand: [f32; 2], chop_face: [f32; 2], carry_spots: Vec<[f32; 2]>, chat_lines: Vec<String> } // Shape of data/camp_life.json (Godot: CampLifeData.cs).
CampLifeData::validate(&self) -> Result<(), String> // Validates that points fall inside the safe zone and numbers are in range.
pub struct CampLifeConfig // Loads and validates data/camp_life.json (Godot: CampLifeConfig.cs).
CampLifeConfig::load_from_file(path: impl AsRef<Path>) -> Result<CampLifeData, std::io::Error>
CampLifeConfig::load_default() -> Result<CampLifeData, String> // Loads the real data/camp_life.json via paths::repo_path.
CampLifeConfig::from_json(json: &str) -> Result<CampLifeData, serde_json::Error>

game_camp/src/camp/director.rs
pub struct CampLifeDirector { site: SettlementSite, data: CampLifeData, planner: CampPlanner, rng: DotnetRandom, residents: Vec<CampResident>, fixed_npcs: Vec<SettlementNpc>, guards: Vec<SettlementGuard>, chats: Vec<CampChat>, jobs: CampJobsState, morale: crate::morale::CampMorale, morale_cfg: Option<crate::morale::MoraleConfig>, morale_day: i32, morale_attacked: bool, manual_only: bool, day: i32, last_hour: f32 } // Runs the camp's living residents, marker NPCs, and guards (Godot: CampLifeDirector.cs).
CampLifeDirector::new(site: SettlementSite, data: CampLifeData, cfg: &SettlementConfigData) -> Self
CampLifeDirector::from_data_dir(site: SettlementSite, data_dir: impl AsRef<Path>) -> Result<Self, String> // Loads configs from data/ directory and creates the director.
CampLifeDirector::residents(&self) -> &[CampResident]
CampLifeDirector::fixed_npcs(&self) -> &[SettlementNpc]
CampLifeDirector::guards(&self) -> &[SettlementGuard]
CampLifeDirector::chats(&self) -> &[CampChat]
CampLifeDirector::count_in(&self, state: CampState) -> usize // Number of residents currently in the given state.
CampLifeDirector::simulate(&mut self, seconds: f32, step: f32, game_hour: f32) // Simulates camp life for a given duration in seconds with fixed step.
CampLifeDirector::update(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>) -> Vec<ResidentOutput> // Ticks the camp and returns the render state of all residents for this frame.
CampLifeDirector::update_with_nav(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>, nav: Option<&dyn game_core::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) -> Vec<ResidentOutput> // Ticks the camp with optional navmesh pathing for blocked residents.
CampLifeDirector::active_nav_paths(&self, out: &mut Vec<Vec<Vec3>>) // Collects active navmesh polylines of detouring camp residents for F1 display.
CampLifeDirector::tick(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>) // Advances camp residents, chats, and guards by dt seconds.
CampLifeDirector::tick_with_nav(&mut self, dt: f32, game_hour: f32, player_pos: Option<Vec3>, nav: Option<&dyn game_core::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) // Advances camp residents, chats, and guards with optional navmesh pathing.
CampLifeDirector::resident_outputs(&self, player_pos: Option<Vec3>) -> Vec<ResidentOutput> // Produces frame output for each resident so Claude can draw them with the humanoid animator.
CampLifeDirector::nearest_interactable(&self, player_pos: Vec3, facing: Vec3) -> Option<(String, String, String)> // Finds the nearest interactable NPC or board in front of the player (Godot: Range = 2.5m, HalfCone = 35°).
CampLifeDirector::set_guard_level(&mut self, guards_level: u8, layout: &CampLayoutConfigData, cfg: &SettlementConfigData, wood_y: f32, metal_y: f32,) -> bool // Sets the guard towers for a guard level: one tower guard per tower of that level.

game_camp/src/camp/guard.rs
pub struct SettlementGuard { id: String, post: Vec3, yaw: f32, patrol_points: Vec<Vec3>, patrol_index: usize, alert: bool, target_pos: Option<Vec3>, scan_timer: f32, fire_timer: f32, shots_fired: u32, animation: String, sight_interval: f32, fire_interval: f32, range: f32, damage: f32, miss_chance: f32, eye_height: f32 } // Settlement guard behavior and combat state (Godot: SettlementGuard.cs).
SettlementGuard::new(id: impl Into<String>, post: Vec3, yaw: f32, cfg: &SettlementConfigData,) -> Self
SettlementGuard::eye_position(&self) -> Vec3 // Eye point, measured from feet plus eye height.
SettlementGuard::update(&mut self, dt: f32, zombies: &[Vec3], rng: &mut DotnetRandom,) -> Option<DamageInfo> // Updates guard timers, targets nearest zombie within range, and fires.

game_camp/src/camp/guard_posts.rs
pub const TOWER_GUARD_PREFIX: &str // Id prefix of the guards that stand on the guard towers (ground guards keep `npc_guard_1/2`).
pub fn tower_indices_for_level(layout: &CampLayoutConfigData, guards_level: u8) -> Vec<usize> // Corner indices that hold a guard tower at this guard level (level 0 has none).
pub fn tower_guard_positions(site: &SettlementSite, layout: &CampLayoutConfigData, guards_level: u8, wood_y: f32, metal_y: f32,) -> Vec<(Vec3, f32)> // Position (feet) and yaw of each tower guard at this guard level.
pub fn is_tower_guard_id(id: &str) -> bool // True when an NPC id belongs to a guard tower.

game_camp/src/camp/math.rs
pub struct CampMath // Pure math and hashing helpers for settlement and camp rules.
CampMath::yaw_toward(from: Vec3, to: Vec3) -> f32 // The Y rotation that turns a body with forward -Z to face the target.
CampMath::flat(a: Vec3, b: Vec3) -> f32 // Distance on the ground (X and Z only).
CampMath::range(rng: &mut DotnetRandom, min: f32, max: f32) -> f32 // A random number in [min, max] from the camp's seeded generator.
CampMath::hash(text: &str, salt: u32) -> u32 // A stable 32-bit number from a text seed (FNV-1a), so the camp is the same on every run.
CampMath::unit(h: u32) -> f32 // A number in [0, 1) from the low 24 bits (Godot: SettlementNpc.cs Unit).

game_camp/src/camp/mod.rs
pub mod guard_posts

game_camp/src/camp/npc.rs
pub fn prompt_for_role(role: &str) -> String // Returns the default interaction prompt string for an NPC or settlement fixture.
pub struct SettlementNpc { id: String, role: String, model_id: String, seed: String, position: Vec3, yaw: f32, is_resident: bool, talkable: bool, prompt: String, idle_phase: f32, tempo_scale: f32, animation: String } // A settlement survivor, merchant or guard (Godot: SettlementNpc.cs).
SettlementNpc::new(role: impl Into<String>, model_id: impl Into<String>, seed: impl Into<String>, position: Vec3, yaw: f32, resident: bool,) -> Self
SettlementNpc::can_interact(&self) -> bool
SettlementNpc::prompt(&self) -> &str
SettlementNpc::tower_guard(id: String, position: Vec3, yaw: f32, model_id: String) -> Self // A guard standing on a guard tower (same fields as the ground guards).
SettlementNpc::default_settlement_npcs(site: &SettlementSite, cfg: &SettlementConfigData) -> Vec<Self> // Default settlement marker layout from settlement.glb.

game_camp/src/camp/planner.rs
pub struct CampPlanner { site_center: Vec3, site_yaw: f32, wander_points: Vec<Vec3>, bed_points: Vec<Vec3>, carry_spots: Vec<Vec3>, chop_stand: Vec3, chop_face: Vec3, seats: Vec<Vec3>, seat_owners: Vec<Option<usize>>, bed_count: usize, next_chat_id: usize } // Chooses what an idle resident does next, from the clock and the dice (Godot: CampPlanner.cs).
CampPlanner::new(site: &SettlementSite, data: &CampLifeData) -> Self
CampPlanner::world_point(&self, p: [f32
CampPlanner::is_bedtime(&self, resident_idx: usize) -> bool
CampPlanner::plan(&mut self, r_idx: usize, residents: &mut [CampResident], chats: &mut Vec<CampChat>, clock: CampClock, data: &CampLifeData, rng: &mut DotnetRandom,) // Picks the next activity for an idle resident (Godot: CampPlanner.cs Plan).
CampPlanner::arrive(&mut self, r_idx: usize, residents: &mut [CampResident], data: &CampLifeData, rng: &mut DotnetRandom) // A walk ended: start what the walk was for (Godot: CampPlanner.cs Arrive).
CampPlanner::timer_done(&mut self, r_idx: usize, residents: &mut [CampResident], chats: &mut Vec<CampChat>, clock: CampClock, data: &CampLifeData, rng: &mut DotnetRandom,) // A timed state ran out (Godot: CampPlanner.cs TimerDone).
CampPlanner::end_chat(&mut self, chat: &CampChat, residents: &mut [CampResident], data: &CampLifeData, rng: &mut DotnetRandom)
CampPlanner::wake_up(&mut self, r_idx: usize, residents: &mut [CampResident], data: &CampLifeData, rng: &mut DotnetRandom)
CampPlanner::start_idle(&mut self, r_idx: usize, residents: &mut [CampResident], data: &CampLifeData, rng: &mut DotnetRandom)
CampPlanner::free_seat(&mut self, r_idx: usize, residents: &mut [CampResident])

game_camp/src/camp/resident.rs
pub struct ResidentOutput { id: String, role: String, model_name: String, position: Vec3, yaw: f32, animation: String, chat_line: Option<String>, visible: bool } // Per-frame visual output for drawing a resident via humanoid animator.
pub struct CampResident { index: usize, id: String, role: String, model_name: String, position: Vec3, yaw: f32, state: CampState, next: CampNext, goal: Vec3, timer: f32, job: CampJob, work_left: f32, carry_spot: usize, seat: Option<usize>, chat_id: Option<usize>, last_greet_day: i32, greets: u32, greet_target: Vec3, greet_left: f32, walk_speed: f32, tempo_scale: f32, animation: String, aim_pose: Option<String>, bubble: CampChatBubble, visible: bool, nav_path: game_core::nav::NavPathFollower, work_mult: f32 } // One camp resident's own state (Godot: CampResident.cs).
CampResident::new(index: usize, id: impl Into<String>, role: impl Into<String>, model_name: impl Into<String>, position: Vec3, yaw: f32, walk_speed: f32, tempo_scale: f32,) -> Self
CampResident::can_interact(&self) -> bool
CampResident::is_greeting(&self) -> bool
CampResident::walk(&mut self, goal: Vec3, next: CampNext, pose: Option<String>) // Starts a walk to a goal on the ground.
CampResident::stand(&mut self, state: CampState, seconds: f32, pose: Option<String>, face: Option<Vec3>,) // Stands still for the given seconds.
CampResident::sit_at_fire(&mut self, fire: Vec3, seconds: f32) // Sits on the ground facing the fire.
CampResident::hide(&mut self) // Hides the body (a resident in bed).
CampResident::show(&mut self) // Shows the body again in the morning.
CampResident::greet(&mut self, player_pos: Vec3, seconds: f32) // Waves once and turns to the player for a short time.
CampResident::set_chat_pose(&mut self, talker: bool) // Talker or listener pose for a chat.
CampResident::leave_fire(&mut self) // Ends a fire sit.
CampResident::say(&mut self, line: impl Into<String>, seconds: f32, fade_seconds: f32) // Speaks a line with speech bubble.
CampResident::update(&mut self, dt: f32) -> CampEvent // Advances resident by dt seconds and reports what finished.
CampResident::update_with_nav(&mut self, dt: f32, nav: Option<&dyn game_core::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) -> CampEvent // Advances resident with optional navmesh pathing when their goal line is blocked.
CampResident::face_world(&mut self, target: Vec3) // Turns the body to face a world point (yaw only).
CampResident::render_output(&self, player_near: bool) -> ResidentOutput // Produces the render state for drawing this frame.

game_camp/src/camp/types.rs
pub enum CampState { Idle, Walk, Fire, Work, Chat, Hidden } // What a camp resident is doing right now (Godot: CampState.cs).
pub enum CampJob { None, Woodcutter, Carrier } // A resident's daytime job (Godot: CampJob.cs).
pub enum CampEvent { None, Arrived, TimerDone } // What a resident's own update reports back to the director (Godot: CampEvent.cs).
pub enum CampNext { Idle, Fire, Work, Chat, Hide } // What a resident does when a walk ends (Godot: CampNext.cs).
pub struct CampClock { hour: f32, night: bool, fire_hours: bool, day: i32 } // The time of day as the camp rules read it (Godot: CampClock.cs).
CampClock::new(hour: f32, night: bool, fire_hours: bool, day: i32) -> Self
CampClock::from_hour(hour: f32, night: bool, day: i32, fire_from: f32, fire_to: f32) -> Self // Hours when people gather at the fire (19:00 to 06:00), from data/camp_life.json.

game_camp/src/camp/watcher.rs
pub struct SettlementWatcher { visited: HashSet<String>, respawn_id: Option<String>, current_settlement: Option<String> } // Watches player against safe zones and records visited settlements (Godot: SettlementWatcher.cs).
SettlementWatcher::new() -> Self
SettlementWatcher::save_id(&self) -> &'static str
SettlementWatcher::visited(&self) -> &HashSet<String>
SettlementWatcher::is_visited(&self, id: &str) -> bool
SettlementWatcher::respawn_id(&self) -> Option<&str>
SettlementWatcher::current(&self) -> Option<&str>
SettlementWatcher::mark_visited(&mut self, id: impl Into<String>)
SettlementWatcher::set_respawn(&mut self, id: Option<String>)
SettlementWatcher::update(&mut self, player_pos: Vec3, sites: &[SettlementSite], cfg: &SettlementConfigData,) -> Option<bool> // Godot: SettlementWatcher.cs _PhysicsProcess
SettlementWatcher::try_respawn_point(&self, sites: &[SettlementSite], cfg: &SettlementConfigData,) -> Option<Vec3> // Where a respawn goes: the last settlement visited.
SettlementWatcher::to_save(&self) -> Value // Godot: SettlementWatcher.cs Save
SettlementWatcher::from_save(&mut self, data: &Value) // Godot: SettlementWatcher.cs Load

game_camp/src/camp_guards/config.rs
pub struct CampGuardConfig { guard_range: f32, guard_sight_interval: f32, guard_fire_interval: f32, guard_damage: f32, guard_miss_chance: f32, guard_eye_height: f32 } // Guard configuration values matching Godot data/settlements.json keys.
CampGuardConfig::from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads configuration from a settlements.json file.
CampGuardConfig::from_repo() -> Result<Self, String> // Loads configuration from repo path "data/settlements.json".

game_camp/src/camp_guards/guards.rs
pub struct GuardState { scan_timer: f32, fire_timer: f32, current_target_id: Option<u64>, shots_fired: u32, yaw: f32 } // Internal state per guard (timers and target tracking).
pub struct CampGuards { config: CampGuardConfig, camp_center: Option<Vec3>, guard_states: HashMap<String, GuardState>, rng: DotnetRandom } // Manages all camp guards shooting at approaching zombies (port of SettlementGuard.cs).
CampGuards::new(config: CampGuardConfig) -> Self // Creates a new guard manager with the given configuration.
CampGuards::from_repo() -> Result<Self, String> // Loads configuration from the repository settlements.json and constructs CampGuards.
CampGuards::with_camp_center(mut self, center: Vec3) -> Self // Sets the camp center point (targets beyond `guard_range` of this point are ignored).
CampGuards::with_seed(mut self, seed: i32) -> Self // Sets the random seed for reproducible tests.
CampGuards::with_miss_chance(mut self, miss_chance: f32) -> Self // Sets the miss chance directly (0.0 means 100% hits, useful for fire rate tests).
CampGuards::shots_fired(&self, guard_id: &str) -> u32 // Returns the number of shots fired by a specific guard.
CampGuards::total_shots_fired(&self) -> u32 // Returns total shots fired across all guards.
CampGuards::current_target(&self, guard_id: &str) -> Option<u64> // Returns the target id currently acquired by a guard, if any.
CampGuards::update(&mut self, dt: f32, guards: &[GuardPost], targets: &[GuardTarget], los: &dyn Fn(Vec3, Vec3) -> bool,) -> GuardFrame // Updates guard senses, aims at targets, and fires rifle shots.
CampGuards::update_clear(&mut self, dt: f32, guards: &[GuardPost], targets: &[GuardTarget],) -> GuardFrame // Convenience wrapper that assumes clear line of sight for all rays.

game_camp/src/camp_guards/mod.rs

game_camp/src/camp_guards/types.rs
pub struct GuardPost { id: String, position: Vec3, yaw: f32 } // Position and orientation of a guard standing at their post.
GuardPost::new(id: impl Into<String>, position: Vec3, yaw: f32) -> Self
pub struct GuardTarget { id: u64, position: Vec3, alive: bool } // Potential target for camp guards (usually an active zombie).
GuardTarget::new(id: u64, position: Vec3, alive: bool) -> Self
pub struct GuardShot { guard_id: String, target_id: u64, from: Vec3, to: Vec3, damage: DamageInfo } // One rifle shot fired by a guard at a target.
pub struct GuardFrame { shots: Vec<GuardShot>, yaws: Vec<(String, f32)>, sounds: Vec<(String, Vec3)> } // Per-frame output of camp guard simulation.
pub struct GuardRifle // Guard rifle constants and helpers (port of scripts/Settlement/GuardRifle.cs).

game_camp/src/camp_guards/workers.rs
pub fn add_worker_posts(posts: &mut Vec<GuardPost>, workers: usize) // Adds one extra guard post per guard worker, standing at the first guard post (the gate).

game_camp/src/camp_jobs/config.rs
pub struct JobDef { name: String, desc: String, spot: [f32; 2], max_workers: usize } // One assignable job in the Workers list.
JobDef::fallback(kind: JobKind) -> Self // The built-in entry for a job the data file does not name.
pub struct CampJobsConfigData { smelt_ore_per_hour: u32, ore_per_ingot: u32, farm_yield_per_hour: f32, repair_hp_per_hour: f32, haul_ore_per_hour: u32, guard_defense_per_hour: f32, farm_growth_per_worker: f32, jobs: BTreeMap<String, JobDef> } // Shape of `data/camp_jobs.json`: the work rates and the five job entries.
CampJobsConfigData::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses camp_jobs.json text. A file with no keys gives the defaults.
CampJobsConfigData::from_repo() -> Result<Self, std::io::Error> // Loads and checks `data/camp_jobs.json` from the repository root.
CampJobsConfigData::load(path: &Path) -> Result<Self, std::io::Error> // Reads and checks a camp_jobs.json at `path`.
CampJobsConfigData::validate(&self) -> Result<(), String> // Checks the rates are positive and every job exists with a sane spot and cap.
CampJobsConfigData::job(&self, kind: JobKind) -> JobDef // The job's entry, or a built-in fallback when the file does not name it.

game_camp/src/camp_jobs/job.rs
pub enum JobKind { Guard, Farm, Smelt, Repair, Haul } // A job a camp member can be given at the camp board (V10 B6).
JobKind::id(self) -> &'static str // Config id, also used by the panel and (later) saves.
JobKind::from_id(id: &str) -> Option<Self> // The job for a config id, or `None` for an unknown id.
JobKind::name(self) -> &'static str // Name shown in the Workers panel.
JobKind::pose(self) -> &'static str // Animation the worker holds at the job spot (unknown clips fall back to idle).
JobKind::fallback_spot(self) -> [f32 // Where the worker stands when `data/camp_jobs.json` does not name the job,

game_camp/src/camp_jobs/mod.rs

game_camp/src/camp_jobs/save.rs
pub const SAVE_ID: &str // Key of the camp jobs in the save file's extra systems.
pub fn farm_growth_boost(farmers: u32, per_worker: f32) -> f32 // Crop growth bonus from the farmers: 1 + per-worker bonus x farmers (0 farmers = no change).
CampJobsState::to_save(&self) -> Value // Writes the assignments (job id per resident index, `null` = no job) and the totals.
CampJobsState::from_save(&mut self, data: &Value) -> Result<(), String> // Reads a save written by `to_save`. Unknown job ids become "no job".

game_camp/src/camp_jobs/state.rs
pub struct CampJobEffects { guards: u32, farm_bonus: f32, ore_hauled: u32, ore_smelted: u32, ingots: u32, wall_healed: f32 } // What one game hour of camp work produced.
pub struct CampJobsState { config: CampJobsConfigData, assignments: Vec<Option<JobKind>>, last_hour: Option<i64>, furnace_ore: u32, smelt_remainder: u32, farm_bonus: f32, repair_total: f32, guard_hours: u32, ingots_total: u32 } // Job assignments of the camp members and the pools their work fills (V10 B6).
CampJobsState::new(config: CampJobsConfigData) -> Self
CampJobsState::from_repo() -> Self // Loads `data/camp_jobs.json`, falling back to the built-in numbers when it fails.
CampJobsState::config(&self) -> &CampJobsConfigData
CampJobsState::job_def(&self, kind: JobKind) -> JobDef // The job's entry from the data file (or the built-in fallback).
CampJobsState::worker_count(&self, kind: JobKind) -> u32 // How many camp members do this job.
CampJobsState::job_of(&self, worker: usize) -> Option<JobKind> // The job of one camp member, by resident index.
CampJobsState::assign(&mut self, worker: usize, job: Option<JobKind>) -> Result<(), String> // Gives a camp member a job (`None` clears it). Fails when the job is full.
CampJobsState::spot(&self, kind: JobKind, center: Vec3, yaw: f32) -> Vec3 // Where a worker of this job stands, in world space (camp local rotated by the camp yaw).
CampJobsState::tick_hour(&mut self, hour_index: i64, storage: &mut Inventory, wall_hp: &mut f32, wall_max: f32,) -> Option<CampJobEffects> // Pays out one game hour of work. Returns `None` when this hour was already paid.
CampJobsState::tick_hour_scaled(&mut self, hour_index: i64, storage: &mut Inventory, wall_hp: &mut f32, wall_max: f32, speeds: &[f32],) -> Option<CampJobEffects> // Same as `tick_hour`, but each worker's output is scaled by their morale work speed
CampJobsState::farm_bonus(&self) -> f32 // Farm yield the camp farmers have raised so far.
CampJobsState::repair_total(&self) -> f32 // Wall HP the camp repairers have healed so far.
CampJobsState::guard_hours(&self) -> u32 // Guard-hours worked so far.
CampJobsState::ingots_total(&self) -> u32 // Ingots the smelters have made so far.
CampJobsState::furnace_ore(&self) -> u32 // Ore waiting at the furnace.

game_camp/src/camp_nights/config.rs
pub struct CampNightsTestMode { attack_delay_sec: f32, spawn_dist_m: f32, wall_damage_mult: f32, probe_wall_damage_mult: f32 } // Fast-forward timing and damage multipliers used during `--camp-night=` test runs.
pub struct CampNightsConfig { siege_every_nights: i32, warning_hours: f32, attack_delay_sec: f32, probe_size: usize, siege_size: usize, siege_brutes: usize, spawn_dist_m: f32, near_camp_m: f32, wall_reach_m: f32, attack_spot_out_m: f32, max_wall_attackers: usize, wall_dps: HashMap<String, f32>, default_wall_dps: f32, away_siege_wall_damage_frac: f32, guard_post_inset_m: f32, repair_per_press: u32, repair_reach_m: f32, repair_order: Vec<String>, damaged_below_frac: f32, probe_bangs_once: bool, test_mode: CampNightsTestMode } // Tuning loaded from `data/camp_nights.json`.
CampNightsConfig::from_json(json: &str) -> Result<Self, serde_json::Error> // Parses camp-nights configuration from JSON text.
CampNightsConfig::from_repo() -> Result<Self, String> // Loads camp-nights configuration from `data/camp_nights.json`.
CampNightsConfig::wall_dps_for(&self, kind: &str) -> f32 // Wall damage per second for a zombie kind, clamped at 0 or above.

game_camp/src/camp_nights/learning.rs
pub enum SiegeSide { North, East, South, West } // Four cardinal sides of the camp wall ring (`North = -Z`, `East = +X`, `South = +Z`, `West = -X`).
SiegeSide::parse(raw: &str) -> Option<Self> // Parses `"north"`, `"east"`, `"south"`, or `"west"` (case-insensitive).
SiegeSide::key(self) -> &'static str // Lowercase key matching `data/horde_tactics.json` `learning.sideLabels`.
SiegeSide::index(self) -> usize // Index in `0..4`.
SiegeSide::from_local(x: f32, z: f32) -> Self // Nearest side for a camp-local `(x, z)` offset.
pub struct SiegeLearningConfig { focus_share: f32, max_focus_share: f32, min_focus_share: f32, hit_weight: f32, weakness_weight: f32, side_decay: f32, hint_template: String, side_labels: HashMap<String, String> } // Learning weights and hint templates loaded from `data/horde_tactics.json` (`learning` block).
SiegeLearningConfig::from_repo() -> Result<Self, String> // Loads the `learning` block from `data/horde_tactics.json`.
SiegeLearningConfig::format_hint(&self, side: SiegeSide) -> String // Formats the pre-siege direction hint for `side` (e.g. `"They are coming from the east gate"`).
SiegeLearningConfig::clamped_focus_share(&self) -> f32 // Clamped share of siege attackers sent from the focus side (never 100%).
pub struct SiegeMemory { side_hits: [f32; 4], side_undefended: [f32; 4], last_focus: Option<SiegeSide>, next_focus: Option<SiegeSide>, sieges_recorded: u32 } // Persistent memory of past sieges saved inside `CampNightsSave`.
SiegeMemory::pick_focus(&self, live_defences: &[f32 // Picks the side the next siege should favour based on past hits, past lack of defence,
SiegeMemory::record_siege(&mut self, hits: [f32 // Records the finished siege's hit pressure and undefended durations, decays old memory,

game_camp/src/camp_nights/messages.rs
pub fn event_message(ev: &CampNightEvent) -> Option<String> // Notification text for a camp-night event, or `None` for quiet away probes.
pub fn event_is_danger(ev: &CampNightEvent) -> bool // True when the event should be displayed with danger styling.

game_camp/src/camp_nights/mod.rs
pub mod config
pub mod learning
pub mod messages
pub mod rules
pub mod runtime
pub mod state

game_camp/src/camp_nights/rules.rs
pub fn is_night_hour(hour: f32) -> bool // True during camp-night hours (20:00..06:00), matching `frame_world.rs`.
pub fn night_day(day: i32, hour: f32) -> i32 // Night index belonging to the evening it started (`hour < 6` belongs to `day - 1`).
pub fn first_siege_day(day: i32, every: i32) -> i32 // Smallest multiple of `every.max(1)` that is at least `day.max(1)`.
pub fn hours_until_siege(day: i32, hour: f32, next_siege_day: i32) -> f32 // Hours remaining from `(day, hour)` until nightfall (20:00) of `next_siege_day`.
pub fn to_local(center: Vec3, yaw: f32, p: Vec3) -> Vec2 // Converts a world point into camp-local XZ coordinates (inverse of `SettlementSite::local`).
pub fn to_world(center: Vec3, yaw: f32, x: f32, z: f32) -> Vec3 // Converts camp-local XZ coordinates back into world space at `center.y`.
pub fn inside_ring(center: Vec3, yaw: f32, radius: f32, p: Vec3) -> bool // True when `p` lies strictly inside the square wall ring of half-extent `radius`.
pub fn ring_distance(center: Vec3, yaw: f32, radius: f32, p: Vec3) -> f32 // Unsigned distance from `p` to the square wall ring boundary (inside or outside).
pub fn wall_attack_spot(center: Vec3, yaw: f32, radius: f32, from: Vec3, out_m: f32) -> Vec3 // Nearest point `out_m` outside the wall face closest to `from`, clamped 1 m from corners.
pub fn guard_anchor_point(center: Vec3, yaw: f32, radius: f32, inset: f32) -> Vec3 // Point `inset` meters inside the north gate where Guard teammates hold during attacks.
pub fn away_siege_damage(hp: f32, max: f32, frac: f32) -> f32 // Wall HP lost from an away siege (can reach 0 HP).
pub fn repair_take(have: &dyn Fn(&str) -> u32, missing_hp: f32, hp_per_item: &HashMap<String, f32>, order: &[String], per_press: u32,) -> Vec<(String, u32)> // Selects up to `per_press` repair items in `order` needed to restore `missing_hp`.
pub fn bang_wall_damage(cfg: &CampNightsConfig, input: &CampNightInput<'_>, z: &NightZombie<'_>, dt: f32, mult: f32, bangers: &mut usize,) -> f32 // Wall HP per second from one attacker this frame. 0 unless it is banging within reach of the

game_camp/src/camp_nights/runtime.rs
pub struct CampNights { cfg: CampNightsConfig, save: CampNightsSave, test_mode: bool, attack: Option<(NightKind, bool)>, timer: f32, attackers: Vec<u64>, banged: Vec<u64>, spawned: bool, breach: bool, warned: bool, hud: Option<CampNightHud>, map: Option<String>, smoke: bool, anchor: Option<Vec3>, learn_cfg: SiegeLearningConfig, side_defences: [f32; 4], siege_hits: [f32; 4], siege_undefended: [f32; 4], active_focus: Option<SiegeSide>, recorded_this_siege: bool, blood: BloodMoon } // Pure camp-nights state machine updated once per frame.

game_camp/src/camp_nights/runtime/blood.rs
CampNights::set_heat(&mut self, generators_running: bool, gunshots: u32) // Feeds this frame's heat sources (running generators, gunshots at the camp) to the Blood Moon.
CampNights::blood_moon_sky(&self) -> Option<(Vec3, f32)> // Red sky tint for the render lighting: `(colour, strength 0..1)`, or `None` by day.
CampNights::blood_reward(&self) -> &[BloodRewardEntry] // Items the dawn reward crate drops at the camp gate.
CampNights::blood_special_kinds(&self) -> &[String] // Special zombie kinds used by the later Blood Moon waves.
CampNights::push_attackers(&mut self, ids: Vec<u64>) // Adds spawned zombie ids to the running attack (Blood Moon wave or reinforcement).

game_camp/src/camp_nights/runtime/construct.rs
CampNights::new(cfg: CampNightsConfig) -> Self // Creates a new camp-nights controller with the given config.
CampNights::config(&self) -> &CampNightsConfig
CampNights::siege_memory(&self) -> &SiegeMemory
CampNights::set_side_defences(&mut self, defences: [f32
CampNights::set_next_siege_focus(&mut self, side: Option<SiegeSide>)
CampNights::next_siege_focus(&self) -> Option<SiegeSide>
CampNights::attack_focus_side(&self) -> Option<SiegeSide>
CampNights::pre_siege_hint(&self) -> Option<String> // Short pre-siege hint text (e.g. `"They are coming from the east gate"`) during warning or pending siege.
CampNights::set_test_mode(&mut self, on: bool)
CampNights::attack_kind(&self) -> Option<NightKind>
CampNights::attack_active(&self) -> bool
CampNights::attackers(&self) -> &[u64]
CampNights::hud(&self) -> Option<&CampNightHud>
CampNights::map_warning(&self) -> Option<&str>
CampNights::red_smoke(&self) -> bool
CampNights::traders_open(&self) -> bool
CampNights::camp_safe(&self) -> bool
CampNights::guard_anchor(&self) -> Option<Vec3>
CampNights::set_attackers(&mut self, ids: Vec<u64>) // Registers the spawned attacker zombie IDs for the current started attack.
CampNights::force_tonight(&mut self, kind: NightKind, day: i32, hour: f32) // Forces tonight (relative to `(day, hour)`) to run as a probe or siege.
CampNights::start_siege_with_attackers(&mut self, day: i32, hour: f32, ids: Vec<u64>) // Starts an immediate active siege with already-spawned attacker IDs (used by scene `setup.siege_count`).

game_camp/src/camp_nights/runtime/tick.rs
CampNights::tick(&mut self, input: CampNightInput<'_>) -> CampNightOut // Advances the camp-nights simulation by `input.dt` seconds.
CampNights::to_save(&self) -> serde_json::Value
CampNights::load_save(&mut self, v: &serde_json::Value) -> bool // Loads save state from JSON. Resets to defaults and returns `false` on bad data.

game_camp/src/camp_nights/state.rs
pub enum NightKind { Probe, Siege } // Type of camp-night attack.
pub struct CampNightsSave { next_siege_day: i32, last_night_day: i32, pending_yard: bool, breached: bool, learning: SiegeMemory } // Persistent camp-night schedule, breach state, and S16 siege memory stored in save files.
pub struct NightZombie<'a> { id: u64, kind: &'a str, position: Vec3, banging: bool } // Snapshot of one living zombie near the camp for a single simulation tick.
pub struct CampNightInput<'a> { dt: f32, day: i32, hour: f32, camp_center: Vec3, camp_yaw: f32, wall_radius: f32, player: Vec3, walls_level: u8, wall_hp: f32, wall_hp_max: f32, zombies: &'a [NightZombie<'a>] } // Inputs passed into `CampNights::tick` once per frame.
pub enum CampNightEvent { WarningStarted, SpawnAttack, SpawnYard, AwayResolved, WallsBreached, YardCleared, AttackOver, BloodMoonDusk, BloodWave, BloodMoonEnded } // Events emitted by `CampNights::tick` for spawning, damage, and HUD notices.
pub enum AttackerOrder { BangAt, EnterYard } // Movement/attack directive issued to an active night attacker.
pub struct CampNightOut { events: Vec<CampNightEvent>, wall_damage: f32, orders: Vec<(u64, AttackerOrder)> } // Output of one `CampNights::tick` call.
pub struct CampNightHud { text: String, wall_fraction: Option<f32>, danger: bool } // HUD status banner state produced by `CampNights`.

game_camp/src/camp_upgrades/config.rs
pub struct WallLevelDef { level: u8, name: String, cost: UpgradeCost, requires: Option<UpgradeRequirement>, wall_hp: f32, gate_count: u32, safe_zone_half_bonus: f32 }
pub struct GuardLevelDef { level: u8, name: String, cost: UpgradeCost, requires: Option<UpgradeRequirement>, guard_count: u32, guard_damage: f32, guard_range: f32, guard_fire_interval: f32, tower_count: u32 }
pub struct WorkshopLevelDef { level: u8, name: String, cost: UpgradeCost, requires: Option<UpgradeRequirement>, recipe_tier: u8 }
pub struct TraderLevelDef { level: u8, name: String, cost: UpgradeCost, requires: Option<UpgradeRequirement>, trader_slots_bonus: u32, has_doctor: bool, has_mechanic: bool, trader_stock_tier: u8 }
pub struct GunsmithLevelDef { level: u8, name: String, cost: UpgradeCost, requires: Option<UpgradeRequirement>, gunsmith_tier: u8 }
pub struct CampUpgradesConfig { refund_ratio: f32, trader_base_slots: u32, trader_stock_multipliers: Vec<f32>, doctor_heal_cash: i32, mechanic_repair_cash: i32, mechanic_repair_amount: f32, wall_repair_hp: HashMap<String, f32>, walls: Vec<WallLevelDef>, guards: Vec<GuardLevelDef>, workshop: Vec<WorkshopLevelDef>, traders: Vec<TraderLevelDef>, gunsmith: Vec<GunsmithLevelDef> } // Root configuration struct matching data/camp_upgrades.json.
pub struct CommonLevelDef<'a> { cost: &'a UpgradeCost, requires: Option<&'a UpgradeRequirement> }
CampUpgradesConfig::from_json(json: &str) -> Result<Self, serde_json::Error>
CampUpgradesConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String>
CampUpgradesConfig::load_default() -> Result<Self, String>
CampUpgradesConfig::max_level(&self, line: UpgradeLine) -> u8
CampUpgradesConfig::level_info(&self, line: UpgradeLine, level: u8) -> Option<CommonLevelDef<'_>>
CampUpgradesConfig::level_cost(&self, line: UpgradeLine, level: u8) -> Option<&UpgradeCost>
CampUpgradesConfig::level_requirement(&self, line: UpgradeLine, level: u8) -> Option<&UpgradeRequirement>
CampUpgradesConfig::effects(&self, state: &CampUpgradeState) -> CampEffects
CampUpgradesConfig::validate(&self) -> Result<(), String>

game_camp/src/camp_upgrades/logic.rs
pub fn can_start(state: &CampUpgradeState, cfg: &CampUpgradesConfig, line: UpgradeLine, wallet_cash: i32, has_items: impl Fn(&str, u32) -> bool,) -> Result<UpgradeCost, CantStart> // Checks if an upgrade can be started.
pub fn start(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig, line: UpgradeLine,) -> UpgradeCost // Starts an upgrade, setting it as in-progress. Caller handles deducting cash and materials.
pub fn tick(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig, game_hours: f32,) -> Option<(UpgradeLine, u8)> // Ticks in-game construction hours. Returns finished (line, new_level) if completed.
pub fn cancel(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig,) -> Option<UpgradeCost> // Cancels an in-progress upgrade and returns a 50% refund.
pub fn damage_walls(state: &mut CampUpgradeState, amount: f32) // Applies damage to the camp walls.
pub fn repair_walls(state: &mut CampUpgradeState, cfg: &CampUpgradesConfig, materials: &[(&str, u32)],) -> f32 // Repairs the camp walls using supplied materials. Returns the amount of HP restored.
pub fn walls_breached(state: &CampUpgradeState) -> bool // Returns true if camp walls exist and their HP is depleted to 0.
CampUpgradeState::can_start(&self, cfg: &CampUpgradesConfig, line: UpgradeLine, wallet_cash: i32, has_items: impl Fn(&str, u32) -> bool,) -> Result<UpgradeCost, CantStart>
CampUpgradeState::start(&mut self, cfg: &CampUpgradesConfig, line: UpgradeLine) -> UpgradeCost
CampUpgradeState::tick(&mut self, cfg: &CampUpgradesConfig, game_hours: f32) -> Option<(UpgradeLine, u8)>
CampUpgradeState::cancel(&mut self, cfg: &CampUpgradesConfig) -> Option<UpgradeCost>
CampUpgradeState::damage_walls(&mut self, amount: f32)
CampUpgradeState::repair_walls(&mut self, cfg: &CampUpgradesConfig, materials: &[(&str, u32)]) -> f32
CampUpgradeState::walls_breached(&self) -> bool
CampUpgradeState::effects(&self, cfg: &CampUpgradesConfig) -> CampEffects

game_camp/src/camp_upgrades/mod.rs

game_camp/src/camp_upgrades/types.rs
pub enum UpgradeLine { Walls, Guards, Workshop, Traders, Gunsmith } // The five camp upgrade branches.
UpgradeLine::as_str(&self) -> &'static str
pub struct MaterialCost { item_id: String, count: u32 } // A specific item requirement and quantity for upgrading.
MaterialCost::new(item_id: impl Into<String>, count: u32) -> Self
pub struct UpgradeCost { cash: i32, materials: Vec<MaterialCost>, build_hours: f32 } // Full cost of an upgrade: currency, materials, and in-game construction hours.
pub struct UpgradeRequirement { line: UpgradeLine, level: u8 } // Prerequisite requirement on another upgrade line.
pub struct UpgradeInProgress { line: UpgradeLine, target_level: u8, hours_left: f32 } // An upgrade currently being constructed.
pub struct CampUpgradeState { walls_level: u8, guards_level: u8, workshop_level: u8, traders_level: u8, gunsmith_level: u8, in_progress: Option<UpgradeInProgress>, wall_hp: f32 } // Persistent save state for camp upgrades.
CampUpgradeState::level(&self, line: UpgradeLine) -> u8
CampUpgradeState::set_level(&mut self, line: UpgradeLine, lvl: u8)
CampUpgradeState::wall_hp(&self) -> f32
CampUpgradeState::in_progress(&self) -> Option<&UpgradeInProgress>
pub enum CantStart { MaxLevel, MissingRequirement, Busy, NotEnoughCash, MissingItem } // Reasons an upgrade cannot be started.
pub struct CampEffects { safe_zone_half_bonus: f32, wall_hp_max: f32, gate_count: u32, guard_count: u32, guard_damage: f32, guard_range: f32, guard_fire_interval: f32, tower_count: u32, recipe_tier: u8, trader_slots_bonus: u32, has_doctor: bool, has_mechanic: bool, trader_stock_tier: u8, gunsmith_tier: u8, trader_slots: u32, trader_restock_mult: f32, doctor_heal_cash: i32, mechanic_repair_cash: i32, mechanic_repair_amount: f32 } // Cumulative camp stats and bonuses derived from state + config.

game_camp/src/campfire/fire.rs
pub const BURN_HOURS: f32 // Total in-game burn hours for a fueled campfire.
pub const WOOD_ID: &str // Item ID of wood needed to relight the fire.
pub const ROOT_LIFT: f32 // The root floats this far above the ground so interaction rays clear the terrain.
pub const SECONDS_PER_HOUR: f32 // Real seconds in one in-game hour (matching TimeOfDay MinutesPerGameHour = 1.0).
pub enum CampfireInteractResult { OpenCrafting, Relit, NeedsWood } // Outcome of interacting with a campfire.
pub struct Campfire { position: Vec3, remaining_hours: f32, permanent: bool, visuals: CampfireVisuals } // Campfire on the ground. Burns for `BURN_HOURS` in-game hours, then goes out.
Campfire::create(ground: Vec3) -> Self // Makes a new campfire at ground level (applies ROOT_LIFT).
Campfire::create_permanent(ground: Vec3) -> Self // Makes a permanent settlement campfire at ground level (never burns out).
Campfire::restore(root_position: Vec3, remaining_hours: f32, permanent: bool) -> Self // Makes a campfire at exact root position with given remaining hours.
Campfire::is_lit(&self) -> bool
Campfire::advance_hours(&mut self, hours: f32) // Advances burn time by in-game hours.
Campfire::tick(&mut self, dt_seconds: f32) // Advances burn time and flicker visuals by real elapsed seconds.
Campfire::distance_flat(&self, pos: Vec3) -> f32 // Flat horizontal distance from `pos` to this campfire.
Campfire::prompt(&self, inventory: Option<&Inventory>) -> &'static str // Prompt text: "[E] Cook" when lit, "[E] Add wood to relight" when out with wood,
Campfire::interact(&mut self, inventory: &mut Inventory) -> CampfireInteractResult // Handles interaction: if out and inventory has 1 wood, consumes wood and relights fire.

game_camp/src/campfire/manager.rs
pub fn near_campfire(pos: Vec3, fires: &[Campfire]) -> bool // Checks if `pos` is within `CAMPFIRE_RANGE` (4.0m flat) of any lit campfire.
pub fn find_lit_near<'a>(pos: Vec3, fires: &'a [Campfire], range: f32) -> Option<&'a Campfire> // Finds the nearest lit campfire to `pos` within `range` (flat distance).
pub fn settlement_campfire_from_markers(markers: &[Marker], site_matrix: Mat4) -> Option<Campfire> // Extracts the permanent settlement campfire from model markers.
pub struct CampfireManager { campfires: Vec<Campfire> } // Container and manager for active and placed campfires in the world.
CampfireManager::new() -> Self
CampfireManager::campfires(&self) -> &[Campfire]
CampfireManager::campfires_mut(&mut self) -> &mut Vec<Campfire>
CampfireManager::add(&mut self, fire: Campfire)
CampfireManager::has_permanent_near(&self, pos: Vec3, range: f32) -> bool // Checks if a permanent campfire already exists within `range` flat distance of `pos`.
CampfireManager::clear(&mut self)
CampfireManager::advance_hours(&mut self, hours: f32)
CampfireManager::tick(&mut self, dt_seconds: f32)
CampfireManager::near_campfire(&self, pos: Vec3) -> bool
CampfireManager::find_lit_near(&self, pos: Vec3, range: f32) -> Option<&Campfire>
CampfireManager::place(&mut self, player_pos: Vec3, facing: Vec3, inventory: Option<&mut Inventory>, ground: impl Fn(Vec3) -> Option<(Vec3, Vec3)>,) -> Result<Campfire, PlaceCampfireError>
CampfireManager::to_save(&self) -> Value
CampfireManager::from_save(&mut self, data: &Value) -> Result<(), String>

game_camp/src/campfire/mod.rs

game_camp/src/campfire/placer.rs
pub const PLACE_DISTANCE: f32 // Distance in front of the player where the campfire is placed.
pub const CAMPFIRE_SPACING: f32 // Minimum horizontal spacing between campfires in metres.
pub const CAMPFIRE_KIT_ID: &str // Item ID of the campfire kit.
pub enum PlaceCampfireError { NoGround, GroundTooSteep, TooCloseToAnotherFire, NoCampfireKit } // Reason a campfire could not be placed.
PlaceCampfireError::message(&self) -> &'static str
pub fn is_flat(normal: Vec3) -> bool // Checks if ground normal is flat enough for placing (~23 degrees max, normal.y >= 0.92).
pub fn place_campfire(player_pos: Vec3, facing: Vec3, existing_fires: &[Campfire], mut inventory: Option<&mut Inventory>, ground: impl Fn(Vec3) -> Option<(Vec3, Vec3)>,) -> Result<Campfire, PlaceCampfireError> // Places a campfire 1.5 m in front of the player on flat ground.

game_camp/src/campfire/save.rs
pub const WORLDSTATE_SAVE_ID: &str // Godot SaveId for WorldState, which holds placed campfires.
pub const CAMPFIRES_KEY: &str // Key within worldstate save data for campfires.
pub struct StoredCampfire { position: Vec3, hours: f32 } // Record of an unloaded campfire.
StoredCampfire::new(position: Vec3, hours: f32) -> Self
pub fn world_to_chunk(pos: Vec3) -> IVec2 // Converts world position to 64m chunk coordinate.
pub fn to_save_campfires(fires: &[Campfire]) -> Value // Serializes non-permanent campfires to a Godot-compatible dictionary
pub fn from_save_campfires(data: &Value) -> Result<Vec<Campfire>, String> // Deserializes campfires from a Godot save dictionary under `campfires`.

game_camp/src/campfire/visuals.rs
pub const BASE_LIGHT_ENERGY: f32 // Base light energy in Godot units.
pub const RING_RADIUS: f32 // Ring radius of stones around fire.
pub const WARM_LIGHT_COLOR: [f32 // Warm light color [R, G, B].
pub const OMNI_RANGE: f32 // Omni light range in metres.
pub struct CampfireVisuals { is_lit: bool, time: f32, light_energy: f32, flame_scale: Vec3 } // Flame on/off state, flicker light energy, and flame scale numbers.
CampfireVisuals::new(is_lit: bool) -> Self
CampfireVisuals::set_lit(&mut self, lit: bool)
CampfireVisuals::update(&mut self, dt: f32) // Advances the flicker timer and calculates current light energy and flame scale.

game_camp/src/claims/config.rs
pub struct ClaimPrompts { not_indoors: String, zombies_near: String, full: String, already: String, claimed: String, released: String, sleep: String, storage: String, board: String, need_wood: String, boarding: String, boarded: String, unboard_hint: String, unboarded: String, slept: String, off: String } // Prompt and toast texts of the claim system (`prompts` in data/claims.json).
pub struct ClaimsConfig { max_claims: usize, claim_radius_m: f32, inside_radius_m: f32, interact_range_m: f32, chest_offset_m: f32, bed_offset_m: f32, sleep_hour: f32, starter_flags: u32, prompts: ClaimPrompts } // Everything in `data/claims.json`.
ClaimsConfig::from_repo() -> Result<Self, String> // Reads `data/claims.json` from the repository root.
ClaimsConfig::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a claims.json file at `path`.
ClaimsConfig::from_json(text: &str) -> Result<Self, String> // Parses claims.json text and checks it.
ClaimsConfig::validate(&self) -> Result<(), String> // Rejects settings that would make the claim rules meaningless.

game_camp/src/claims/mod.rs

game_camp/src/claims/rules.rs
pub struct BoardRules { board_wood: u32, max_boards: u32, board_seconds: f32 } // Board numbers for a claim, taken from `data/breaching.json` so
pub enum ClaimBlock { NotIndoors, ZombiesNear, Full, AlreadyClaimed } // Why a claim attempt did not happen.
pub fn zombies_within(positions: impl IntoIterator<Item = Vec3>, at: Vec3, radius: f32) -> usize // How many of `positions` are within `radius` of `at`.
pub fn claim_check(claims: &Claims, at: Vec3, indoors: bool, zombies_near: usize, cfg: &ClaimsConfig,) -> Result<(), ClaimBlock> // Checks a claim attempt: indoors, no zombie within the radius, room for one more,

game_camp/src/claims/save.rs
Claims::to_save(&self) -> Value // Writes the claim list as JSON (`{ "nextId": .., "claims": [..] }`).
Claims::from_save(&mut self, value: &Value, max_claims: usize) // Restores the claim list, dropping broken entries and keeping at most `max_claims`.

game_camp/src/claims/state.rs
pub const CLAIMS_SAVE_ID: &str // Save id of the claim list (`systems.extra["claims"]`).
pub const SAVE_MAX_CLAIMS: usize // Most claims a damaged save may keep (the shipped max is 3), so a broken file stays small.
pub struct Claim { id: u32, x: f32, y: f32, z: f32, boards: u32, outpost: bool } // One claimed building (a safehouse).
Claim::new(id: u32, at: Vec3) -> Self // A fresh claim at `at`.
Claim::position(&self) -> Vec3 // Where the claim flag stands.
Claim::distance(&self, at: Vec3) -> f32 // Ground distance from `at` to the claim flag.
pub struct Claims { next_id: u32, claims: Vec<Claim> } // The saved safehouse claims.
Claims::new() -> Self // An empty claim list.
Claims::list(&self) -> &[Claim]
Claims::len(&self) -> usize
Claims::is_empty(&self) -> bool
Claims::is_full(&self, max: usize) -> bool // True when no more claims fit.
Claims::nearest(&self, at: Vec3, max_dist: f32) -> Option<&Claim> // The claim flag nearest `at`, within `max_dist`.
Claims::at(&self, at: Vec3, radius: f32) -> Option<&Claim> // The claim whose flag is within `radius` of `at`.
Claims::inside_any(&self, at: Vec3, radius: f32) -> bool // True when `at` lies inside any claim (the comfort and safehouse checks).
Claims::get(&self, id: u32) -> Option<&Claim>
Claims::get_mut(&mut self, id: u32) -> Option<&mut Claim>
Claims::add(&mut self, at: Vec3, max: usize) -> Option<u32> // Adds a claim at `at` if there is room. Returns its id.
Claims::add_outpost(&mut self, at: Vec3) -> Option<u32> // Adds an outpost bed at `at` even when the claim cap is full (V10 N6). Returns its id.
Claims::remove(&mut self, id: u32) -> bool // Removes the claim with `id`. True when one was removed.
Claims::add_board(&mut self, id: u32, max: u32) -> bool // Adds one board to a claim (capped at `max`). True when it was added.
Claims::remove_board(&mut self, id: u32) -> bool // Takes one board off a claim. True when one was taken.

game_camp/src/comfort/config.rs
pub struct ComfortCategory { id: String, label: String, points: u32, max_count: u32, prop_ids: Vec<String>, indoors: bool, fire_lit: bool } // One cozy thing category. A nearby model id, a lit fire or being under a roof
ComfortCategory::matches(&self, model_id: &str) -> bool // True when `model_id` belongs to this category (exact id, or a `prefix*`).
pub struct ComfortBuff { minutes: f32, stamina_regen_mult: f32, xp_mult: f32 } // What the Rested buff gives.
pub struct ComfortConfig { radius_m: f32, max_score: u32, rest_seconds: f32, rest_speed_mps: f32, buff: ComfortBuff, categories: Vec<ComfortCategory> } // Everything in `data/comfort.json`.
ComfortConfig::from_repo() -> Result<Self, String> // Reads `data/comfort.json` from the repository root.
ComfortConfig::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a comfort.json file at `path`.
ComfortConfig::from_json(text: &str) -> Result<Self, String> // Parses comfort.json text and checks it.
ComfortConfig::validate(&self) -> Result<(), String> // Rejects settings that would make the comfort rules meaningless.
ComfortConfig::category(&self, id: &str) -> Option<&ComfortCategory> // The category with this id, if the data has it.
ComfortConfig::matches_any(&self, model_id: &str) -> bool // True when a nearby model id belongs to any category.

game_camp/src/comfort/mod.rs

game_camp/src/comfort/save.rs
ComfortState::to_save(&self) -> Value // Writes `{ "score": .., "restSeconds": .., "buffSeconds": .. }`.
ComfortState::from_save(&mut self, value: &Value) // Restores the state. Missing fields stay at 0 and a damaged value resets it.

game_camp/src/comfort/score.rs
pub struct ComfortInput<'a> { nearby_models: &'a [&'a str], indoors: bool, fire_lit: bool } // What the comfort rule reads this frame.
pub fn score(input: &ComfortInput<'_>, cfg: &ComfortConfig) -> u32 // Adds up every category's points, counting each category at most `maxCount` times,

game_camp/src/comfort/state.rs
pub const COMFORT_SAVE_ID: &str // Save id of the comfort state (`systems.extra["comfort"]`).
pub struct ComfortTick { score: u32, rest_fraction: f32, buff_started: bool, buff_seconds: f32 } // What one comfort tick did, for the HUD and the toast.
pub struct ComfortState { score: u32, rest_seconds: f32, buff_seconds: f32 } // Comfort score, rest progress and the Rested buff timer. Saved under "comfort".
ComfortState::score(&self) -> u32 // The last comfort score (0 when the player is not at camp).
ComfortState::buff_seconds(&self) -> f32 // Seconds of Rested buff left (0 when not rested).
ComfortState::is_rested(&self) -> bool // True while the Rested buff is active.
ComfortState::rest_fraction(&self, cfg: &ComfortConfig) -> f32 // How far the rest that starts the buff has come, 0..1.
ComfortState::tick(&mut self, dt: f32, at_camp: bool, resting: bool, score: u32, cfg: &ComfortConfig,) -> ComfortTick // One frame: score the spot, count rest time, start or run down the buff.
ComfortState::stamina_regen_mult(&self, cfg: &ComfortConfig) -> f32 // Stamina regen multiplier: the buff value while rested, 1.0 otherwise.
ComfortState::xp_mult(&self, cfg: &ComfortConfig) -> f32 // Skill XP multiplier: the buff value while rested, 1.0 otherwise.
ComfortState::scale_xp(&self, amount: f32, cfg: &ComfortConfig) -> f32 // `amount` scaled by the Rested XP multiplier.

game_camp/src/crafting/mod.rs

game_camp/src/crafting/recipe.rs
pub const HAND_STATION: &str
pub const CAMPFIRE_STATION: &str
pub const CAMPFIRE_RANGE: f32 // Metres from a lit campfire that a campfire craft allows. Walking further cancels it.
pub struct RecipeItem { id: String, count: u32 } // One ingredient or result line of a recipe: an item id and how many.
RecipeItem::new(id: impl Into<String>, count: u32) -> Self
pub struct RecipeXp { skill: String, amount: f32 } // XP a recipe gives on finish: skill id (e.g. "cooking") and amount.
RecipeXp::new(skill: impl Into<String>, amount: f32) -> Self
pub struct RecipeDef { id: String, name: String, station: String, inputs: Vec<RecipeItem>, outputs: Vec<RecipeItem>, time: f32, xp: Option<RecipeXp> } // One recipe definition loaded from data/recipes.json.

game_camp/src/crafting/registry.rs
pub enum RecipeLoadError { Io, Parse, Validation }
pub struct RecipeRegistry { recipes: Vec<RecipeDef>, by_id: BTreeMap<String, usize> } // Registry of all recipes loaded from data/recipes.json.
RecipeRegistry::from_repo() -> Result<Self, RecipeLoadError> // Loads recipes from the default repository path `data/recipes.json`.
RecipeRegistry::load(path: &Path) -> Result<Self, RecipeLoadError> // Reads recipes from the given file path.
RecipeRegistry::from_json(text: &str) -> Result<Self, RecipeLoadError> // Parses recipe definitions from JSON text and validates them.
RecipeRegistry::validate_recipe(recipe: &RecipeDef, items: Option<&ItemRegistry>) -> Result<(), RecipeLoadError> // Validates a single recipe definition.
RecipeRegistry::validate(&self, items: &ItemRegistry) -> Result<(), RecipeLoadError> // Validates all recipes against an explicit ItemRegistry.
RecipeRegistry::all(&self) -> &[RecipeDef]
RecipeRegistry::get(&self, id: &str) -> Option<&RecipeDef>
RecipeRegistry::try_get(&self, id: &str) -> Option<&RecipeDef>
RecipeRegistry::contains(&self, id: &str) -> bool
RecipeRegistry::len(&self) -> usize
RecipeRegistry::is_empty(&self) -> bool

game_camp/src/crafting/system.rs
pub struct CraftProgress { recipe_id: String, progress: f32 } // Information on craft progress during an active craft.
pub struct CraftFinishResult { recipe_id: String, outputs_added: Vec<ItemStack>, leftovers: Vec<ItemStack>, xp: Option<RecipeXp> } // The result when a craft finishes successfully.
pub enum CancelReason { Manual, Dead, TooFarFromCampfire } // Why a craft was cancelled.
pub struct CraftCancelResult { recipe_id: String, returned_inputs: Vec<ItemStack>, reason: CancelReason } // The result when a craft is cancelled or interrupted.
pub enum CraftUpdate { None, Progress, Finished, Cancelled } // State update produced by CraftingSystem::update.
pub struct CraftingSystem { active: Option<RecipeDef>, active_station: String, elapsed: f32 } // Hand and campfire crafting state machine.
CraftingSystem::new() -> Self
CraftingSystem::active(&self) -> Option<&RecipeDef> // The craft in progress, or None.
CraftingSystem::active_station(&self) -> &str // Station being used for the active craft.
CraftingSystem::elapsed(&self) -> f32
CraftingSystem::progress(&self) -> f32 // Share of the active craft that is done, from 0.0 to 1.0.
CraftingSystem::is_crafting(&self) -> bool
CraftingSystem::can_craft_with(&self, recipe_id: &str, station: &str, near_lit_campfire: bool, is_dead: bool, registry: &RecipeRegistry, has: impl Fn(&str, u32) -> bool,) -> bool // True when a craft at this station could start now: no craft running, player alive,
CraftingSystem::can_craft(&self, recipe_id: &str, station: &str, inventory: &Inventory, near_lit_campfire: bool, is_dead: bool, registry: &RecipeRegistry,) -> bool // True when a craft at this station could start now: no craft running, player alive,
CraftingSystem::start_craft(&mut self, recipe_id: &str, station: &str, inventory: &mut Inventory, near_lit_campfire: bool, is_dead: bool, registry: &RecipeRegistry,) -> bool // Takes the inputs and starts the craft. Returns false and makes no change if CanCraft fails.
CraftingSystem::cancel_craft(&mut self, inventory: &mut Inventory, reason: CancelReason,) -> Option<CraftCancelResult> // Stops the active craft and returns its inputs to the inventory.
CraftingSystem::update(&mut self, dt: f32, inventory: &mut Inventory, near_lit_campfire: bool, is_dead: bool,) -> CraftUpdate // Advances crafting time by dt seconds and handles cancellation or completion.

game_camp/src/distress/config.rs
pub struct DistressConfig { offer_count: usize, max_accepted: usize } // Radio Distress settings from data/jobs.json.
pub struct TrackerConfig { max_rows: usize } // HUD tracker settings from data/jobs.json.
pub enum JobsLoadError { Io, Parse, Validation }
DistressConfig::from_repo() -> Result<Self, JobsLoadError> // Reads data/jobs.json from the repo.
DistressConfig::load(path: &Path) -> Result<Self, JobsLoadError> // Reads a jobs.json file at `path`.
DistressConfig::from_json(text: &str) -> Result<Self, JobsLoadError> // Parses jobs.json text. Missing keys use the defaults.
TrackerConfig::from_repo() -> Result<Self, JobsLoadError> // Reads data/jobs.json from the repo.
TrackerConfig::load(path: &Path) -> Result<Self, JobsLoadError> // Reads a jobs.json file at `path`.
TrackerConfig::from_json(text: &str) -> Result<Self, JobsLoadError> // Parses jobs.json text. Missing keys use the defaults.

game_camp/src/distress/mod.rs

game_camp/src/distress/pick.rs
pub fn pick_offers(spots: &[(String, String, [f32 // Picks which candidate spots are offered, deterministically.

game_camp/src/distress/save.rs
DistressState::to_save(&self) -> Value // Writes the offers and accepted calls as JSON.
DistressState::from_save(&mut self, value: &Value) -> Result<(), String> // Restores offers and accepted calls. A damaged value resets the state to empty and returns Err.

game_camp/src/distress/state.rs
pub struct DistressCall { id: String, name: String, position: [f32; 3] } // One Radio Distress rescue call: a survivor waiting at a world spot.
pub enum DistressAcceptError { Full, AlreadyAccepted, NotOffered } // Why `accept` refused a call.
pub struct DistressState { config: DistressConfig, offers: Vec<DistressCall>, accepted: Vec<DistressCall> } // Radio Distress: the calls on offer and the calls the player accepted.
DistressState::new(config: DistressConfig) -> Self
DistressState::offers(&self) -> &[DistressCall] // Calls on offer right now.
DistressState::accepted(&self) -> &[DistressCall] // Calls the player accepted.
DistressState::refresh_offers(&mut self, spots: &[(String, String, [f32 // Replaces the offers with a new deterministic pick.
DistressState::accept(&mut self, id: &str) -> Result<DistressCall, DistressAcceptError> // Accepts an offered call. Checks, in order: already accepted, not offered, full.
DistressState::abandon(&mut self, id: &str) -> bool // Drops an accepted call. It returns to the offers at the next refresh.
DistressState::prune_rescued(&mut self, is_rescued: &dyn Fn(&str) -> bool) -> Vec<DistressCall> // Removes rescued calls from the accepted list and the offers.

game_camp/src/economy/bank.rs
pub const BANK_SAVE_ID: &str
pub const BANK_MAX_WEIGHT: f32 // Weight cap for the bank. Large but small enough that arithmetic in Inventory stays safe.
pub const DEFAULT_BANK_SLOTS: usize
pub struct Bank { items: Inventory, dollars: i32 } // The bank: item slots with no practical weight limit and a dollar balance.
Bank::new() -> Self // Creates a bank with default 40 slots, BANK_MAX_WEIGHT, and shared item registry.
Bank::with_registry(registry: Arc<ItemRegistry>) -> Self // Creates a bank with the given ItemRegistry and default slot count.
Bank::with_slots_and_registry(slots: usize, registry: Arc<ItemRegistry>) -> Self // Creates a bank with custom slots and an explicit ItemRegistry.
Bank::items(&self) -> &Inventory
Bank::items_mut(&mut self) -> &mut Inventory
Bank::dollars(&self) -> i32
Bank::move_to_bank(&mut self, bag: &mut Inventory, bag_slot: usize, count: u32) -> u32 // Moves items from a bag slot into the bank. Count 0 moves the whole stack. Returns how many moved.
Bank::move_to_bag(&mut self, bag: &mut Inventory, bank_slot: usize, count: u32) -> u32 // Moves items from a bank slot back into the bag. Count 0 moves the whole stack. Returns how many moved.
Bank::set_slot_count(&mut self, slots: usize) -> usize // Grows or shrinks the vault to `slots` slots (storage furniture adds slots).
Bank::top_up(&mut self, bag: &mut Inventory, item: &str, count: u32) -> u32 // Moves up to `count` of `item` from the vault into the bag. Returns how many moved.
Bank::deposit(&mut self, wallet: &mut Wallet, amount: i32) -> i32 // Moves dollars from the wallet into the bank. Returns how much was deposited.
Bank::withdraw(&mut self, wallet: &mut Wallet, amount: i32) -> i32 // Moves dollars from the bank to the wallet. Returns how much was withdrawn.
Bank::to_save(&self) -> serde_json::Value // Serializes bank state using Godot save keys ("items" and "dollars").
Bank::from_save(&mut self, data: &serde_json::Value) // Restores bank state from Godot save data.
Bank::from_save_value(data: &serde_json::Value, registry: Arc<ItemRegistry>, bank_slots: usize,) -> Self // Creates a Bank instance from Godot save data.

game_camp/src/economy/caravan.rs
pub struct CaravanRoute { from: String, to: String, travel_days: u32 } // One trade route in data/living_world.json (and data/day_sim.json).
pub struct CaravanConfig { max_units_per_trip: u32, routes: Vec<CaravanRoute> } // Caravan settings: the trip cap and the routes.
CaravanConfig::validate(&self) -> Result<(), String> // Checks the cap and every route. Town ids are checked by the caller.
pub struct CaravanTrip { from: String, to: String, units: u32, arrives_day: i32 } // A caravan on the road. Its food already left `from`; it lands in `to` on `arrives_day`.
pub fn surplus(food: u32, target: u32) -> u32 // Food above a town's target (0 when at or below it).
pub fn deficit(food: u32, target: u32) -> u32 // Food a town is short of its target (0 when at or above it).
pub fn trip_units(max_units: u32, source_surplus: u32, dest_deficit: u32) -> u32 // Units one trip carries: the cap, the source surplus and the destination deficit, whichever is least.

game_camp/src/economy/config.rs
pub struct StockEntry { id: String, qty: u32 } // One line of the trader's full stock in data/economy.json.
StockEntry::new(id: impl Into<String>, qty: u32) -> Self
pub enum EconomyLoadError { Io, Parse, Validation }
pub struct EconomyConfigData { start_dollars: i32, sell_rate: f32, buy_rate: f32, restock_hour: u32, bank_slots: usize, interact_range: f32, supply_demand: SupplyDemand, stock: Vec<StockEntry> } // Shape of data/economy.json.
EconomyConfigData::from_repo() -> Result<Self, EconomyLoadError> // Loads data/economy.json from the default repository path.
EconomyConfigData::load(path: &Path) -> Result<Self, EconomyLoadError> // Reads economy configuration from the given file path.
EconomyConfigData::from_json(text: &str) -> Result<Self, EconomyLoadError> // Parses JSON text into an EconomyConfigData and validates all fields.
EconomyConfigData::validate(&self, items: Option<&ItemRegistry>) -> Result<(), EconomyLoadError> // Validates fields and verifies stock items exist if an ItemRegistry is provided.

game_camp/src/economy/day_sim.rs
pub struct TownConfig { name: String, population: u32, food_production: u32, initial_food: u32, target_food: u32 } // One town in data/day_sim.json.
pub struct DaySimConfig { days: u32, seed: u64, player_actions_per_day: u32, max_units_per_action: u32, food_id: String, start_till_dollars: i64, consume_per_person: f64, towns: Vec<TownConfig>, starving_town: TownConfig, caravans: CaravanConfig, threat: ThreatConfig } // Shape of data/day_sim.json. All simulator numbers live there.
DaySimConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the simulator config.
pub struct SimGood { id: String, base_stock: u32, buy_base: i32, sell_base: i32 } // One good the sim trades. Base counts and base prices come from the real config and items.
pub struct SimTown { name: String, population: u32, food_production: u32, stock: BTreeMap<String, u32>, till: i64 } // A town as the sim sees it: its shelves and the money it holds.
SimTown::new(town: &TownConfig, goods: &[SimGood], till: i64) -> Self // A town with every good on a full shelf.
pub struct DaySimReport { days: u32, player_money_start: i64, player_money_end: i64, total_money_start: i64, total_money_end: i64, negative_stock: bool, bad_price: bool, min_price_seen: i32, max_price_seen: i32, price_out_of_bounds: bool, starved_days: u32, trades: u32, food_eaten: u32, caravan_trips: u32, towns_fallen: u32 } // Results of one simulated run. Money is in whole dollars.
pub fn run_day_sim(seed: u64, cfg: &DaySimConfig, goods: &[SimGood], towns: Vec<SimTown>, supply: &SupplyDemand, start_money: i64,) -> DaySimReport // Runs the day sim for `cfg.days` days and returns the report. Pure and deterministic for a seed.

game_camp/src/economy/day_sim_living.rs
pub struct SimLiving { cfg: LivingConfig, threat: ThreatConfig, world: LivingWorld, daily: Vec<(String, i64, i64)>, trips: u32, fallen: u32 } // Caravan and threat state of one simulated run.
SimLiving::new(cfg: &DaySimConfig) -> Self // Builds the living world for the sim's towns. A town's living id is its name in lower case.
SimLiving::run_day(&mut self, day: i32) // One sim day: towns make and eat food, then caravans and threat run.

game_camp/src/economy/living_world.rs
pub const LIVING_WORLD_SAVE_ID: &str // Save key in the camp's `extra` map (rotland/src/camp/persist.rs).
pub struct LivingTown { id: String, name: String, initial_food: u32, target_food: u32, food_production: u32, food_eaten: u32 } // One town in data/living_world.json.
pub struct LivingConfig { trader_town: String, towns: Vec<LivingTown>, caravans: CaravanConfig } // Shape of data/living_world.json.
LivingConfig::from_repo() -> Result<Self, String> // Reads data/living_world.json from the repo.
LivingConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the living world config.
LivingConfig::validate(&self) -> Result<(), String> // Checks the caravans, the trader town and every route's towns exist.
LivingConfig::town(&self, id: &str) -> Option<&LivingTown> // The config entry for a town id.
pub struct LivingTownState { id: String, food: u32, threat: TownThreat } // One town's live state. Its name and target come from LivingConfig.
pub struct StepReport { events: Vec<ThreatEvent>, trips_started: u32 } // What one daily step did.
pub struct LivingWorld { towns: Vec<LivingTownState>, trips: Vec<CaravanTrip>, last_step_day: i32 } // The whole living world: towns, caravans on the road and the last day stepped.
LivingWorld::new(cfg: &LivingConfig, threat: &ThreatConfig) -> Self // A fresh world: every town at its initial food and the starting threat, no trips.
LivingWorld::food(&self, id: &str) -> u32 // Food in a town (0 for an unknown id).
LivingWorld::threat_level(&self, id: &str) -> f64 // Threat level of a town (0 for an unknown id).
LivingWorld::change_threat(&mut self, id: &str, delta: f64) // Adds (or removes, negative) threat of a town. V10 W4 Z3: plague nests raise it daily and
LivingWorld::overrun_town(&mut self, id: &str, level: f64) // Marks a town overrun (v3 W2 region link): it is overrun and its threat is `level`.
LivingWorld::reclaim_town(&mut self, id: &str, level: f64) // Frees an overrun town (V10 N6 reclaim): it is no longer overrun and its threat is `level`.
LivingWorld::is_overrun(&self, id: &str) -> bool // True when the town has been overrun (false for an unknown id).
LivingWorld::trips(&self) -> &[CaravanTrip] // Caravans on the road.
LivingWorld::change_food(&mut self, id: &str, delta: i64) // Adds food to a town (negative to take food away), never below 0. Used by the day sim.
LivingWorld::daily_step(&mut self, day: i32, cfg: &LivingConfig, threat: &ThreatConfig) -> StepReport // Runs the daily step once per day: caravans land, new caravans leave, then threat grows.
LivingWorld::to_save(&self) -> serde_json::Value // The save value stored under LIVING_WORLD_SAVE_ID.
LivingWorld::from_save_value(value: &serde_json::Value, cfg: &LivingConfig, threat: &ThreatConfig) -> Self // Restores a world from its save value. Anything missing keeps the fresh-world default.
pub fn event_line(event: &ThreatEvent, cfg: &LivingConfig) -> String // The one-line message for an event, with town names from the config.

game_camp/src/economy/mine_stock.rs
pub struct MineShopProp { model: String, offset_m: [f32; 3], yaw_deg: f32 } // One prop belonging to the mine entrance shop stall, in stall-local metres.
pub struct MineShopGear { id: String, price: i32, qty: u32 } // One piece of mining gear sold by the mine shop (pickaxe, flashlight).
pub struct MineShopConfig { map_label: String, interact_range_m: f32, stand_offset_m: [f32; 3], stand_yaw_deg: f32, props: Vec<MineShopProp>, stock: Vec<MineShopGear>, ore_prices: BTreeMap<String, i32> } // Shape of the `shop` block in `data/mine.json`.
MineShopConfig::from_repo() -> Result<Self, String> // Loads the `shop` block of `data/mine.json` from the repository path.
MineShopConfig::from_mine_json(text: &str) -> Result<Self, String> // Parses a full `data/mine.json` document and returns its `shop` block.
MineShopConfig::from_json(text: &str) -> Result<Self, String> // Parses a standalone `shop` JSON object (useful in unit tests).
MineShopConfig::validate(&self, items: &ItemRegistry) -> Result<(), String> // Checks that every gear and ore item exists in `items` and all prices are positive.
MineShopConfig::ordered_ores(&self) -> Vec<(&str, i32)> // Ore IDs and buyback prices sorted from cheapest to rarest/most expensive.
MineShopConfig::mine_stock(&self) -> MineStock // Builds a live `MineStock` initialized with the configured gear quantities.
pub struct MineStock { config: MineShopConfig, quantities: BTreeMap<String, u32> } // Runtime stock and buy/sell state for the mine entrance ore shop.
MineStock::new(config: MineShopConfig) -> Self // Creates a fresh shop shelf from `config`.
MineStock::config(&self) -> &MineShopConfig
MineStock::qty(&self, id: &str) -> u32 // Remaining stock count of a buyable gear item.
MineStock::buy_price(&self, id: &str) -> Option<i32> // Unit price to buy a gear item from the shop.
MineStock::ore_price(&self, id: &str) -> Option<i32> // Unit price the shop pays for one unit of `id` ore.
MineStock::buy_blocker(&self, wallet: &Wallet, bag: &Inventory, id: &str, items: &ItemRegistry,) -> Option<BuyBlocker> // Why one unit of gear `id` cannot be bought right now, or `None` when purchase is possible.
MineStock::buy(&mut self, wallet: &mut Wallet, bag: &mut Inventory, id: &str, amount: u32, items: &ItemRegistry,) -> u32 // Buys up to `amount` units of gear `id`, clamped by stock, wallet, and bag capacity.
MineStock::sell_ore(&mut self, wallet: &mut Wallet, bag: &mut Inventory, id: &str, amount: u32,) -> (u32, i32) // Sells up to `amount` units of ore `id` from `bag`, paying `ore_price * sold` into `wallet`.
MineStock::sell_all_ores(&mut self, wallet: &mut Wallet, bag: &mut Inventory) -> (u32, i32) // Sells every ore stack in `bag` at once. Leaves non-ore items untouched.
MineStock::bag_ores_value(&self, bag: &Inventory) -> (u32, i32) // Total dollar value of all ores currently carried in `bag`.
MineStock::to_save(&self) -> serde_json::Value // Serializes remaining gear quantities for save files.
MineStock::from_save(&mut self, val: &serde_json::Value) // Restores saved gear quantities (clamped to valid entries in config).

game_camp/src/economy/mod.rs
pub mod day_sim
pub mod caravan
pub mod living_world
pub mod town_threat

game_camp/src/economy/rooftop_stock.rs
pub struct RooftopTraderConfig { map_label: String, stock: Vec<StockEntry> } // Shape of data/rooftop_trader.json.
RooftopTraderConfig::from_repo() -> Result<Self, String> // Loads data/rooftop_trader.json from the default repository path.
RooftopTraderConfig::from_json(text: &str) -> Result<Self, String> // Parses rooftop trader JSON text.
RooftopTraderConfig::validate(&self, items: &ItemRegistry) -> Result<(), String> // Checks that every stocked item id exists in the item registry.
RooftopTraderConfig::rooftop_stock(&self) -> TraderStock // The rooftop trader's shelf, filled to full stock.

game_camp/src/economy/rules.rs
pub enum BuyBlocker { SoldOut, Closed, Refused, NotEnoughDollars, TooHeavy, BagIsFull } // Why one unit cannot be bought right now.
BuyBlocker::as_str(&self) -> &'static str
pub trait WeaponUnloader // Hook for returning rounds when selling weapons.
WeaponUnloader::return_rounds(&mut self, bag: &mut Inventory, def: &ItemDef)
pub fn buy_price(def: &ItemDef, buy_rate: f32) -> i32 // What one unit costs the player. At least $1.
pub fn sell_price(def: &ItemDef, sell_rate: f32) -> i32 // What the trader pays for one unit. At least $1, or 0 when the trader never buys it
pub fn buy_price_now(stock: &TraderStock, def: &ItemDef, buy_rate: f32) -> i32 // What the player pays for one unit from this shelf: base price x supply and demand multiplier.
pub fn sell_price_now(stock: &TraderStock, def: &ItemDef, sell_rate: f32) -> i32 // What the trader pays for one unit now: base sell price x multiplier. 0 stays 0.
pub fn buy_blocker(wallet: &Wallet, bag: &Inventory, stock: &TraderStock, id: &str, buy_rate: f32, registry: &ItemRegistry,) -> Option<BuyBlocker> // Why one unit cannot be bought right now, or None when it can.
pub fn buy(wallet: &mut Wallet, bag: &mut Inventory, stock: &mut TraderStock, id: &str, amount: u32, buy_rate: f32, registry: &ItemRegistry,) -> u32 // Buys up to amount units, as many as the stock, the wallet and the bag allow.
pub fn sell(wallet: &mut Wallet, bag: &mut Inventory, id: &str, amount: u32, sell_rate: f32, registry: &ItemRegistry,) -> u32 // Sells up to amount units from the bag. Sold items do not join trader stock.
pub fn sell_with_unloader(wallet: &mut Wallet, bag: &mut Inventory, id: &str, amount: u32, sell_rate: f32, registry: &ItemRegistry, unloader: &mut impl WeaponUnloader,) -> u32 // Sells with weapon unloader hook to return loaded rounds when selling a gun.
pub fn sell_to_trader(wallet: &mut Wallet, bag: &mut Inventory, stock: &mut TraderStock, id: &str, amount: u32, sell_rate: f32, registry: &ItemRegistry,) -> u32 // Sells to the trader at the shelf price. The sold units go back on the shelf (up to the cap),

game_camp/src/economy/supply_demand.rs
pub struct SupplyDemand { enabled: bool, min_mult: f32, max_mult: f32, sensitivity: f32, sell_cap_factor: f32 } // Supply and demand price model. Pure: stock counts and config in, numbers out.
SupplyDemand::validate(&self) -> bool // True when every number is finite and inside its allowed range.
pub fn price_multiplier(stock: u32, base: u32, cfg: &SupplyDemand) -> f32 // Price multiplier for a shelf holding `stock` of an item whose base count is `base`.
pub fn adjusted_price(base_price: i32, mult: f32) -> i32 // Applies a multiplier to a base price. 0 stays 0 (never sold). Otherwise floor, at least 1.
pub fn stock_after_sale(stock: u32, base: u32, sold: u32, cfg: &SupplyDemand) -> u32 // Stock after the player sells `sold` units to the trader. Capped at `floor(base * sell_cap_factor)`.

game_camp/src/economy/town_threat.rs
pub struct ThreatConfig { rise_rate_per_day: f64, caravan_relief: f64, overrun_at: f64, start_threat: f64 } // Threat numbers from data/town_threat.json (and the threat block of data/day_sim.json).
ThreatConfig::from_repo() -> Result<Self, String> // Reads data/town_threat.json from the repo.
ThreatConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the threat numbers.
ThreatConfig::validate(&self) -> Result<(), String> // Checks every number is finite and in range.
pub struct TownThreat { level: f64, overrun: bool } // One town's threat. `overrun` never goes back to false.
pub enum ThreatEvent { CaravanArrived, TownFell } // Something that happened to a town's threat. Shown as a one-line message.
TownThreat::start(cfg: &ThreatConfig) -> Self // A new town at the starting threat.
TownThreat::rise_one_day(&mut self, town: &str, cfg: &ThreatConfig) -> Option<ThreatEvent> // One day of growth. Overrun towns do not grow. Returns TownFell on the day the town falls.
TownThreat::caravan_arrives(&mut self, town: &str, units: u32, cfg: &ThreatConfig) -> ThreatEvent // A caravan of `units` food reached the town: its threat drops by the relief, never below 0.
TownThreat::add_threat(&mut self, delta: f64) // Adds threat (negative takes it away), never below 0. V10 W4 Z3: plague nests push it up
TownThreat::overrun(&mut self, level: f64) // Marks the town overrun (v3 W2 region link): it is overrun and its threat is `level`.
TownThreat::reclaim(&mut self, level: f64) // Frees an overrun town (V10 N6 reclaim): not overrun any more, threat set to `level`.

game_camp/src/economy/trader.rs
pub const TRADER_SAVE_ID: &str
pub struct TraderStock { qty: BTreeMap<String, u32>, order: Vec<String>, last_restock_day: i32, base_stock: Vec<StockEntry>, restock_mult: f32, supply: SupplyDemand, closed: bool, faction_price_mult: f32, faction_refuses: bool, event_price_mult: f32, event_fuel_price_mult: f32, event_restock_mult: f32 } // Per-shop stock tracking quantities and daily morning restock.
TraderStock::new(config: &EconomyConfigData) -> Self // Initializes trader stock from the given configuration, filling full stock initially.
TraderStock::from_repo() -> Result<Self, EconomyLoadError> // Loads the economy configuration from the repo and initializes trader stock.
TraderStock::from_entries(entries: &[StockEntry]) -> Self // Initializes stock from a list of stock entries.
TraderStock::set_closed(&mut self, closed: bool) // Closes or opens the shop (R95: the trader's town was overrun). A closed shop buys and sells nothing.
TraderStock::is_closed(&self) -> bool // True when the shop is closed (its town was overrun).
TraderStock::set_faction_standing(&mut self, price_mult: f32, refuses: bool) // Sets the faction standing effects: a price multiplier and whether the faction refuses to trade.
TraderStock::faction_price_mult(&self) -> f32 // The faction's price multiplier on this trader (1.0 when neutral).
TraderStock::set_event_pricing(&mut self, price_mult: f32, fuel_price_mult: f32) // V10 W6 W5: sets the world-event price multipliers (global trader prices and fuel prices).
TraderStock::set_event_restock_mult(&mut self, mult: f32) // V10 W6 W5: sets the world-event restock multiplier (trader boom gives more stock).
TraderStock::event_price_mult(&self) -> f32 // V10 W6 W5: the event price multiplier used now (1.0 when no event runs).
TraderStock::faction_refuses(&self) -> bool // True when the trader's faction refuses to trade with the player (rep at or below the floor).
TraderStock::set_restock_mult(&mut self, mult: f32) // Sets the restock multiplier (the camp's stock tier). Used by the next refill.
TraderStock::set_supply_demand(&mut self, cfg: &SupplyDemand) // Copies the supply and demand settings (the camp sets them each tick).
TraderStock::supply_demand(&self) -> &SupplyDemand // The supply and demand settings in use.
TraderStock::base_qty(&self, id: &str) -> u32 // The base (full shelf) count of an item from the config. 0 if the id is unknown.
TraderStock::price_multiplier_for(&self, id: &str) -> f32 // Price multiplier for one item from its shelf (1.0 for unknown items), times the
TraderStock::receive(&mut self, id: &str, units: u32) // Puts `units` sold by the player back on the shelf, up to the cap.
TraderStock::last_restock_day(&self) -> i32 // The in-game day of the last refill (0 before the first one).
TraderStock::order(&self) -> &[String] // Item ids in the order their config lists them.
TraderStock::qty(&self, id: &str) -> u32 // How many of an item the shop holds in stock.
TraderStock::take(&mut self, id: &str, count: u32) -> bool // Takes units off the shelf. Returns true if the quantity was taken, false if insufficient.
TraderStock::tick(&mut self, day: i32, hour: u32, restock_hour: u32) // Refills stock to full when the hour has reached restock_hour and day > last_restock_day.
TraderStock::tick_with_config(&mut self, day: i32, hour: u32, config: &EconomyConfigData) // Helper for tick using the restock_hour from EconomyConfigData.
TraderStock::fill_all(&mut self) // Refills all item quantities back to their base stock counts.
TraderStock::to_save(&self) -> serde_json::Value // Serializes stock using Godot save keys ("qty" object and "restockDay" integer).
TraderStock::from_save(&mut self, data: &serde_json::Value) // Restores stock from Godot save data.
TraderStock::from_save_value(data: &serde_json::Value, config: &EconomyConfigData) -> Self // Creates a TraderStock instance from configuration and Godot save data.

game_camp/src/economy/wallet.rs
pub struct Wallet { dollars: i32 } // The player's cash wallet.
Wallet::new(start_dollars: i32) -> Self // Creates a wallet with the specified starting cash.
Wallet::dollars(&self) -> i32 // Current dollar balance.
Wallet::set(&mut self, value: i32) // Explicitly sets the dollar balance (clamped to at least 0).
Wallet::add(&mut self, amount: i32) // Adds cash to the wallet.
Wallet::try_spend(&mut self, amount: i32) -> bool // Attempts to spend cash (all-or-nothing). Returns false if balance is insufficient.
Wallet::take_all(&mut self) -> i32 // Empties the wallet completely and returns the amount taken (death penalty hook).
Wallet::to_save(&self) -> serde_json::Value // Serializes wallet state using Godot save keys.
Wallet::from_save(&mut self, data: &serde_json::Value) // Restores wallet state from Godot save data.
Wallet::from_save_value(data: &serde_json::Value) -> Self // Creates a Wallet instance directly from Godot save data.

game_camp/src/endgame/config.rs
pub enum BoonKind { Item, XpPercent, Dog } // What a boon gives on the next New Game.
pub struct BoonDef { id: String, label: String, kind: BoonKind } // One small reward unlocked by an ending.
pub struct EndingDef { id: String, title: String, text: String, boon: BoonDef } // One victory path and the screen it shows.
pub struct EndgameConfig { rescue_choice: String, rebuild_towns: u32, purge_bosses: u32, endings: Vec<EndingDef> } // Shape of `data/endgame.json`.
EndgameConfig::from_json(raw: &str) -> Result<Self, String> // Parses and checks the JSON text.
EndgameConfig::from_repo() -> Result<Self, String> // Reads the repo's `data/endgame.json`.
EndgameConfig::validate(&self) -> Result<(), String> // Checks ids are unique and the numbers are usable.
EndgameConfig::ending(&self, id: &str) -> Option<&EndingDef> // The ending with this id.

game_camp/src/endgame/legacy.rs
pub const LEGACY_FILE: &str // File name of the legacy file inside the save folder.
pub struct Legacy { unlocked: BTreeSet<String> }
Legacy::new() -> Self
Legacy::load(path: &Path) -> Self // Reads the file. A missing or damaged file gives an empty legacy.
Legacy::save(&self, path: &Path) -> std::io::Result<()> // Writes the file through a temp file so a crash never leaves half a file.
Legacy::unlock_for_ending(&mut self, cfg: &EndgameConfig, ending_id: &str) -> bool // Unlocks the boon of `ending_id`. Returns true when it was not unlocked before.
Legacy::offers<'a>(&self, cfg: &'a EndgameConfig) -> Vec<&'a BoonDef> // The unlocked boons to pick from on the New Game screen, in config order.

game_camp/src/endgame/mod.rs
pub mod config
pub mod legacy
pub mod progress
pub mod screen
pub mod start_boon
pub mod state

game_camp/src/endgame/progress.rs
pub struct EndgameProgress { story_choice: Option<String>, towns_reclaimed: u32, camp_tier: u8, camp_max_tier: u8, nests_destroyed: u32, nests_total: u32, bosses_killed: u32, reached_heart: bool } // The numbers the endings look at, gathered by the game each frame or day.
pub fn ending_met(id: &str, cfg: &EndgameConfig, p: &EndgameProgress) -> bool // True when the ending `id` is met. Unknown ids are never met.
pub fn reached_endings(cfg: &EndgameConfig, p: &EndgameProgress) -> Vec<String> // Ids of every ending met right now, in config order.

game_camp/src/endgame/screen.rs
pub struct EndgameStats { days: u32, kills: u32, towns: u32 } // Run numbers shown on the ending screen.
pub struct EndingScreen { title: String, text: String, stats: Vec<String>, button: String } // Everything the ending screen shows.
pub fn ending_screen(def: &EndingDef, stats: &EndgameStats) -> EndingScreen // Builds the screen for one ending.

game_camp/src/endgame/start_boon.rs
pub struct StartBoon { items: Vec<(String, u32)>, xp_percent: f32, dog: bool } // The start bonuses of one picked boon.
pub fn start_boon(def: &BoonDef) -> StartBoon // Turns a picked boon into its start bonuses.

game_camp/src/endgame/state.rs
pub const SAVE_ID: &str // Save key of the endings in `systems.extra`.
pub struct EndgameState { reached: BTreeSet<String> }
EndgameState::new() -> Self
EndgameState::is_reached(&self, ending_id: &str) -> bool
EndgameState::reached_list(&self) -> Vec<String> // Sorted ids of the endings reached so far.
EndgameState::update(&mut self, cfg: &EndgameConfig, progress: &EndgameProgress) -> Vec<String> // Marks every ending met by `progress`. Returns only the ids that are new this time,
EndgameState::to_save(&self) -> Value
EndgameState::from_save(&mut self, value: &Value) -> Result<(), String> // Restores the endings. A damaged value resets them to none and returns Err.

game_camp/src/factions/config.rs
pub struct FactionDef { id: String, name: String, color: String, start_rep: i32 } // One faction in data/factions.json.
pub struct RepTierDef { min_rep: i32, name: String, price_mult: f32 } // One reputation tier: a minimum rep and the trader price multiplier it gives.
pub struct FactionsConfig { rep_min: i32, rep_max: i32, refuse_at_or_below: i32, tiers: Vec<RepTierDef>, factions: Vec<FactionDef>, traders: BTreeMap<String, String>, towns: BTreeMap<String, String>, guild_faction: String, guild_job_rep: i32, sell_rep: i32, npc_kill_rep: i32, default_faction: String } // Shape of data/factions.json.
pub enum FactionsLoadError { Io, Parse, Validation }
FactionsConfig::from_repo() -> Result<Self, FactionsLoadError> // Reads data/factions.json from the repo.
FactionsConfig::load(path: &Path) -> Result<Self, FactionsLoadError> // Reads a factions.json file at `path`.
FactionsConfig::from_json(text: &str) -> Result<Self, FactionsLoadError> // Parses factions.json text and checks it.
FactionsConfig::validate(&self) -> Result<(), String> // True when every number and reference makes sense.
FactionsConfig::faction(&self, id: &str) -> Option<&FactionDef> // One faction by id.
FactionsConfig::tier_for(&self, rep: i32) -> Option<&RepTierDef> // The tier for a rep value: the highest minRep that is not above `rep`, else the lowest tier.
FactionsConfig::faction_for_trader(&self, trader_id: &str) -> &str // The faction of a trader ("camp_trader", ...). Falls back to defaultFaction.
FactionsConfig::faction_for_town(&self, town_id: &str) -> &str // The faction of a town ("halden", ...). Falls back to defaultFaction.
FactionsConfig::clamp_rep(&self, rep: i32) -> i32 // Clamps a rep value into repMin..=repMax.

game_camp/src/factions/mod.rs

game_camp/src/factions/save.rs
FactionState::to_save(&self) -> Value // Writes the standings as `{ "rep": { "<faction>": <rep>, ... } }`.
FactionState::from_save(&mut self, value: &Value, config: &FactionsConfig) -> Result<(), String> // Restores the standings, clamping them and adding factions a save does not have.

game_camp/src/factions/state.rs
pub const FACTIONS_SAVE_ID: &str // Save id of the faction standings (`extra["factions"]`).
pub const CAMP_TRADER_ID: &str // The trader id of the camp shop (data/factions.json traders).
pub struct TraderStanding { faction_id: String, rep: i32, tier: String, price_mult: f32, refuses: bool } // What one trader's faction standing means right now.
pub struct FactionState { rep: BTreeMap<String, i32> } // Reputation with every faction, clamped to repMin..=repMax. Saved under "factions".
FactionState::new(config: &FactionsConfig) -> Self // Fresh standings: every faction at its startRep.
FactionState::ensure(&mut self, config: &FactionsConfig) // Adds any faction a save does not have yet (old saves) at its start rep.
FactionState::rep(&self, faction_id: &str) -> i32 // Current rep with a faction (0 for an unknown id).
FactionState::set_rep(&mut self, faction_id: &str, value: i32, config: &FactionsConfig) // Sets a rep, clamped to the config range.
FactionState::add_rep(&mut self, faction_id: &str, delta: i32, config: &FactionsConfig) -> i32 // Adds (or subtracts) rep, clamped to the config range. Returns the new value.
FactionState::entries(&self) -> impl Iterator<Item = (&str, i32)> // Every saved standing, for saving and display.
FactionState::tier<'a>(&self, faction_id: &str, config: &'a FactionsConfig) -> Option<&'a RepTierDef> // The rep tier of a faction right now.
FactionState::tier_name<'a>(&self, faction_id: &str, config: &'a FactionsConfig) -> &'a str // The tier's display name ("Neutral" when no tier matches).
FactionState::price_multiplier(&self, faction_id: &str, config: &FactionsConfig) -> f32 // Price multiplier from the faction's tier (1.0 when no tier matches).
FactionState::refuses(&self, faction_id: &str, config: &FactionsConfig) -> bool // True when the faction's rep is at or below the refusal floor: its traders will not trade.
FactionState::standing_for_trader(&self, trader_id: &str, config: &FactionsConfig) -> TraderStanding // The standing summary for one trader.
FactionState::on_guild_job(&mut self, config: &FactionsConfig) -> i32 // A finished guild job raises the guild faction's rep. Returns the new rep.
FactionState::on_npc_killed(&mut self, faction_id: &str, config: &FactionsConfig) -> i32 // Killing a faction's NPC lowers its rep. Returns the new rep.
FactionState::on_sold_to_trader(&mut self, trader_id: &str, config: &FactionsConfig) -> i32 // Selling to a faction's trader raises its rep a little. Returns the new rep.

game_camp/src/farming/actions.rs
FarmManager::till(&mut self, position: Vec3) -> Result<String, TillError> // Tills a new bed at position on flat ground.
FarmManager::till_with_surface(&mut self, position: Vec3, normal: Vec3, inventory: Option<&Inventory>, mut skills: Option<&mut SkillSystem>,) -> Result<String, TillError> // Tills a new bed with explicit ground normal, optional hoe check in inventory, and XP reward.
FarmManager::seed_crop_in<'a>(cfg: &'a FarmConfigData, inventory: &Inventory) -> Option<&'a CropDef> // The first crop in config whose seed item the bag carries, or None.
FarmManager::action_for(&self, plot: &PlotRecord, inventory: &Inventory) -> PlotAction // The action E does at this bed for this inventory state.
FarmManager::prompt_for(&self, plot: &PlotRecord, inventory: &Inventory) -> String // Prompt text displayed for the current action at this plot.
FarmManager::plant(&mut self, plot_id: &str, inventory: &mut Inventory, mut skills: Option<&mut SkillSystem>,) -> Result<String, String> // Plants seeds into a tilled bed.
FarmManager::water(&mut self, plot_id: &str, mut skills: Option<&mut SkillSystem>,) -> Result<(), String> // Waters a bed, consuming one charge from the can.
FarmManager::harvest<F>(&mut self, plot_id: &str, inventory: &mut Inventory, mut skills: Option<&mut SkillSystem>, mut rng: F,) -> Result<u32, String> where F: FnMut() -> f64, // Harvests a ripe crop, rolling seed back and granting XP.
FarmManager::clear(&mut self, plot_id: &str) -> Result<(), String> // Clears a dead or empty bed.
FarmManager::act(&mut self, plot_id: &str, inventory: &mut Inventory, skills: Option<&mut SkillSystem>,) -> Result<(), String> // Performs the appropriate action on a plot using the player's inventory and internal RNG.
FarmManager::act_with_rng<F>(&mut self, plot_id: &str, inventory: &mut Inventory, skills: Option<&mut SkillSystem>, rng: F,) -> Result<(), String> where F: FnMut() -> f64, // Performs the appropriate action on a plot with an explicit RNG closure.
FarmManager::refill_can(&mut self, inventory: &mut Inventory) -> bool // Refills the watering can to full using one water bottle from the inventory.

game_camp/src/farming/config.rs
pub struct FarmXpData { till: f32, plant: f32, water: f32, harvest: f32 } // Farming XP gained for each player action.
pub struct FarmConfigData { till_range: f32, till_spacing: f32, water_window_hours: f32, dry_hours_to_die: f32, can_capacity: u32, trample_per_pass: f32, trample_half_size: f32, seed_back_chance: f32, yield_bonus_levels: Vec<u32>, xp: FarmXpData, camp_plots: Vec<[f32; 2]>, crops: Vec<CropDef> } // Shape of data/farming.json: rules parameters, camp beds, and crop types.
FarmConfigData::try_crop(&self, id: &str) -> Option<&CropDef> // The crop with this id, or None when unknown.
pub enum FarmLoadError { Io, Parse, Validation }
pub struct FarmConfig // Loader and validator for data/farming.json.
FarmConfig::from_repo() -> Result<FarmConfigData, FarmLoadError> // Loads and validates configuration from the repo's data/farming.json.
FarmConfig::load(path: &Path) -> Result<FarmConfigData, FarmLoadError> // Reads and validates a farming.json file at `path`.
FarmConfig::from_json(text: &str) -> Result<FarmConfigData, FarmLoadError> // Parses farming.json text and validates the configuration.
FarmConfig::validate(data: &FarmConfigData) -> Result<(), FarmLoadError> // Validates farming configuration ranges and crop values.

game_camp/src/farming/def.rs
pub enum CropStage { Sprout, Young, Ripe } // How far a crop has grown. Picks which of the three models is shown.
CropStage::index(&self) -> usize // Zero-based stage index: 0 for Sprout, 1 for Young, 2 for Ripe.
CropStage::name(&self) -> &'static str // Lowercase stage name matching model suffix ("sprout", "young", "ripe").
pub struct CropDef { id: String, name: String, seed: String, product: String, yield_count: u32, grow_days: f32, model: String } // One crop line from data/farming.json: its seed, what it gives and how long it takes.
CropDef::total_hours(&self) -> f64 // Watered growing hours needed to ripen.
CropDef::stage_model(&self, stage: CropStage) -> String // Model name for a given crop stage: <model>_<stage>.
pub enum PlotAction { None, Plant, Water, Harvest, Clear } // What E does at a bed. Chosen from the bed's state and the bag; only one per press.
pub enum TillError { TooCloseToAnotherBed, GroundTooSteep, NoHoe, NoGround, FacingInvalid } // Reason why tilling a spot failed.
TillError::as_str(&self) -> &'static str
pub struct PlotView { id: String, position: glam::Vec3, camp: bool, crop_id: Option<String>, stage_index: Option<usize>, stage_model: Option<String>, watered: bool, dead: bool } // Output per plot for rendering: position, crop id, stage index, stage model name, watered, dead.

game_camp/src/farming/manager.rs
pub struct FarmManager { config: FarmConfigData, plots: Vec<PlotRecord>, charges: u32, synced_hours: f64, next_id: u32, camp_checked: bool, rng: DotnetRandom, on_bed: HashMap<u64, String>, worker_boost: f32 } // Owns every bed, the growth clock, charges, and farming rules.
FarmManager::new(config: FarmConfigData) -> Self // Creates a new FarmManager with the given configuration.
FarmManager::from_repo() -> Result<Self, FarmLoadError> // Loads configuration from data/farming.json in the repo.
FarmManager::with_seed(config: FarmConfigData, seed: i32) -> Self // Creates a new FarmManager with fixed random seed.
FarmManager::set_rng_seed(&mut self, seed: i32)
FarmManager::plots(&self) -> &[PlotRecord]
FarmManager::charges(&self) -> u32
FarmManager::synced_hours(&self) -> f64
FarmManager::config(&self) -> &FarmConfigData
FarmManager::find(&self, id: &str) -> Option<&PlotRecord> // Finds a plot by id.
FarmManager::find_mut(&mut self, id: &str) -> Option<&mut PlotRecord> // Finds a plot by id (mutable).
FarmManager::add_plot(&mut self, plot: PlotRecord) // Adds a plot to the manager.
FarmManager::new_id(&mut self, prefix: &str) -> String // Generates a fresh unique plot id.
FarmManager::ensure_camp_plots(&mut self, sites: &[world::SettlementSite]) // Creates the camp's fixed four beds once per camp site.
FarmManager::now_hours(day: i32, hour: f32) -> f64 // Calculates absolute in-game hours from day and hour (day 1 at 00:00 = 0).
FarmManager::sync(&mut self, now_hours: f64, growth_bonus: f32) // Brings every bed up to current in-game hour, one whole hour at a time.
FarmManager::sync_rate(&mut self, now_hours: f64, growth_bonus: f32, season_growth: f32) // Like [`Self::sync`], with a season growth multiplier on the hourly rate
FarmManager::sync_clock(&mut self, clock: &world::time::Clock, skills: Option<&SkillSystem>) // Syncs growth using the game clock and player's farming skills.
FarmManager::sync_clock_season(&mut self, clock: &world::time::Clock, skills: Option<&SkillSystem>, season_growth: f32,) // Syncs growth using the game clock, farming skills and the season growth multiplier
FarmManager::set_worker_boost(&mut self, boost: f32) // Growth multiplier from the camp farm workers (V10 PG); 1.0 = no workers.
FarmManager::step_hour(&mut self, hour: f64, rate: f64) // Steps a single hour for all plots directly.
FarmManager::plot_view(&self, plot: &PlotRecord) -> PlotView // Output view of one plot for visual rendering.
FarmManager::plot_views(&self) -> Vec<PlotView> // Output views of all plots.
FarmManager::to_save(&self) -> serde_json::Value // Serializes farming state to Godot save dictionary format.
FarmManager::from_save(&mut self, data: &serde_json::Value) -> Result<(), String> // Deserializes farming state from Godot save dictionary format.

game_camp/src/farming/mod.rs

game_camp/src/farming/record.rs
pub struct PlotRecord { id: String, position: Vec3, camp: bool, crop: Option<String>, growth: f64, dry_hours: f64, watered_at: f64, dead: bool } // The state of one bed: position, crop planted, growth hours, and watering status.
PlotRecord::new(id: impl Into<String>, position: Vec3) -> Self
PlotRecord::chunk(&self) -> IVec2 // The chunk this bed lies in (same 64 m grid as world chunks).
PlotRecord::is_watered(&self, now: f64, window_hours: f64) -> bool // Whether this plot currently counts as watered at in-game hour `now`.
PlotRecord::stage(&self, cfg: &FarmConfigData) -> Option<CropStage> // Crop stage if a valid crop is planted.
PlotRecord::stage_index(&self, cfg: &FarmConfigData) -> Option<usize> // Zero-based stage index (0: Sprout, 1: Young, 2: Ripe) if a valid crop is planted.
PlotRecord::stage_model(&self, cfg: &FarmConfigData) -> Option<String> // Stage model name if a valid crop is planted (e.g. "wheat_sprout").
PlotRecord::clear(&mut self) // Resets the plot back to empty tilled soil.

game_camp/src/farming/rules.rs
pub struct FarmRules // Pure farming rules: stages, watering, yield, spacing, and ground checks.
FarmRules::stage_of(growth: f64, total_hours: f64) -> CropStage // Sprout until a third of the growing time, young until ripe, then ripe.
FarmRules::is_watered(now: f64, watered_at: f64, window_hours: f64) -> bool // A bed watered at watered_at keeps growing until watered_at + window (in hours).
FarmRules::yield_for(base_yield: u32, farming_level: u32, bonus_levels: &[u32]) -> u32 // Base yield plus one for each farming level in bonus_levels reached by the player.
FarmRules::yield_with_bonus(base_yield: u32, farming_level: u32, bonus_levels: &[u32], crop_yield_bonus: f32,) -> u32 // Harvest yield after applying milestone levels and the `farming.cropYield` skill bonus.
FarmRules::spot_is_free<'a>(spot: Vec3, others: impl IntoIterator<Item = &'a Vec3>, spacing: f32,) -> bool // True when spot is at least spacing metres from every other bed centre (flat XZ distance).
FarmRules::is_flat(normal: Vec3) -> bool // Ground normal Y this close to straight up is flat enough to till (~23 degrees max).
FarmRules::passes(roll: f64, chance: f64) -> bool // roll is in [0, 1). A roll under chance passes.

game_camp/src/farming/save.rs
pub const SAVE_ID: &str // Godot save ID for the farming system.
pub fn to_save_plot(plot: &PlotRecord) -> Value // Serializes one PlotRecord to a Godot-compatible dictionary.
pub fn from_save_plot(data: &Value) -> Result<PlotRecord, String> // Deserializes one PlotRecord from a Godot save dictionary.
pub fn to_save_manager(manager: &FarmManager) -> Value // Serializes the entire FarmManager state into Godot save JSON format.
pub fn from_save_manager(manager: &mut FarmManager, data: &Value) -> Result<(), String> // Deserializes and loads FarmManager state from Godot save JSON format.

game_camp/src/farming/trample.rs
FarmManager::has_vulnerable_crops(&self) -> bool // True when any field bed has a planted crop (camp beds are immune).
FarmManager::bed_under(&self, point: Vec3, half: f32) -> Option<&PlotRecord> // The bed whose square (half-size metres each way in XZ) holds this point, or None.
FarmManager::trample_check<F>(&mut self, walkers: impl IntoIterator<Item = (u64, Vec3)>, mut rng: F,) -> Vec<String> where F: FnMut() -> f64, // Checks moving entities (zombies/animals) over plots. Returns list of trampled plot IDs.
FarmManager::trample_step(&mut self, walkers: impl IntoIterator<Item = (u64, Vec3)>) -> Vec<String> // Trample check using manager's internal RNG.

game_camp/src/furniture/chests.rs
pub struct ChestSupply<'a> { at: Vec3, items: &'a Inventory } // One chest: where it stands and what it holds.
pub fn nearby_chests<'a>(bench: Vec3, range_m: f32, chests: impl IntoIterator<Item = ChestSupply<'a>>,) -> Vec<ChestSupply<'a>> // The chests within `range_m` of the bench, nearest first is not needed: order is kept.
pub fn total_count(item: &str, bag: Option<&Inventory>, chests: &[ChestSupply<'_>]) -> u32 // How many of `item` the bag and the chests hold together.

game_camp/src/furniture/comfort.rs
pub fn comfort_at(at: Vec3, radius_m: f32, base: &BaseState, cfg: &FurnitureConfig) -> u32 // Comfort points from furniture within `radius_m` of `at`, capped at `maxComfort`.

game_camp/src/furniture/config.rs
pub const FURNITURE_PREFIX: &str // Every furniture part id starts with this prefix.
pub struct FurnitureDef { name: String, category: String, height: f32, hp: f32, cost: BTreeMap<String, u32>, blocks_zombies: bool, comfort: u32, storage_slots: u32 } // One placeable furniture piece.
pub struct FurnitureConfig { nearby_chest_range_m: f32, comfort_radius_m: f32, max_comfort: u32, pieces: BTreeMap<String, FurnitureDef> } // Everything in `data/furniture.json`.
FurnitureConfig::shared() -> &'static Self // The process-wide cached config (defaults when the file is broken).
FurnitureConfig::from_repo() -> Result<Self, String> // Reads `data/furniture.json` from the repository root.
FurnitureConfig::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a furniture.json file at `path`.
FurnitureConfig::from_json(text: &str) -> Result<Self, String> // Parses furniture.json text and checks it.
FurnitureConfig::validate(&self) -> Result<(), String> // Rejects data that would make furniture do nothing or crash later.
FurnitureConfig::get(&self, part_id: &str) -> Option<&FurnitureDef> // The piece with this part id, if any.
FurnitureConfig::pieces(&self) -> impl Iterator<Item = (&str, &FurnitureDef)> // Every piece, in part id order.
FurnitureConfig::len(&self) -> usize // Number of furniture pieces.
FurnitureConfig::is_empty(&self) -> bool // True when the data has no pieces.
FurnitureConfig::is_furniture(&self, part_id: &str) -> bool // True when `part_id` is a furniture piece.
FurnitureConfig::comfort(&self, part_id: &str) -> u32 // Comfort points of a piece (0 for anything else).
FurnitureConfig::storage_slots(&self, part_id: &str) -> u32 // Storage slots of a piece (0 for anything else).
FurnitureConfig::is_storage(&self, part_id: &str) -> bool // True when the piece adds camp bank storage.
FurnitureConfig::bank_slots<'a>(&self, part_ids: impl IntoIterator<Item = &'a str>) -> usize // Every storage piece's bank slots, for `part_id`s placed anywhere.
FurnitureConfig::merge_into_build_parts(&self, parts: &mut HashMap<String, BuildPartDef>) // Adds every piece to a build config's part map, so the build mode can place them.

game_camp/src/furniture/mod.rs

game_camp/src/guild/board.rs
pub enum GuildAcceptError { NotFound, LimitReached } // Error when accepting a task from the board.
pub enum GuildClaimError { NotFound, NotFinished } // Error when claiming a completed task's reward.
pub struct GuildBoard { max_offered: usize, max_active: usize, offered: Vec<GuildTask>, active: Vec<GuildTask>, completed_ids: Vec<String> } // The guild board holding offered and active tasks.
GuildBoard::new(max_offered: usize, max_active: usize) -> Self // Creates a new guild board with specified offered and active limits.
GuildBoard::offered(&self) -> &[GuildTask] // Tasks currently open on the board for acceptance.
GuildBoard::active(&self) -> &[GuildTask] // Tasks currently accepted and in progress.
GuildBoard::completed_ids(&self) -> &[String] // IDs of tasks claimed and completed.
GuildBoard::set_offered(&mut self, mut tasks: Vec<GuildTask>) // Sets the offered tasks, truncating to `max_offered`.
GuildBoard::accept(&mut self, id: &str) -> Result<GuildTask, GuildAcceptError> // Accepts an offered task onto the active list up to `max_active`.
GuildBoard::abandon(&mut self, id: &str) -> bool // Abandons an active task without penalty. Returns true if removed.
GuildBoard::claim(&mut self, id: &str) -> Result<GuildReward, GuildClaimError> // Claims rewards for a finished active task.
GuildBoard::on_kill(&mut self, zombie_type: &str, in_city: bool) -> usize // Advances kill tasks when a zombie kill occurs. Returns count of advanced tasks.
GuildBoard::on_item_delivered(&mut self, item_id: &str, item_count: u32) -> usize // Advances fetch tasks when items are delivered. Returns count of advanced tasks.
GuildBoard::on_place_reached(&mut self, place_name: &str) -> usize // Advances explore tasks when a named place is reached. Returns count of advanced tasks.
GuildBoard::on_poi_cleared(&mut self, poi_id: &str) -> usize // Advances clear tasks when a POI is cleared. Returns count of advanced tasks.

game_camp/src/guild/companion/ai_config.rs
pub struct UtilityWeights { protect: f32, retreat: f32, heal: f32, reload: f32, cover: f32, combat: f32 } // Utility scoring weights for the six companion tactical intentions.
pub struct RoleMultipliers { fighter: UtilityWeights, guard: UtilityWeights, scavenger: UtilityWeights } // Per-role multipliers applied to utility scores.
RoleMultipliers::for_role(&self, role: RecruitRole) -> &UtilityWeights // Returns the multiplier set for `role`.
pub struct CompanionAiConfig { mag_size: u32, initial_reserve_ammo: u32, low_ammo_fraction: f32, ranged_range_m: f32, ranged_cooldown_s: f32, ranged_damage_multiplier: f32, reload_duration_s: f32, initial_medkits: u32, heal_duration_s: f32, heal_amount_fraction: f32, heal_threshold_fraction: f32, heal_safe_distance_m: f32, retreat_threshold_fraction: f32, retreat_danger_radius_m: f32, protect_player_radius_m: f32, protect_player_low_hp_fraction: f32, cover_search_radius_m: f32, cover_safe_offset_m: f32, hysteresis_bonus: f32, bubble_duration_s: f32, bubble_fade_s: f32, speaker_cooldown_s: f32, global_cooldown_s: f32, utility_weights: UtilityWeights, role_multipliers: RoleMultipliers } // Smart companion AI and ammo/heal/cover tuning loaded from `data/companion_ai.json`.
CompanionAiConfig::load_from_file(path: &Path) -> Result<Self, String> // Loads `data/companion_ai.json` from `path`.
CompanionAiConfig::from_repo() -> Result<Self, String> // Loads `data/companion_ai.json` via `paths::repo_path`.

game_camp/src/guild/companion/bt.rs
pub enum CompanionBtAction { IsNotDowned, IsIntent, ExecuteRetreat, ExecuteProtect, ExecuteHeal, ExecuteReload, ExecuteCover, ExecuteCombatOrOrder } // Leaf actions evaluated by the companion `bonsai-bt` behavior tree.
pub struct CompanionBtBlackboard { downed: bool, intent: CompanionIntent, chosen_action: CompanionIntent, reload_done: bool, heal_done: bool, in_cover: bool } // Blackboard shared across nodes during a single companion BT tick.
pub fn build_companion_bt() -> BT<CompanionBtAction, CompanionBtBlackboard> // Builds the reactive `bonsai-bt` behavior tree for a companion.
pub fn step_companion_bt(bt: &mut BT<CompanionBtAction, CompanionBtBlackboard>, downed: bool, intent: CompanionIntent, in_cover: bool, dt: f32,) -> CompanionIntent // Advances the companion's `bonsai-bt` tree by `dt` seconds and returns the chosen tactical action.

game_camp/src/guild/companion/config.rs
pub struct CompanionConfig { walk_speed: f32, run_speed: f32, run_distance: f32, follow_distance: f32, follow_spread: f32, teleport_distance: f32, fight_range: f32, attack_range: f32, attack_cooldown: f32, guard_radius: f32, guard_leash: f32, patrol_pause_seconds: f32, retarget_seconds: f32, heal_per_second: f32, recover_health_fraction: f32, scavenger_flee_range: f32, damage: HashMap<RecruitRole, f32>, damage_per_level: f32, damage_taken_multiplier: HashMap<RecruitRole, f32>, order_range_m: f32, stay_back_distance: f32, recruit_revive_reach_m: f32 } // Companion movement, combat, and recovery tuning loaded from `data/companions.json`.
CompanionConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses companion configuration from JSON text.
CompanionConfig::from_repo() -> Result<Self, std::io::Error> // Loads `data/companions.json` via `paths::repo_path`.

game_camp/src/guild/companion/cover.rs
pub fn find_cover_point(member_pos: Vec3, threat_pos: Vec3, search_radius: f32, safe_offset: f32, cover_candidates: &[Vec3], physics: Option<&PhysicsWorld>,) -> Option<Vec3> // Finds a nearby cover position that blocks line-of-sight to `threat_pos`.
pub fn has_cover_from(spot: Vec3, threat_pos: Vec3, physics: Option<&PhysicsWorld>) -> bool // Returns true when static geometry blocks line-of-sight between `spot` and `threat_pos`.

game_camp/src/guild/companion/geometry.rs

game_camp/src/guild/companion/guard_post.rs

game_camp/src/guild/companion/lines.rs
pub enum FactValue { Bool, Num, Text } // Typed fact value stored in a [`FactMap`] and compared by [`DialogCriterion`].
pub enum CriterionOp { Eq, Ne, Lt, Lte, Gt, Gte } // Comparison operator for a rule criterion.
pub struct DialogCriterion { key: String, op: CriterionOp, value: FactValue } // Single fact predicate in a [`DialogRule`].
DialogCriterion::matches(&self, facts: &FactMap) -> bool // Returns true when `facts` satisfies this criterion.
pub struct DialogRule { id: String, criteria: Vec<DialogCriterion>, responses: Vec<String>, priority: i32, cooldown_s: f32 } // One context dialog rule loaded from `data/companion_lines.json`.
pub struct CompanionLinesConfig { rules: Vec<DialogRule> } // Full set of context line rules loaded from `data/companion_lines.json`.
CompanionLinesConfig::load_from_file(path: &Path) -> Result<Self, String> // Loads `data/companion_lines.json` from `path`.
CompanionLinesConfig::from_repo() -> Result<Self, String> // Loads `data/companion_lines.json` via `paths::repo_path`.
pub struct FactMap { facts: HashMap<String, FactValue> } // Key-value fact table for one dialog query.
FactMap::new() -> Self
FactMap::set_text(&mut self, key: impl Into<String>, value: impl Into<String>)
FactMap::set_num(&mut self, key: impl Into<String>, value: f32)
FactMap::set_bool(&mut self, key: impl Into<String>, value: bool)
FactMap::get(&self, key: &str) -> Option<&FactValue>
pub struct DialogSpeakerState { speaker_cooldown: f32, rule_cooldowns: HashMap<String, f32>, response_cursor: usize } // Per-companion cooldown and response rotation state.
DialogSpeakerState::tick(&mut self, dt: f32) // Advances speaker and per-rule cooldowns by `dt` seconds.
pub struct MatchedLine { rule_id: String, text: String, score: i32 } // Result of a matching context line query.
pub fn select_best_line(cfg: &CompanionLinesConfig, facts: &FactMap, speaker: &mut DialogSpeakerState, speaker_cooldown_s: f32,) -> Option<MatchedLine> // Selects the highest-specificity matching rule that is off cooldown (Elan Ruskin rule scoring).

game_camp/src/guild/companion/mod.rs
pub mod ai_config
pub mod bt
pub mod cover
pub mod lines
pub mod order_keys
pub mod utility

game_camp/src/guild/companion/order_hold.rs

game_camp/src/guild/companion/order_keys.rs
pub fn next_order(current: RecruitOrder) -> RecruitOrder // Next order when the squad key is pressed: Follow, Hold, Stay back, then Follow again.
pub fn cycles(order: RecruitOrder) -> bool // Whether the squad key changes a recruit with this order (Stay and Guard are left alone).
pub fn order_message(order: RecruitOrder, count: usize) -> String // HUD message after the squad key, e.g. "Squad: Hold here (3 recruits)".
pub fn order_label(state: RecruitState) -> &'static str // Short label for a recruit's state, as shown in the camp and team HUD.
pub fn in_order_range(dist_m: f32, cfg: &CompanionConfig) -> bool // Whether a recruit at `dist_m` metres counts as "nearby" for the squad key (`orderRangeM`).

game_camp/src/guild/companion/smart_step.rs

game_camp/src/guild/companion/smart_step/execute.rs

game_camp/src/guild/companion/squad.rs
pub struct CompanionSquad { cfg: CompanionConfig, ai_cfg: CompanionAiConfig, lines_cfg: CompanionLinesConfig, global_speech_cooldown: f32, members: Vec<MemberBody>, positions_scratch: Vec<(Vec3, bool)>, spawn_overrides: Vec<(String, Vec3)>, guard_anchor: Option<Vec3> } // Runtime controller holding one body per hired guild teammate.

game_camp/src/guild/companion/squad/health.rs
CompanionSquad::damage(&mut self, id: &str, amount: f32, events: &mut Vec<CompanionEvent>) // Inflicts damage scaled by the teammate's role multiplier; downs the teammate at 0 health.
CompanionSquad::on_morning(&mut self, camp: Vec3, events: &mut Vec<CompanionEvent>) // Recovers all downed teammates at their camp slots with `recoverHealthFraction` health.
CompanionSquad::revive(&mut self, id: &str, events: &mut Vec<CompanionEvent>) -> bool // R59: a recruit revives a downed teammate in place at `recoverHealthFraction` health.
CompanionSquad::saved_health(&self, id: &str) -> Option<u32> // Health to store back on the recruit, always at least 1 so it never becomes Dead.
CompanionSquad::set_health(&mut self, id: &str, health: u32) // Sets a teammate's runtime health directly (e.g. from healing items or save restore).

game_camp/src/guild/companion/squad/query.rs
CompanionSquad::targets(&self, out: &mut Vec<(String, Vec3)>) // Writes living (non-downed) teammate positions that zombies may target into `out`.
CompanionSquad::hold_here(&mut self, id: &str, at: Vec3) // R59: sets the Hold point (runtime only) for a teammate.
CompanionSquad::draws(&self) -> impl Iterator<Item = CompanionDraw> + '_ // Iterator of draw snapshots for all hired teammates.
CompanionSquad::active_nav_paths(&self, out: &mut Vec<Vec<Vec3>>) // Collects active navmesh polylines of moving companions for F1 debug display.
CompanionSquad::active_bubbles(&self) -> impl Iterator<Item = (Vec3, &str, f32)> + '_ // Active floating speech bubbles `(head_pos, text, alpha)` for living companions.
CompanionSquad::member_intent(&self, id: &str) -> Option<CompanionIntent> // Current tactical intention of a companion (R91).
CompanionSquad::member_ammo(&self, id: &str) -> Option<(u32, u32)> // Current `(mag_ammo, reserve_ammo)` of a companion (R91).
CompanionSquad::member_medkits(&self, id: &str) -> Option<u32> // Remaining medkits of a companion (R91).
CompanionSquad::set_member_ammo(&mut self, id: &str, mag: u32, reserve: u32) // Sets a companion's magazine and reserve ammo (useful for tests or resupply).
CompanionSquad::set_member_medkits(&mut self, id: &str, medkits: u32) // Sets a companion's medkit count (useful for tests or resupply).

game_camp/src/guild/companion/squad/sync.rs
CompanionSquad::new(cfg: CompanionConfig) -> Self // Creates an empty companion squad with the given configuration.
CompanionSquad::with_ai_configs(cfg: CompanionConfig, ai_cfg: CompanionAiConfig, lines_cfg: CompanionLinesConfig,) -> Self // Creates an empty companion squad with explicit AI and dialog configs (useful for deterministic tests).
CompanionSquad::set_guard_anchor(&mut self, anchor: Option<Vec3>) // R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling.
CompanionSquad::guard_anchor(&self) -> Option<Vec3> // R58: while Some, Guard-order teammates stand at this point (the camp gate) instead of patrolling.
CompanionSquad::config(&self) -> &CompanionConfig // R59: the tuning this squad runs with (ranges and timers from `companions.json`).
CompanionSquad::order_of_state(state: RecruitState) -> RecruitOrder // R59-07: the standing order a recruit state stands for (the same mapping `sync` uses).
CompanionSquad::set_spawn_position(&mut self, id: &str, position: Vec3) // Records an initial world position for a newly recruited teammate so the next `sync`
CompanionSquad::sync(&mut self, hired: &[GuildRecruit], camp: Vec3) // Adds bodies for newly hired teammates, removes dismissed ones, and applies new orders.

game_camp/src/guild/companion/targeting.rs

game_camp/src/guild/companion/tick.rs
CompanionSquad::tick(&mut self, world: &CompanionWorld<'_>, move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3, dt: f32, events: &mut Vec<CompanionEvent>,) // Advances all teammates by `dt` seconds using `move_body(from, wanted_step)` for ground/wall collision.
CompanionSquad::tick_with_nav(&mut self, world: &CompanionWorld<'_>, move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3, dt: f32, events: &mut Vec<CompanionEvent>, nav: Option<&dyn game_core::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) // Advances all teammates with optional navmesh pathfinding (`nav` + `physics` line-of-sight).
CompanionSquad::tick_smart(&mut self, world: &CompanionWorld<'_>, ctx: &CompanionContext<'_>, move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3, dt: f32, events: &mut Vec<CompanionEvent>, nav: Option<&dyn game_core::nav::NavQuery>, physics: Option<&physics::PhysicsWorld>,) // Advances all teammates with S7 smart tactical AI (utility + `bonsai-bt`) and S8 context lines.

game_camp/src/guild/companion/tick/movement.rs

game_camp/src/guild/companion/tick/phases.rs

game_camp/src/guild/companion/tuning.rs

game_camp/src/guild/companion/types.rs
pub enum CompanionAnim { Idle, Walk, Run, Attack, Downed } // Animation clip state for rendering a companion body.
pub struct CompanionTarget { id: u32, position: Vec3 } // Minimal zombie snapshot passed to [`CompanionSquad::tick`].
pub struct CompanionWorld<'a> { player: Vec3, player_forward: Vec3, camp: Vec3, zombies: &'a [CompanionTarget] } // World snapshot needed for one companion update step.
pub struct CompanionContext<'a> { smart_enabled: bool, player_health_frac: f32, is_night: bool, is_storm: bool, is_rain: bool, has_brute_near: bool, allow_ranged: bool, cover_candidates: &'a [Vec3] } // Extended world & tactical context for smart companion AI (S7) and context lines (S8).
CompanionContext<'a>::smart() -> Self // Smart mode with utility scoring, behavior tree, ranged fire, and context lines enabled.
pub enum CompanionEvent { Hit, Downed, Recovered, Revived, Spoke } // Gameplay events produced by companions during [`CompanionSquad::tick`], `damage`, or `on_morning`.
pub struct CompanionDraw { id: String, name: String, position: Vec3, yaw: f32, anim: CompanionAnim, health_fraction: f32 } // Read-only render snapshot for one hired teammate.

game_camp/src/guild/companion/utility.rs
pub enum CompanionIntent { Protect, Retreat, Heal, Reload, TakeCover, CombatOrOrder } // High-level tactical intention chosen by utility scoring and executed by the behavior tree.
pub struct UtilityInput { role: RecruitRole, order: RecruitOrder, hp_fraction: f32, mag_ammo: u32, mag_size: u32, reserve_ammo: u32, medkits: u32, nearest_zombie_dist_m: Option<f32>, nearest_zombie_to_player_dist_m: Option<f32>, player_hp_fraction: f32, has_cover_nearby: bool, in_cover: bool, current_intent: CompanionIntent, is_reloading: bool, is_healing: bool } // Snapshot of inputs used to score a companion's tactical options.
pub struct UtilityScores { protect: f32, retreat: f32, heal: f32, reload: f32, take_cover: f32, combat_or_order: f32 } // Scores for all six tactical intentions.
UtilityScores::best(self) -> CompanionIntent // Returns the highest-scoring intention.
pub fn evaluate_utility(input: &UtilityInput, cfg: &CompanionAiConfig) -> (CompanionIntent, UtilityScores) // Computes normalized utility scores for all intentions and selects the best one.

game_camp/src/guild/config.rs
pub struct GuildRankDef { id: String, name: String, min_rep: i32, max_recruits: usize, shop_tier: u32 } // Definition of a guild reputation rank.
pub struct ItemRewardDef { item_id: String, count: u32 } // Optional bonus item reward definition.
pub struct TaskTemplateDef { id: String, kind: String, title: String, zombie_type: Option<String>, in_city: Option<bool>, item_id: Option<String>, place_name: Option<String>, poi_id: Option<String>, target_range: [u32; 2], dollars_range: [i32; 2], rep_range: [i32; 2], item_reward: Option<ItemRewardDef> } // Template for generating tasks on the board.
pub struct RecruitDef { id: String, name: String, role: String, level: u32, daily_wage: u32, health: u32, hire_cost: u32 } // Recruit candidate definition in the guild roster.
pub struct ShopItemDef { item_id: String, tier: u32, price: u32, stock: u32 } // Guild shop item definition with tier, price, and daily stock.
pub enum GuildLoadError { Io, Json, NotFound } // Errors when loading guild configuration.
pub struct GuildConfig { reset_hour: f32, max_offered: usize, max_active: usize, ranks: Vec<GuildRankDef>, tasks: Vec<TaskTemplateDef>, recruits: Vec<RecruitDef>, shop: Vec<ShopItemDef> } // Root guild configuration loaded from data/guild.json.
GuildConfig::from_repo() -> Result<Self, GuildLoadError> // Loads guild configuration from data/guild.json using repository path discovery.
GuildConfig::from_file(path: &Path) -> Result<Self, GuildLoadError> // Loads guild configuration from an explicit file path.
GuildConfig::from_json(json: &str) -> Result<Self, GuildLoadError> // Parses guild configuration from a JSON string.

game_camp/src/guild/manager.rs
pub struct MorningReport { day: i32, wages: WageReport, rolled_task_count: usize } // Summary returned when the morning guild refresh occurs.
pub struct GuildManager { seed: i32, config: GuildConfig, reputation: i32, last_refresh_day: i32, board: GuildBoard, recruits: GuildRecruits, shop: GuildShop } // Central controller for all guild activities.
GuildManager::new(seed: i32, config: GuildConfig) -> Self // Creates a new guild manager from seed and configuration.
GuildManager::from_repo(seed: i32) -> Result<Self, GuildLoadError> // Loads configuration from data/guild.json and initializes GuildManager with seed.
GuildManager::seed(&self) -> i32
GuildManager::set_seed(&mut self, seed: i32)
GuildManager::config(&self) -> &GuildConfig
GuildManager::reputation(&self) -> i32
GuildManager::add_reputation(&mut self, amount: i32)
GuildManager::current_rank(&self) -> &GuildRankDef
GuildManager::rank_progress(&self) -> (i32, Option<i32>)
GuildManager::max_recruits(&self) -> usize
GuildManager::shop_tier(&self) -> u32
GuildManager::board(&self) -> &GuildBoard
GuildManager::board_mut(&mut self) -> &mut GuildBoard
GuildManager::recruits(&self) -> &GuildRecruits
GuildManager::recruits_mut(&mut self) -> &mut GuildRecruits
GuildManager::shop(&self) -> &GuildShop
GuildManager::shop_mut(&mut self) -> &mut GuildShop
GuildManager::last_refresh_day(&self) -> i32
GuildManager::refresh_morning(&mut self, day: i32, hour: f32, mut funds: Option<&mut i32>,) -> Option<MorningReport> // Refreshes the guild each morning at reset_hour: rolls new board tasks, pays wages, and restocks shop.
GuildManager::accept_task(&mut self, id: &str) -> Result<GuildTask, GuildAcceptError> // Accepts an offered task onto the active list.
GuildManager::abandon_task(&mut self, id: &str) -> bool // Abandons an active task.
GuildManager::claim_task(&mut self, id: &str) -> Result<GuildReward, GuildClaimError> // Claims rewards for a finished active task, automatically adding reputation to the guild.
GuildManager::on_kill(&mut self, zombie_type: &str, in_city: bool) -> usize // Forwards zombie kill events to active tasks. Returns count of advanced tasks.
GuildManager::on_item_delivered(&mut self, item_id: &str, count: u32) -> usize // Forwards item delivery events to active tasks. Returns count of advanced tasks.
GuildManager::on_place_reached(&mut self, place_name: &str) -> usize // Forwards place exploration events to active tasks. Returns count of advanced tasks.
GuildManager::on_poi_cleared(&mut self, poi_id: &str) -> usize // Forwards POI clearing events to active tasks. Returns count of advanced tasks.
GuildManager::hire_recruit(&mut self, id: &str, funds: &mut i32) -> Result<(), RecruitHireError> // Hires a recruit using current rank's recruit slots and spending funds.
GuildManager::dismiss_recruit(&mut self, id: &str) -> Result<GuildRecruit, RecruitDismissError> // Dismisses a hired recruit.
GuildManager::set_recruit_order(&mut self, id: &str, order: RecruitOrder,) -> Result<(), RecruitOrderError> // Assigns standing order to a hired recruit.
GuildManager::buy_shop_item(&mut self, item_id: &str, count: u32, funds: &mut i32,) -> Result<u32, ShopBuyError> // Purchases an item from the shop using the player's current guild shop tier.
GuildManager::to_state(&self) -> GuildState // Serializes guild state for saving.
GuildManager::from_state(&mut self, state: GuildState) // Restores guild state from a saved state.

game_camp/src/guild/mod.rs
pub mod companion
pub mod task_hooks

game_camp/src/guild/rank.rs
pub const RANK_ROOKIE: &str
pub const RANK_VETERAN: &str
pub const RANK_ELITE: &str
pub const RANK_MASTER: &str
pub const RANK_LEGEND: &str
pub fn current_rank(reputation: i32, ranks: &[GuildRankDef]) -> &GuildRankDef // Finds the player's current rank based on accumulated reputation.
pub fn next_rank(reputation: i32, ranks: &[GuildRankDef]) -> Option<&GuildRankDef> // Finds the next rank the player can advance to, if any.
pub fn rank_progress(reputation: i32, ranks: &[GuildRankDef]) -> (i32, Option<i32>) // Calculates progress towards the next rank as (current_rep, Option<next_rank_min_rep>).

game_camp/src/guild/recruits.rs
pub enum RecruitRole { Fighter, Scavenger, Guard } // Combat and utility role for a recruited teammate.
pub enum RecruitState { IdleAtCamp, FollowingPlayer, GuardingCamp, Dead, HoldingPost, StayingBack } // Dynamic activity state for a teammate.
pub enum RecruitOrder { Stay, Follow, Guard, Hold, StayBack } // Standing order given to a teammate.
RecruitOrder::can_revive(self) -> bool // Whether a downed teammate with this order can be revived by a recruit (R59).
pub struct GuildRecruit { id: String, name: String, role: RecruitRole, level: u32, daily_wage: u32, health: u32, max_health: u32, state: RecruitState, hire_cost: u32 } // Individual recruited teammate data.
GuildRecruit::new(id: impl Into<String>, name: impl Into<String>, role: RecruitRole, level: u32, daily_wage: u32, max_health: u32, hire_cost: u32,) -> Self // Creates a new recruit in the default idle state.
GuildRecruit::is_alive(&self) -> bool // Whether this teammate is still alive.
GuildRecruit::set_order(&mut self, order: RecruitOrder) -> bool // Updates this recruit's order and corresponding state if alive. Returns true if changed.
GuildRecruit::take_damage(&mut self, damage: u32) // Inflicts damage, transitioning to Dead if health reaches 0.
GuildRecruit::heal(&mut self, amount: u32) // Restores health up to max_health if alive.
pub enum RecruitHireError { NotFound, AlreadyHired, SlotsFull, InsufficientFunds } // Errors when hiring a recruit.
pub enum RecruitDismissError { NotFound } // Errors when dismissing a recruit.
pub enum RecruitOrderError { NotFound, RecruitDead } // Errors when assigning an order to a recruit.
pub struct WageReport { total_wages_paid: u32, paid_recruits: Vec<String>, departed_recruits: Vec<String> } // Summary report of morning wage payments.
pub struct GuildRecruits { available: Vec<GuildRecruit>, hired: Vec<GuildRecruit> } // Roster of available candidates and hired teammates.
GuildRecruits::new(available: Vec<GuildRecruit>) -> Self // Creates a recruits manager with an initial pool of available candidates.
GuildRecruits::available(&self) -> &[GuildRecruit] // Available recruit candidates.
GuildRecruits::hired(&self) -> &[GuildRecruit] // Recruits currently hired by the player.
GuildRecruits::hire(&mut self, id: &str, max_slots: usize, funds: &mut i32,) -> Result<(), RecruitHireError> // Hires a recruit from the candidate pool, deducting hire cost from funds.
GuildRecruits::add_rescued(&mut self, mut recruit: GuildRecruit, max_slots: usize,) -> Result<(), RecruitHireError> // Adds a rescued survivor to the hired roster for free with standing order Follow.
GuildRecruits::dismiss(&mut self, id: &str) -> Result<GuildRecruit, RecruitDismissError> // Dismisses a hired recruit back to the candidate pool.
GuildRecruits::set_order(&mut self, id: &str, order: RecruitOrder) -> Result<(), RecruitOrderError> // Sets standing order for a hired recruit.
GuildRecruits::pay_wages(&mut self, funds: &mut i32) -> WageReport // Pays daily wages to all hired teammates each morning. Unpaid teammates leave.

game_camp/src/guild/roller.rs
pub struct GuildTaskRoller // Helper for rolling deterministic guild task boards.
GuildTaskRoller::roll_board(seed: i32, day: i32, count: usize, templates: &[TaskTemplateDef],) -> Vec<GuildTask> // Generates `count` offered tasks for the board deterministically from world seed and day.

game_camp/src/guild/save.rs
pub struct GuildState { reputation: i32, last_refresh_day: i32, offered_tasks: Vec<GuildTask>, active_tasks: Vec<GuildTask>, completed_task_ids: Vec<String>, hired_recruits: Vec<GuildRecruit>, available_recruits: Vec<GuildRecruit>, shop_items: Vec<GuildShopItem> } // Complete guild state preserved across save files.

game_camp/src/guild/shop.rs
pub struct GuildShopItem { item_id: String, tier: u32, price: u32, stock: u32, max_stock: u32 } // An item offered for sale in the guild shop.
GuildShopItem::new(item_id: impl Into<String>, tier: u32, price: u32, max_stock: u32) -> Self // Creates a new guild shop item with full stock.
pub enum ShopBuyError { ItemNotFound, TierLocked, OutOfStock, InsufficientFunds } // Errors that can occur when purchasing from the guild shop.
pub struct GuildShop { items: Vec<GuildShopItem> } // The guild shop maintaining stock and handling purchase transactions.
GuildShop::new(items: Vec<GuildShopItem>) -> Self // Creates a new guild shop with the given inventory.
GuildShop::items(&self) -> &[GuildShopItem] // All items in the shop regardless of player rank.
GuildShop::available_items(&self, player_tier: u32) -> Vec<&GuildShopItem> // Items unlocked and visible to a player with the given shop tier.
GuildShop::buy(&mut self, item_id: &str, count: u32, player_tier: u32, funds: &mut i32,) -> Result<u32, ShopBuyError> // Purchases an item from the shop, deducting funds and stock.
GuildShop::restock(&mut self) // Restocks all items to their maximum daily capacity.

game_camp/src/guild/task_hooks.rs
pub struct GuildTaskHookConfig { hand_in_radius: f32, place_radius: f32, hook_check_seconds: f32 } // Distances and polling cadence for guild task hooks, read from `data/guild.json`.
GuildTaskHookConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Reads the three top-level hook keys from `guild.json`, ignoring all other keys.
GuildTaskHookConfig::from_repo() -> Result<Self, std::io::Error> // Loads task-hook configuration from `data/guild.json` in the repository.
pub struct NamedPlace<'a> { name: &'a str, position: Vec3 } // A named world location used to evaluate explore objectives.
pub struct HandIn { task_id: String, item_id: String, count: u32 } // One planned item hand-in targeted at a single active fetch task.
pub enum GuildTaskEvent { Progress, Ready } // Events emitted by guild task hooks when progress advances or a task becomes ready to claim.
pub struct GuildTaskHooks { cfg: GuildTaskHookConfig, check_timer: f32, announced_ready: Vec<String> } // Stateful throttle and one-shot ready-announcement tracker for active guild tasks.
GuildTaskHooks::new(cfg: GuildTaskHookConfig) -> Self // Creates hooks with the supplied configuration and zeroed state.
GuildTaskHooks::clear(&mut self) // Death or load: forget the timer and the announced ids.
GuildTaskHooks::is_in_hand_in_range(&self, guild_pos: Vec3, player: Vec3) -> bool // Returns true when `player` is horizontally within `hand_in_radius` of `guild_pos`.
GuildTaskHooks::plan_hand_in_for(&self, manager: &GuildManager, task_id: &str, count: impl Fn(&str) -> u32, guild_pos: Vec3, player: Vec3,) -> Option<HandIn> // Plans a hand-in for one specific active fetch task, without touching earlier tasks.
GuildTaskHooks::apply_hand_in(&mut self, manager: &mut GuildManager, plan: &[HandIn],) -> Vec<GuildTaskEvent> // Call AFTER the caller removed each `HandIn`'s items from the bag.
GuildTaskHooks::tick(&mut self, manager: &mut GuildManager, places: &[NamedPlace<'_>], player: Vec3, dt: f32,) -> Vec<GuildTaskEvent> // Throttled: does nothing until `hook_check_seconds` has passed (then subtracts it).
GuildTaskHooks::tick_with_towns(&mut self, manager: &mut GuildManager, places: &[NamedPlace<'_>], towns: &[TownSite], player: Vec3, dt: f32,) -> Vec<GuildTaskEvent> // Throttled: checks `places` (within `place_radius`) and `towns` (within each town's radius).
pub struct TaskRow { title: String, progress: u32, target: u32, ready: bool } // Compact display snapshot of one active guild task for the HUD tracker.
pub fn tracker_rows(manager: &GuildManager) -> Vec<TaskRow> // One row per active task, in board order, at most 3.

game_camp/src/guild/tasks.rs
pub enum GuildTaskKind { Kill, Fetch, Explore, Clear } // The category and condition for completing a guild task.
pub struct GuildReward { dollars: i32, reputation: i32, item: Option<(String, u32)> } // Rewards granted upon completing and claiming a guild task.
pub struct GuildTask { id: String, title: String, kind: GuildTaskKind, target: u32, progress: u32, reward: GuildReward } // One guild task on the board or accepted by the player.
GuildTask::new(id: impl Into<String>, title: impl Into<String>, kind: GuildTaskKind, target: u32, reward: GuildReward,) -> Self // Creates a new guild task.
GuildTask::is_done(&self) -> bool // Whether the task requirements have been completely fulfilled.
GuildTask::progress_ratio(&self) -> f32 // Progress completion ratio clamped between 0.0 and 1.0.
GuildTask::on_kill(&mut self, zombie_type: &str, in_city: bool) -> bool // Updates task progress when a zombie is killed. Returns true if progress changed.
GuildTask::on_item_delivered(&mut self, item_id: &str, count: u32) -> bool // Updates task progress when items are delivered. Returns true if progress changed.
GuildTask::on_place_reached(&mut self, place_name: &str) -> bool // Updates task progress when a named place is reached. Returns true if progress changed.
GuildTask::on_poi_cleared(&mut self, poi_id: &str) -> bool // Updates task progress when a POI building is cleared. Returns true if progress changed.

game_camp/src/gunsmith/actions.rs

game_camp/src/gunsmith/actions/buy.rs
pub fn buy_check(kind: &ShopKind, stock: &GunsmithStock, item_id: &str, bag: &Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<(u32, u32), GunsmithError> // Checks whether 1 pack of `item_id` can be bought at `kind`, returning `(scrap_price, pack_size)`.
pub fn buy(kind: &ShopKind, stock: &mut GunsmithStock, item_id: &str, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<BuyResult, GunsmithError> // Buys 1 pack of `item_id` from `kind`, paying in `scrap_metal` from `bag`.

game_camp/src/gunsmith/actions/common.rs
pub enum GunsmithError { NotInShop, TierLocked, SoldOut, NotEnoughScrap, BagFull, TooHeavy, CannotSell, NotAWeapon, AlreadyRepaired, IncompatibleAttachment, AlreadyFitted, SlotOccupied, ModNotFitted } // Clear error enum for UI status messages and transaction refusals.
pub struct BuyResult { item_id: String, count_added: u32, scrap_spent: u32 }
pub struct SellResult { item_id: String, count_sold: u32, scrap_gained: u32, mods_returned: Vec<String> }
pub fn check_shop_offer(kind: &ShopKind, stock: &GunsmithStock, item_id: &str, cfg: &GunsmithConfig,) -> Result<(), GunsmithError> // Checks whether `item_id` is offered, unlocked at the current tier, and in stock at `kind`.

game_camp/src/gunsmith/actions/repair.rs
pub fn repair_cost(stack: &ItemStack, cfg: &GunsmithConfig, items: &ItemRegistry) -> u32 // Scrap cost to repair `stack` to 1.0 condition (`0` if undamaged or not repairable).
pub fn repair(stack: &mut ItemStack, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<u32, GunsmithError> // Repairs `stack` to full condition (`wear = None`), charging `repair_cost` scrap.
pub fn repair_all_cost(bag: &Inventory, cfg: &GunsmithConfig, items: &ItemRegistry) -> u32
pub fn repair_all(bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<(u32, u32), GunsmithError> // Repairs every worn weapon in `bag` atomically. Returns `(weapons_repaired, total_scrap_spent)`.
pub fn repair_slot(slot_index: usize, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<u32, GunsmithError>

game_camp/src/gunsmith/actions/sell.rs
pub fn sell_value(stack: &ItemStack, count: u32, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Option<u32> // Scrap gained for selling `count` units of `stack` (`None` if not sellable or 0 scrap).
pub fn sell(stack: &ItemStack, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<u32, GunsmithError> // Sells the whole `stack`, returning any fitted mods to `bag` first, then adding scrap.
pub fn sell_slot(slot_index: usize, count: u32, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry,) -> Result<SellResult, GunsmithError> // Sells `count` (or whole stack if 0) from `bag` at `slot_index`, returning fitted mods first.

game_camp/src/gunsmith/actions/upgrade.rs
pub fn fit_cost(attachment_id: &str, cfg: &GunsmithConfig, attachments: &AttachmentRegistry,) -> u32 // Scrap cost to buy and fit `attachment_id` (`price + fit_labour`).
pub fn fit_cost_for(attachment_id: &str, from_bag: bool, cfg: &GunsmithConfig, attachments: &AttachmentRegistry,) -> u32 // Scrap actually charged to fit `attachment_id`: labour only when it is already carried
pub fn fit(stack: &mut ItemStack, attachment_id: &str, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry, attachments: &AttachmentRegistry,) -> Result<u32, GunsmithError> // Fits `attachment_id` onto `stack` (charges `fit_labour` if carried in `bag`, else `fit_cost`).
pub fn fit_at_shop(kind: &ShopKind, stock: &mut GunsmithStock, stack: &mut ItemStack, attachment_id: &str, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry, attachments: &AttachmentRegistry,) -> Result<u32, GunsmithError> // Fits `attachment_id` onto `stack` at a shop (enforcing stock & tier when buying the mod).
pub fn remove_mod(stack: &mut ItemStack, attachment_id: &str, bag: &mut Inventory, items: &ItemRegistry,) -> Result<(), GunsmithError> // Removes `attachment_id` from `stack` and places the attachment item into `bag`.
pub fn fit_slot(slot_index: usize, attachment_id: &str, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry, attachments: &AttachmentRegistry,) -> Result<u32, GunsmithError>
pub fn fit_slot_at_shop(kind: &ShopKind, stock: &mut GunsmithStock, slot_index: usize, attachment_id: &str, bag: &mut Inventory, cfg: &GunsmithConfig, items: &ItemRegistry, attachments: &AttachmentRegistry,) -> Result<u32, GunsmithError>
pub fn remove_mod_slot(slot_index: usize, attachment_id: &str, bag: &mut Inventory, items: &ItemRegistry,) -> Result<(), GunsmithError>

game_camp/src/gunsmith/config.rs
pub struct GunsmithPriceEntry { price: u32, pack_size: u32 } // Price in scrap for one item (or one pack/bundle of `pack_size` units) in `data/gunsmith.json`.
pub struct CampStockEntry { id: String, qty: u32, tier: u8 } // One line of the camp gunsmith's stock, unlocked at `tier` (0..=3).
pub struct TownShopConfig { name: String, flavour: String, stock: Vec<StockEntry> } // Stock configuration for one outer-town gun shop.
pub enum GunsmithLoadError { Io, Parse, Validation }
pub struct GunsmithConfig { scrap_item: String, sell_rate: f32, repair_rate: f32, fit_labour: u32, restock_hour: u32, interact_range: f32, scrap_dollar_value: u32, max_camp_tier: u8, prices: BTreeMap<String, GunsmithPriceEntry>, camp_stock: Vec<CampStockEntry>, towns: BTreeMap<String, TownShopConfig> } // Shape of `data/gunsmith.json`.
GunsmithConfig::from_repo() -> Result<Self, GunsmithLoadError> // Loads `data/gunsmith.json` from the repository path.
GunsmithConfig::load(path: &Path) -> Result<Self, GunsmithLoadError> // Reads gunsmith configuration from `path` and validates it.
GunsmithConfig::from_json(text: &str) -> Result<Self, GunsmithLoadError> // Parses JSON text and validates configuration fields.
GunsmithConfig::validate(&self, items: Option<&ItemRegistry>) -> Result<(), GunsmithLoadError> // Validates numeric ranges, price coverage, and optional `ItemRegistry` membership.
GunsmithConfig::price_entry(&self, id: &str) -> Option<&GunsmithPriceEntry>
GunsmithConfig::buy_price(&self, id: &str) -> Option<u32>
GunsmithConfig::shop_name(&self, kind: &ShopKind) -> String
GunsmithConfig::required_tier(&self, kind: &ShopKind, id: &str) -> Option<u8> // Returns the required camp tier if `kind` carries `id` (0 for towns), or `None` if not offered.

game_camp/src/gunsmith/mod.rs

game_camp/src/gunsmith/stock.rs
pub const GUNSMITH_SAVE_ID: &str
pub enum ShopKind { Camp, Town } // Which gunsmith shop the player is interacting with.
pub struct GunsmithStock { camp: ShopStock, towns: BTreeMap<String, ShopStock> } // Stock state for the camp gunsmith and all outer-town gun shops (SaveId: `"gunsmith"`).
GunsmithStock::new(config: &GunsmithConfig) -> Self // Initializes stock for the camp gunsmith and every configured town shop.
GunsmithStock::from_repo() -> Result<Self, GunsmithLoadError> // Loads `data/gunsmith.json` from repo and initializes all gunsmith stocks.
GunsmithStock::shop(&self, kind: &ShopKind) -> Option<&ShopStock>
GunsmithStock::shop_mut(&mut self, kind: &ShopKind) -> Option<&mut ShopStock>
GunsmithStock::qty(&self, kind: &ShopKind, id: &str) -> u32
GunsmithStock::take(&mut self, kind: &ShopKind, id: &str, count: u32) -> bool
GunsmithStock::tick(&mut self, day: i32, hour: u32, restock_hour: u32) // Restocks all gunsmith shops once per day once `hour >= restock_hour`.
GunsmithStock::tick_with_config(&mut self, day: i32, hour: u32, config: &GunsmithConfig)
GunsmithStock::fill_all(&mut self)
GunsmithStock::to_save(&self) -> serde_json::Value // Serializes all gunsmith shops under `"camp"` and `"towns"`.
GunsmithStock::from_save(&mut self, data: &serde_json::Value) // Restores stock for camp and any matching towns from save data.
GunsmithStock::from_save_value(data: &serde_json::Value, config: &GunsmithConfig) -> Self

game_camp/src/jobs/config.rs
pub struct TrackerConfig { max_rows: usize } // Tracker tuning. Missing keys fall back to the defaults below.
TrackerConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses jobs.json text. A file with no keys gives the defaults.
TrackerConfig::from_repo() -> Result<Self, std::io::Error> // Loads the tracker tuning from `data/jobs.json` in the repository.

game_camp/src/jobs/mod.rs

game_camp/src/jobs/tracker.rs
pub enum JobSource { Bounty, Guild, Distress } // Where a tracker row comes from.
pub struct JobRow { source: JobSource, title: String, progress: u32, target: u32, ready: bool } // Display snapshot of one accepted job for the HUD tracker.
pub fn job_rows(bounties: &[BountyDef], guild_tasks: &[GuildTask], distress_names: &[String],) -> Vec<JobRow> // Builds the rows in this order: active bounties, active guild tasks, then one row per distress call.
pub fn cap_rows(rows: &[JobRow], max: usize) -> &[JobRow] // The first `max` rows (the list is never made longer).

game_camp/src/lib.rs
pub mod blood_moon
pub mod mystery
pub mod bounties
pub mod building
pub mod camp
pub mod camp_guards
pub mod camp_jobs
pub mod camp_nights
pub mod camp_upgrades
pub mod campfire
pub mod claims
pub mod comfort
pub mod crafting
pub mod distress
pub mod economy
pub mod endgame
pub mod factions
pub mod farming
pub mod furniture
pub mod guild
pub mod gunsmith
pub mod jobs
pub mod main_quest
pub mod map
pub mod morale
pub mod power
pub mod rescue
pub mod rescue_place
pub mod rescue_floor
pub mod team_anim
pub mod reclaim
pub mod towers
pub mod traps
pub mod workstations
pub mod world_aging
pub mod world_events

game_camp/src/main_quest/config.rs
pub struct QuestItem { item: String, count: u32 } // One item given out as a reward (an item id from data/items.json).
pub struct QuestProps { note: String, tape: String, scale: f32 } // The small props drawn for a note or a tape on the ground (data/main_quest.json `props`).
pub struct QuestNote { id: String, title: String, text: String, pos: [f32; 3] } // One note or tape. Its `id` is also its item id and its journal id.
pub struct QuestAct { id: String, title: String, world: String, notes: Vec<QuestNote>, reward: Vec<QuestItem> } // One act of the story, told in one inside world.
pub struct QuestChoice { id: String, text: String } // One answer on the final radio.
pub struct QuestEnding { title: String, text: String, choices: Vec<QuestChoice>, reward: Vec<QuestItem> } // The ending after the last act.
pub struct MainQuestConfig { title: String, acts: Vec<QuestAct>, ending: QuestEnding, props: QuestProps } // The whole story from data/main_quest.json.
MainQuestConfig::from_json(raw: &str) -> Result<Self, String> // Parses and checks the JSON text of data/main_quest.json.
MainQuestConfig::from_repo() -> Result<Self, String> // Reads the repo's data/main_quest.json.
MainQuestConfig::note(&self, id: &str) -> Option<(&QuestAct, &QuestNote)> // Finds a note by id, with the act it belongs to.
MainQuestConfig::choice(&self, id: &str) -> Option<&QuestChoice> // Finds an ending choice by id.
MainQuestConfig::note_prop<'a>(&'a self, note: &QuestNote) -> &'a str // The prop model drawn for `note` on the ground: the tape model for tapes, the paper one

game_camp/src/main_quest/mod.rs

game_camp/src/main_quest/save.rs
pub const SAVE_ID: &str // Save key of the story progress in `systems.extra`.
MainQuestState::to_save(&self) -> Value // Writes the progress as JSON (read notes, finished acts, the chosen ending).
MainQuestState::from_save(&mut self, value: &Value) -> Result<(), String> // Restores the progress. A damaged value resets it to nothing read and returns Err.

game_camp/src/main_quest/state.rs
pub enum QuestEvent { NoteRead, ActDone, Finished } // What happened when the player found a story item.
pub struct MainQuestState { read: BTreeSet<String>, done_acts: BTreeSet<String>, choice: Option<String> } // The player's progress through the story. Only ids are kept; the text comes from the config.
MainQuestState::new() -> Self
MainQuestState::is_read(&self, note_id: &str) -> bool
MainQuestState::is_act_done(&self, act_id: &str) -> bool
MainQuestState::current_act<'a>(&self, config: &'a MainQuestConfig) -> Option<&'a super::config::QuestAct> // The first act not yet finished. None once the story is over.
MainQuestState::pin_world<'a>(&self, config: &'a MainQuestConfig) -> Option<&'a str> // The inside world the map pins: the current act's world.
MainQuestState::is_finished(&self, config: &MainQuestConfig) -> bool // True when every act is finished.
MainQuestState::chosen(&self) -> Option<&str> // The choice the player made on the final radio, if any.
MainQuestState::record_item(&mut self, config: &MainQuestConfig, item_id: &str) -> Vec<QuestEvent> // Records a found story item. Returns the events it caused (none for other items or repeats).
MainQuestState::choose(&mut self, config: &MainQuestConfig, choice_id: &str) -> Option<String> // Records the final radio choice. Returns the choice's text, or None if the story is not over,

game_camp/src/map/buildings.rs
pub struct PoiSiteInfo { poi_id: String, building_type: String, position: Vec2, crate_ids: Vec<String> } // A POI building lot that can be discovered on the map.
PoiSiteInfo::new(poi_id: impl Into<String>, building_type: impl Into<String>, position: Vec2, crate_ids: impl IntoIterator<Item = impl Into<String>>,) -> Self
PoiSiteInfo::is_looted(&self, is_crate_looted: impl Fn(&str) -> bool) -> bool // True if all crates for this site are marked as looted.
MapState::note_nearby_building(&mut self, player_xz: Vec2, poi_id: &str, building_type: &str, building_xz: Vec2, looted: bool,) -> bool // Notes a building if within reveal/found range (60 m) or already known (updating its looted status).
MapState::note_nearby_poi_sites(&mut self, player_xz: Vec2, sites: &[PoiSiteInfo], is_crate_looted: impl Fn(&str) -> bool,) -> usize // Scans a list of POI building sites, noting any within found radius (60 m)

game_camp/src/map/city.rs
pub const CITY_STREET_COLOR: [u8
pub const CITY_ROAD_COLOR: [u8
pub const CITY_BLOCKED_COLOR: [u8
pub const CITY_STREET_MIN_PX: f32
pub fn is_segment_explored(a: Vec2, b: Vec2, explore: &MapExplore) -> bool // Returns true if all sample cells along the segment from `a` to `b` are revealed in `explore`.
pub fn is_segment_any_explored(a: Vec2, b: Vec2, explore: &MapExplore) -> bool // Returns true if any sample cell along the segment from `a` to `b` is revealed in `explore`.
pub fn explored_segment_spans(a: Vec2, b: Vec2, explore: &MapExplore) -> Vec<(Vec2, Vec2)> // Splits a segment into contiguous sub-segments where the underlying cells are explored.
pub fn is_road_discovered(road: &[Vec2], explore: &MapExplore) -> bool // Returns true if the camp road has been discovered (the player has explored any cell along it).
pub fn city_center(city: &CityLayout) -> Vec2 // The center point of the city in world XZ coordinates.
pub fn is_city_center_revealed(city: &CityLayout, explore: &MapExplore) -> bool // Returns true if the city center or any block in the Core district has been explored.
pub fn is_district_revealed(city: &CityLayout, district: District, explore: &MapExplore) -> bool // Returns true if any block in the given district is present and has its center explored.
pub fn district_center(city: &CityLayout, district: District) -> Option<Vec2> // Computes the average center point of all present blocks belonging to the specified district.
pub fn map_visible_world_bounds(centre: Vec2, scale: f32, view_size: Vec2, margin: f32) -> (Vec2, Vec2) // Computes the visible world XZ bounding box `(min, max)` for the current map view.
pub fn segment_in_bounds(a: Vec2, b: Vec2, min: Vec2, max: Vec2, margin: f32) -> bool // Checks whether a line segment `a..b` intersects or lies within the bounding box `[min, max]`.

game_camp/src/map/compass.rs
pub fn relative_angle_deg(from: Vec3, target: Vec3, yaw_rad: f32) -> f32 // Angle from the view direction to a target, on the flat ground. Positive is to the right.

game_camp/src/map/explore.rs
pub const CELL_SIZE: f32
pub const CELLS_PER_CHUNK: i32
pub struct MapExplore { masks: HashMap<IVec2, u64>, dirty: HashSet<IVec2> } // Which 8m map cells the player has seen.
MapExplore::new() -> Self
MapExplore::cell_of(xz: Vec2) -> IVec2 // Converts world XZ coordinates into an 8m map cell coordinate.
MapExplore::chunk_of_cell(cell: IVec2) -> IVec2 // Converts a cell coordinate into its enclosing 64m chunk coordinate.
MapExplore::is_revealed(&self, cell: IVec2) -> bool // True if the given cell has been revealed.
MapExplore::mask_of(&self, chunk: IVec2) -> u64 // The 64-bit mask for a chunk (8x8 cells).
MapExplore::chunks(&self) -> impl Iterator<Item = IVec2> + '_ // Chunks with at least one seen cell.
MapExplore::chunk_count(&self) -> usize // Returns the number of explored chunks.
MapExplore::is_dirty(&self, chunk: IVec2) -> bool // Chunks whose picture must be rebuilt.
MapExplore::clear_dirty(&mut self, chunk: IVec2) // Clears the dirty flag for a chunk.
MapExplore::reveal(&mut self, centre: Vec2, radius: f32) -> usize // Marks every cell whose centre lies within radius of the point. Returns how many were new.
MapExplore::reveal_rect(&mut self, min: Vec2, max: Vec2) -> usize // Reveals every cell of every chunk touching the world XZ rectangle (test key Ctrl+Shift+M).
MapExplore::to_save(&self) -> serde_json::Value // Saves each chunk's mask as 16 hex digits, keyed "x_z".
MapExplore::from_save(&mut self, data: &serde_json::Value) // Replaces the seen cells with the saved ones. Bad entries are skipped. Every chunk is redrawn once.

game_camp/src/map/icons.rs
pub enum MapIconKind { Player, Camp, Building, Bounty, Death, Waypoint } // Visual icon kinds rendered on the map.
pub const OUTLINE_COLOR: [u8
pub const CAMP_COLOR: [u8
pub const BUILDING_COLOR: [u8
pub const DIM_COLOR: [u8
pub const BOUNTY_COLOR: [u8
pub const SKULL_COLOR: [u8
pub const WAYPOINT_COLOR: [u8
pub const PLAYER_COLOR: [u8

game_camp/src/map/job_pins.rs
pub struct JobPinSources<'a> { player_xz: Vec2, explore_places: &'a [(String, Vec3)], explore_names: &'a [String], clear_building_types: &'a [String], found: &'a [MapBuilding], distress_spots: &'a [[f32; 3]] } // Everything the job pins are made from. Built by the game each frame.
pub fn job_pin_markers(src: &JobPinSources) -> (Vec<MapMarker>, Vec<String>) // Pure: the job pins to draw, and the notices for jobs that could not be pinned.
pub fn building_label(building_type: &str) -> String // Pure: a readable name for a building id, e.g. "gas_station" -> "gas station",

game_camp/src/map/lake.rs
pub const MAX_SHORE_POINTS: usize
pub const LAKE_WATER_COLOR: [u8
pub const LAKE_SHORE_COLOR: [u8
pub const LAKE_SHORE_WIDTH: f32
pub const LAKE_DOCK_COLOR: [u8
pub const LAKE_DOCK_WIDTH: f32
pub const LAKE_VILLAGE_LOT_COLOR: [u8
pub const LAKE_VILLAGE_LOT_OUTLINE: [u8
pub const LAKE_FISHING_SPOT_COLOR: [u8
pub const LAKE_FISHING_SPOT_RADIUS: f32
pub const LAKE_LABEL_COLOR: [u8
pub const LAKE_LABEL_SIZE: f32
pub struct LakeMapDock { start: Vec2, end: Vec2 } // A dock line segment on the map.
pub struct LakeMapLot { corners: [Vec2; 4], center: Vec2 } // A fishing village lot rectangle on the map with 4 corner vertices.
pub struct LakeMapFishingSpot { position: Vec2, kind: FishingSpotKind } // A fishing spot point on the map.
pub struct LakeMapData { center: Vec2, radius: Vec2, shore: Vec<Vec2>, island_shore: Vec<Vec2>, docks: Vec<LakeMapDock>, village_lots: Vec<LakeMapLot>, fishing_spots: Vec<LakeMapFishingSpot>, label_pos: Vec2, water_bounds: (Vec2, Vec2) } // Pure geometric map data extracted from a [`LakeLayout`].
LakeMapData::from_layout(layout: &LakeLayout) -> Self // Builds map data from a [`LakeLayout`], simplifying the shore polygon to at most [`MAX_SHORE_POINTS`].
LakeMapData::is_polygon_closed(&self) -> bool // Returns true if the shore polygon forms a closed polygon with at least 3 vertices.
pub const ISLAND_OUTLINE_POINTS: usize // Number of points in the island outline on the map.
pub fn island_outline(island: &world::lake::Island) -> Vec<Vec2> // The island's waterline as a polygon: the waterline point in each of `ISLAND_OUTLINE_POINTS` directions.
pub fn simplify_shore(shore: &[Vec2], max_points: usize) -> Vec<Vec2> // Simplifies a closed shore polygon to at most `max_points` points by uniform angular sub-sampling.
pub fn is_lake_discovered(lake: &LakeMapData, explore: &MapExplore) -> bool // Returns true if any part of the lake, docks, fishing village, or fishing spots has been discovered.

game_camp/src/map/markers.rs
pub enum MapMarkerKind { Camp, Building, Bounty, Death, Waypoint, Car, Job }
pub struct MapMarker { kind: MapMarkerKind, position: Vec2, building_type: String, dim: bool } // One thing to draw on the map.
MapMarker::new(kind: MapMarkerKind, position: Vec2, building_type: impl Into<String>, dim: bool) -> Self
pub fn letter_for(building_type: &str) -> &'static str // The letter drawn inside a building's circle.
pub fn collect_markers(state: &MapState, camps: impl IntoIterator<Item = Vec2>, bounties: &[BountyDef],) -> Vec<MapMarker> // Pure: turns the map's memory, camps, and active bounties into markers to draw.

game_camp/src/map/math.rs
pub const SCALES: [f32
pub const MAP_DEFAULT_ZOOM: usize
pub fn world_to_screen(world: Vec2, centre: Vec2, scale: f32, view_size: Vec2) -> Vec2 // Converts world coordinates (world +X is screen right, world +Z is screen down)
pub fn screen_to_world(screen: Vec2, centre: Vec2, scale: f32, view_size: Vec2) -> Vec2 // Converts screen pixel coordinates back into world XZ coordinates.
pub fn step_zoom(index: usize, direction: i32) -> usize // The next zoom level in a direction (+1 in, -1 out), clamped inside valid zoom indices.

game_camp/src/map/minimap.rs
pub enum MinimapCorner { TopLeft, TopRight }
pub struct MinimapConfig { diameter_px: f32, margin_px: f32, radius_metres: f32, opacity: f32, border_width_px: f32, player_arrow_size_px: f32, corner: MinimapCorner, show_zombies: bool }
MinimapConfig::load_default() -> Self
MinimapConfig::load(path: &Path) -> Self
MinimapConfig::clamp(&mut self)
pub struct MinimapMarker { kind: MapMarkerKind, building_type: String, dim: bool, offset_px: Vec2, pinned: bool, dir: Vec2 }
pub fn minimap_circle(screen_size: Vec2, scale: f32, cfg: &MinimapConfig) -> (Vec2, f32)
pub fn world_to_minimap_offset(world_xz: Vec2, player_xz: Vec2, radius_metres: f32, radius_px: f32,) -> Vec2
pub fn minimap_player_axes(yaw_rad: f32) -> (Vec2, Vec2)
pub struct MinimapScale { radius_metres: f32, radius_px: f32, rim_radius_px: f32 } // The mini-map's size: its radius in metres and in pixels, and the rim where pins stop (R60-07).
pub fn collect_minimap_markers(map_state: &MapState, camps: impl IntoIterator<Item = Vec2>, bounties: &[BountyDef], player_xz: Vec2, scale: MinimapScale, extra: &[MapMarker],) -> Vec<MinimapMarker> // Markers for the mini-map. `extra` (job pins, R60-07) is added after the normal markers.
pub fn collect_minimap_zombies(zombies_xz: impl IntoIterator<Item = Vec2>, player_xz: Vec2, radius_metres: f32, radius_px: f32, rim_radius_px: f32,) -> Vec<Vec2>
pub struct MinimapCampSite { center: Vec2, yaw: f32, half_size: f32, gate_half: f32 }
pub struct MinimapCampOutline { segments: Vec<(Vec2, Vec2)>, gateposts: Vec<Vec2>, interior_quad: Option<[Vec2; 4]> }
pub fn clip_segment_to_circle(a: Vec2, b: Vec2, radius: f32) -> Option<(Vec2, Vec2)>
pub fn collect_minimap_camp_outlines(camps: &[MinimapCampSite], player_xz: Vec2, radius_metres: f32, radius_px: f32, clip_radius_px: f32,) -> Vec<MinimapCampOutline>
pub fn minimap_chunk_window(player_xz: Vec2, radius_metres: f32) -> (IVec2, i32)

game_camp/src/map/minimap_tiles.rs
pub const MINIMAP_PATCH_SIZE: usize // Side length in pixels of the cached local mini-map terrain+fog patch.
pub const MINIMAP_UNEXPLORED_RGB: [u8 // Clean dark fog colour for unexplored ground on the mini-map.
pub fn minimap_patch_bounds(player_cell: IVec2, radius_metres: f32) -> (Vec2, Vec2) // Returns `(min_world, max_world)` covering `±(radius_metres + CELL_SIZE)` around `player_cell`'s centre.
pub fn smooth_explored_coverage(explore: &MapExplore, world_xz: Vec2) -> f32 // Smoothly samples the `MapExplore` 8m cell grid at `world_xz` in `[0.0, 1.0]`.
pub fn sample_chunk_terrain_bilinear<'a>(world_xz: Vec2, get_chunk: &impl Fn(IVec2) -> Option<&'a [[u8 // Bilinearly samples a cached 16x16 per-chunk terrain RGB grid at `world_xz`.
pub fn render_minimap_patch<'a>(explore: &MapExplore, min_world: Vec2, max_world: Vec2, size: usize, get_chunk: impl Fn(IVec2) -> Option<&'a [[u8 // Fills `out_rgba` with a `size x size` RGBA8 mini-map patch covering `[min_world, max_world]`.

game_camp/src/map/mod.rs
pub mod noise_rings

game_camp/src/map/noise_rings.rs
pub enum NoiseKind { Gun, Car, Scream } // What made the noise. The draw code picks the colour from `colors` in the data file.
pub struct NoiseRing { kind: NoiseKind, position: Vec2, radius: f32, age: f32 } // One ring on the minimap. `age` is seconds since it was pushed.
pub struct NoiseRingConfig { cap: usize, lifetime_seconds: f32 } // Pool limits, read from `data/noise_rings.json`.
NoiseRingConfig::from_json(text: &str) -> Result<Self, String> // Reads `cap` and `lifetimeSeconds` from the JSON text and checks them.
NoiseRingConfig::validate(&self) -> Result<(), String> // Cap must be 1..=200 and the lifetime must be above zero.
pub struct NoiseRings { cfg: NoiseRingConfig, rings: Vec<NoiseRing> } // A capped pool of noise rings.
NoiseRings::new(cfg: NoiseRingConfig) -> Self
NoiseRings::push(&mut self, kind: NoiseKind, position: Vec2, radius: f32) // Adds a ring. A radius of zero or less is ignored. A full pool replaces the oldest ring.
NoiseRings::tick(&mut self, dt: f32) // Ages every ring. One step counts at most 1 second, so a long frame cannot skip a ring.
NoiseRings::rings(&self) -> &[NoiseRing]
NoiseRings::clear(&mut self)
NoiseRings::fade(&self, ring: &NoiseRing) -> f32 // 1.0 when the ring is new, 0.0 at the end of its lifetime.

game_camp/src/map/pins.rs
pub const MAP_PINS_SAVE_ID: &str // Save key in `systems.extra` for custom map pins, looted overrides, and layer toggles.
pub const MAX_PIN_LABEL_LEN: usize // Maximum length (in Unicode scalar values) of a custom pin's short label.
pub enum PinColor { Red, Orange, Yellow, Green, Blue, Purple } // Six selectable colours for custom player map pins.
PinColor::key(self) -> &'static str // Stable save key for this colour.
PinColor::parse(raw: &str) -> Option<Self> // Parses a colour from its save key (case-insensitive).
PinColor::label(self) -> &'static str // Human-readable name for tooltips and UI.
PinColor::rgb(self) -> [u8 // sRGB colour bytes `[r, g, b]` used on both the big map and compass bar.
pub enum MapLayer { Towns, Traders, Pins, Mine } // Toggleable overlay layers on the big map.
MapLayer::label(self) -> &'static str // Short display label for the map toolbar toggle button.
pub struct MapLayerToggles { towns: bool, traders: bool, pins: bool, mine: bool } // Visibility flags for the four toggleable big-map layers (all enabled by default).
MapLayerToggles::is_enabled(self, layer: MapLayer) -> bool // Returns whether `layer` is currently shown on the big map.
MapLayerToggles::toggle(&mut self, layer: MapLayer) -> bool // Flips `layer` and returns its new enabled state.
pub struct MapPin { id: u64, position: Vec2, color: PinColor, label: String } // A custom player-placed pin on the world map (also shown on the HUD compass).
pub fn sanitize_pin_label(raw: &str) -> String // Normalizes a user-supplied pin label: trims whitespace, collapses control chars, and caps length.
pub struct MapPinsState { next_id: u64, pins: Vec<MapPin>, looted_places: BTreeSet<String>, layers: MapLayerToggles } // Saved custom map pins, manually looted places, and layer visibility toggles.
MapPinsState::new() -> Self
MapPinsState::town_place_id(town_key: &str) -> String // Canonical place id used to mark an outer town as looted.
MapPinsState::add_pin(&mut self, position: Vec2, color: PinColor, label: &str) -> u64 // Places a new custom pin at world XZ `position` and returns its assigned id.
MapPinsState::remove_pin(&mut self, id: u64) -> bool // Removes the custom pin with `id`. Returns true if a pin was removed.
MapPinsState::is_looted(&self, place_id: &str) -> bool // Returns true if `place_id` has been manually marked as looted.
MapPinsState::set_looted(&mut self, place_id: &str, looted: bool) // Marks or unmarks a place (`poi_id` or `town:<key>`) as looted.
MapPinsState::to_save(&self) -> serde_json::Value // Serializes pins, looted places, and layer toggles for `systems.extra["map_pins"]`.
MapPinsState::from_save(&mut self, data: &serde_json::Value) // Restores pins, looted places, and layer toggles from save JSON, ignoring corrupt entries.

game_camp/src/map/state.rs
pub struct MapBuilding { id: String, building_type: String, position: Vec2, looted: bool } // A building the player has seen (within 60 m), kept on the map after its chunk unloads.
MapBuilding::new(id: impl Into<String>, building_type: impl Into<String>, position: Vec2, looted: bool) -> Self
pub struct MapState { explore: MapExplore, found: Vec<MapBuilding>, death_spot: Option<Vec2>, waypoint: Option<Vec2>, parked_cars: Vec<ParkedCarPin> } // Everything the map remembers: seen cells, buildings seen, the last death spot and the waypoint.
pub struct ParkedCarPin { car_id: String, position: Vec2 } // One pin per parked car (R57-08): keyed by the car's id, moved when the car is parked elsewhere.
pub const PARKED_CAR_MERGE_M: f32 // An id-less (old save) pin within this distance of a car is taken as that car's pin.
MapState::new() -> Self
MapState::reveal(&mut self, xz: Vec2) -> usize // Reveals cells around the player's world XZ position.
MapState::note_building(&mut self, building: MapBuilding) // Adds a building, or updates it (its looted flag) when it is already known.
MapState::has_building(&self, id: &str) -> bool // True if the building with the given ID has already been recorded.
MapState::set_waypoint(&mut self, xz: Vec2) // Sets the player's custom waypoint at world XZ.
MapState::death_xz(player: Vec3) -> Vec2 // The death spot for the player's position: the XZ of a Vec3 world position.
MapState::note_death(&mut self, xz: Vec2) // Sets the death spot pin where the player died (replaces the previous one).
MapState::note_parked_car_for(&mut self, car_id: &str, xz: Vec2) -> bool // Pins a parked car by its id: moves its pin to `xz` when it already has one.
MapState::note_parked_car(&mut self, xz: Vec2) -> bool // Pins a parked car with no id (the test flags' car); see `note_parked_car_for`.
MapState::clear_waypoint(&mut self) // Clears the player's custom waypoint.
MapState::to_save(&self) -> serde_json::Value // Saves map data under Godot save keys: "explored", "found", "death", "waypoint".
MapState::from_save(&mut self, data: &serde_json::Value) // Restores the map from Godot save data.

game_camp/src/map/tiles.rs
pub const TEXELS_PER_CHUNK: usize
pub const CLIFF_SLOPE: f32
pub const TEXEL_METRES: f32
pub const UNEXPLORED_COLOR: [u8
pub const CLIFF_COLOR: [f32
pub const HIGHWAY_MAP_COLOR: [u8
pub const TRAIL_MAP_COLOR: [u8
pub fn render_chunk_terrain_rgb(generator: &WorldGenerator, chunk: IVec2) -> Vec<[u8 // Renders a 16x16 RGB8 terrain-only image for a 64m chunk (without fog), suitable for caching.
pub fn render_chunk_tiles(generator: &WorldGenerator, explore: &MapExplore, chunk: IVec2,) -> Vec<u8> // Renders a 16x16 RGBA8 tile image for a 64m chunk.

game_camp/src/morale/config.rs
pub struct MoraleChanges { food_variety: f32, comfort: f32, bed: f32, night_won: f32, hunger: f32, death: f32, raid: f32, no_bed: f32 } // Morale points for each night event. `gain` and `loss` use the same fields;
pub struct ProfessionMult { work: f32, guard: f32 } // Job and guard multipliers of one profession.
pub struct TraitDef { id: String, name: String, work_mult: f32, guard_mult: f32, morale_per_night: f32, downed_death_bonus: f32 } // One camp member trait (for example "brave" or "lazy").
pub struct MoraleConfig { start: f32, max: f32, food_kinds_needed: u32, gain: MoraleChanges, loss: MoraleChanges, low_below: f32, high_above: f32, low_work_mult: f32, high_work_bonus: f32, leave_below: f32, leave_chance: f32, downed_death_chance: f32, downed_seconds: f32, downed_every_seconds: f32, traits_min: usize, traits_max: usize, professions: HashMap<String, ProfessionMult>, traits: Vec<TraitDef> } // Shape of `data/camp_morale.json`.
MoraleConfig::from_repo() -> Result<Self, String> // Reads `data/camp_morale.json` from the repository root.
MoraleConfig::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a camp_morale.json file at `path`.
MoraleConfig::from_json(text: &str) -> Result<Self, String> // Parses camp_morale.json text and checks it.
MoraleConfig::validate(&self) -> Result<(), String> // Rejects settings that would break the morale rules.
MoraleConfig::trait_def(&self, id: &str) -> Option<&TraitDef> // The trait with this id, if the data has it.
MoraleConfig::profession(&self, id: &str) -> ProfessionMult // Multipliers of a profession, or 1.0 for an unknown one.

game_camp/src/morale/downed.rs
CampMorale::down_member(&mut self, id: &str, seconds: f32) -> bool // Downs a member (only if still in the roster and not already downed).
CampMorale::help_downed(&mut self, id: &str) -> bool // Helps a downed member up. Returns true when one was helped.
CampMorale::downed_members(&self) -> &[DownedMember] // The members waiting for help, with their countdown.
CampMorale::siege_frame(&mut self, cfg: &MoraleConfig, dt: f32, breached_attack: bool, candidates: &[String],) -> Option<String> // One frame of a breached night attack: every `downedEverySeconds` one more member in
CampMorale::tick_downed(&mut self, cfg: &MoraleConfig, dt: f32, mut roll: impl FnMut() -> f32) -> Vec<String> // Counts the downed timers down by `dt`. When one runs out the death roll decides: a death

game_camp/src/morale/link.rs
CampLifeDirector::morale_sync(&mut self) // Adds a roster member for each visible resident who has none yet.
CampLifeDirector::morale_apply_speed(&mut self) // Sets every resident's job speed from their roster entry (1.0 when not in it).
CampLifeDirector::morale_note_attack(&mut self, attacked: bool) // Records that a night attack reached camp. Read at the next dawn.
CampLifeDirector::morale_tick(&mut self, day: i32, hour: f32, beds: u32, comfort: bool, food_kinds: u32, hungry: bool) // Once per frame: sync members and speeds. At dawn (once per game day) runs the night
CampLifeDirector::morale_from_save(&mut self, value: &serde_json::Value) // Restores the roster from the save value (an old save or damaged data gives an empty roster).
CampLifeDirector::morale_to_save(&self) -> serde_json::Value // The roster as a save value (`systems.extra["camp_morale"]`).
CampLifeDirector::morale_line(&self, id: &str) -> Option<String> // One Workers panel line, e.g. "farmer | Brave | morale 60 (ok)".
CampLifeDirector::morale_down_frame(&mut self, dt: f32, breached_attack: bool) -> Option<String> // One frame of a night attack (V10 P3 RG): while the camp is breached, members are downed
CampLifeDirector::morale_tick_downed(&mut self, dt: f32) -> Vec<String> // Counts down downed members. Returns the ids that died for good.
CampLifeDirector::morale_help(&mut self, id: &str) -> bool // Helps a downed member up. Returns true when one was helped.
CampLifeDirector::morale_downed(&self) -> &[crate::morale::DownedMember] // The members downed and waiting for help.
CampLifeDirector::morale_hide_dead(&mut self, ids: &[String]) // Hides the residents who died for good.
pub fn load_morale_config() -> Option<MoraleConfig> // Loads the morale data for a new director. `None` turns morale off (the data file is missing or broken).

game_camp/src/morale/mod.rs

game_camp/src/morale/rules.rs
pub fn morale_work_factor(morale: f32, cfg: &MoraleConfig) -> f32 // Job speed multiplier from morale: slow when low, a little faster when very high.
pub fn work_speed(m: &CampMember, cfg: &MoraleConfig) -> f32 // Job speed of a member: profession, traits and morale.
pub fn guard_skill(m: &CampMember, cfg: &MoraleConfig) -> f32 // Guard skill of a member: profession and traits (morale does not change it).
pub fn nightly_delta(m: &CampMember, cfg: &MoraleConfig, r: &NightReport) -> f32 // Morale change of one member for one night (before clamping to 0..max).
pub fn leaves_camp(m: &CampMember, cfg: &MoraleConfig, roll: impl FnOnce() -> f32) -> bool // True when a member under the leave line walks out (`roll` is 0..1).
pub fn downed_death_chance(m: &CampMember, cfg: &MoraleConfig) -> f32 // Chance (0..1) that a downed, unhelped member dies for good.
pub fn pick_traits(cfg: &MoraleConfig, mut roll: impl FnMut() -> f32) -> Vec<String> // Picks `traitsMin..=traitsMax` distinct trait ids. `roll` gives numbers in 0..1.
pub fn member_summary(m: &CampMember, cfg: &MoraleConfig) -> String // One text line for the camp panel: profession, traits and morale.

game_camp/src/morale/save.rs
CampMorale::to_save(&self) -> Value // Writes `{ "members": [ .. ] }`.
CampMorale::from_save(&mut self, value: &Value, cfg: &MoraleConfig) // Restores the roster. Morale is clamped, unknown traits are dropped.

game_camp/src/morale/state.rs
pub const MORALE_SAVE_ID: &str // Save key of the morale roster (`systems.extra["camp_morale"]`).
pub struct CampMember { id: String, profession: String, traits: Vec<String>, morale: f32, has_bed: bool } // One camp member's morale state.
pub struct NightReport { food_kinds: u32, comfort: bool, beds: u32, hungry: bool, raided: bool, won: bool, deaths: u32 } // What happened in camp during one night.
pub struct DownedMember { id: String, seconds_left: f32 } // A camp member downed in a night attack, waiting for help before the death roll (V10 P3 RG).
pub struct CampMorale { members: Vec<CampMember>, downed: Vec<DownedMember>, dead: Vec<String>, siege_timer: f32 } // The camp roster. Saved under "camp_morale".
CampMorale::add_member(&mut self, cfg: &MoraleConfig, id: &str, profession: &str, traits: Vec<String>) // Adds a member at the start morale.
CampMorale::member(&self, id: &str) -> Option<&CampMember> // The member with this id.
CampMorale::is_dead(&self, id: &str) -> bool // True when this member died for good after being downed.
CampMorale::remove(&mut self, id: &str) -> bool // Removes a member from the roster. Returns true if one was removed.
CampMorale::end_night(&mut self, cfg: &MoraleConfig, report: &NightReport, mut roll: impl FnMut() -> f32,) -> Vec<String> // Applies one night: morale moves, beds are handed out, and unhappy members
CampMorale::resolve_downed(&mut self, cfg: &MoraleConfig, id: &str, helped: bool, roll: f32) -> bool // A member was downed in a night attack. Unless `helped`, they may die for good.

game_camp/src/mystery/config.rs
pub enum FragmentKind { Note, Symbol, Place } // What a fragment is: a paper note, a symbol carved or painted on something, or a strange place.
pub struct Fragment { id: String, kind: FragmentKind, text: String, location: String, pos: [f32; 2] } // One fragment: its line and where it lies.
pub struct MysteryConfig { fragments: Vec<Fragment>, prop_scale: f32 } // The whole mystery from data/mystery.json.
MysteryConfig::from_json(raw: &str) -> Result<Self, String> // Parses and checks the JSON text of data/mystery.json.
MysteryConfig::from_repo() -> Result<Self, String> // Reads the repo's data/mystery.json.
MysteryConfig::validate(&self) -> Result<(), String> // Checks: at least one fragment, ids unique and not empty, text and place not empty.
MysteryConfig::total(&self) -> usize // How many fragments the mystery has.
MysteryConfig::find(&self, id: &str) -> Option<&Fragment>

game_camp/src/mystery/mod.rs
pub const MYSTERY_SAVE_ID: &str // Save key under systems.extra.
pub struct MysteryState { found: BTreeSet<String>, reached_heart: bool }
MysteryState::find(&mut self, id: &str) -> bool // Marks a fragment found; true if it is new.
MysteryState::count(&self) -> usize
MysteryState::to_save(&self) -> Value
MysteryState::from_save(v: &Value) -> Self // Old saves (no value) start empty.

game_camp/src/power/config.rs
pub struct GeneratorDef { output: f32, fuel_item: String, fuel_seconds: f32 } // The generator: what it makes while it burns fuel.
pub struct SolarDef { output: f32, min_day_factor: f32 } // The solar panel: day-only output.
pub struct BatteryDef { capacity: f32, charge_rate: f32, discharge_rate: f32 } // The battery bank: a buffer between sources and consumers.
pub struct FloodlightDef { draw: f32, range_m: f32, energy: f32, color: [f32; 3], height_m: f32 } // A consumer: what the floodlight draws and how it looks when lit.
pub struct PowerConfigData { wire_range_m: f32, max_floodlights: usize, prompt_range_m: f32, night_day_factor: f32, generator: GeneratorDef, solar: SolarDef, battery: BatteryDef, floodlight: FloodlightDef, parts: HashMap<String, String> } // Shape of `data/power.json`: wire range, the source/consumer numbers and the part roles.
PowerConfigData::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses power.json text. A file with no keys gives the defaults.
PowerConfigData::from_repo() -> Result<Self, std::io::Error> // Loads the power numbers from `data/power.json` in the repository.
PowerConfigData::part_kind(&self, part_id: &str) -> Option<PowerKind> // What a build part id does in the grid, or `None` for an ordinary part.

game_camp/src/power/grid.rs
pub enum PowerKind { Generator, Solar, Battery, Pole, Floodlight } // What one placed power part does.
PowerKind::from_role(role: &str) -> Option<Self> // Reads a role name from `data/power.json` `parts`.
PowerKind::is_source(self) -> bool // A part that makes energy (the battery only while charged).
PowerKind::is_consumer(self) -> bool // A part that spends energy.
PowerKind::conducts(self) -> bool // Carries power on to other parts: sources and poles do, consumers only take.
pub struct PowerNode { id: u32, kind: PowerKind, pos: Vec3 } // One placed power part.
PowerNode::new(id: u32, kind: PowerKind, pos: Vec3) -> Self
pub struct PowerState { fuel_seconds: HashMap<u32, f32>, battery: f32 } // What the base remembers between frames: fuel left per generator and battery charge.
pub struct PowerFrame { powered: Vec<u32>, input_w: f32, output_w: f32, battery_flow_w: f32, battery_charge: f32, dry_generators: Vec<u32>, deficit_w: f32 } // One frame's power result (for the HUD and the floodlights).
pub fn wire_distance(a: Vec3, b: Vec3) -> f32 // Flat (XZ) distance: wire length is measured on the ground.
pub fn step(nodes: &[PowerNode], state: &mut PowerState, cfg: &PowerConfigData, is_night: bool, day_factor: f32, dt: f32,) -> PowerFrame // The power one frame: which consumers run, what the sources make, what the battery does.
pub fn lit_floodlights(powered: &[u32], cfg: &PowerConfigData) -> Vec<u32> // The powered floodlights that are drawn, capped by `maxFloodlights` (dynamic light budget).

game_camp/src/power/mod.rs
pub mod config
pub mod grid

game_camp/src/reclaim/config.rs
pub struct DropLoot { item: String, count: u32 } // One item line of a supply drop.
pub struct OutpostConfig { trader_offset_m: f32, crate_offset_m: f32, interact_range_m: f32, stock: Vec<DropLoot> } // The outpost a freed town gets at its centre: a trader stall with a small stock and a
pub struct ReclaimConfig { kills_needed: u32, threat_after: f64, drop_every_days: i32, drop_loot: Vec<DropLoot>, outpost: OutpostConfig } // Reclaim numbers: kills and nests needed, the threat a freed town starts at, the drops and the
ReclaimConfig::from_repo() -> Result<Self, String> // Reads data/reclaim.json from the repo.
ReclaimConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the reclaim numbers.
ReclaimConfig::validate(&self) -> Result<(), String> // Checks the numbers are in range.
ReclaimConfig::hud_line(&self, kills: u32, nests_left: usize) -> String // The HUD line while inside an overrun town: `Reclaim: 7/12 zombies, nest: alive`.

game_camp/src/reclaim/mod.rs

game_camp/src/reclaim/state.rs
pub const RECLAIM_SAVE_ID: &str // Save key for the reclaim state.
pub struct TownReclaim { kills: u32, reclaimed: bool, last_drop_day: i32 } // One town's reclaim progress.
pub struct ReclaimState { towns: BTreeMap<String, TownReclaim> } // Every town's reclaim progress, keyed by living-world town id.
ReclaimState::kills(&self, town: &str) -> u32 // Zombies counted so far in `town`.
ReclaimState::is_reclaimed(&self, town: &str) -> bool // True once the town has been freed.
ReclaimState::reclaimed_ids(&self) -> Vec<String> // Every freed town id, sorted (the outpost props and prompts read this).
ReclaimState::add_kills(&mut self, town: &str, count: u32) -> u32 // Adds kills to `town` and returns its new total.
ReclaimState::ready(&self, town: &str, nests_left: usize, cfg: &ReclaimConfig) -> bool // True when a town that is not yet freed has enough kills and no plague nests left.
ReclaimState::liberate(&mut self, town: &str, day: i32) -> bool // Frees `town` on `day`. Returns false when it was already freed.
ReclaimState::due_drops(&mut self, day: i32, cfg: &ReclaimConfig) -> Vec<String> // Freed towns whose supply drop is due on `day`. Each returned town's drop clock restarts.
ReclaimState::to_save(&self) -> serde_json::Value // The save value stored under `reclaim`.
ReclaimState::load_save(&mut self, value: &serde_json::Value) // Restores the saved state. A bad value keeps the current state.

game_camp/src/rescue.rs
pub struct RescueConfig { chance_per_poi: f32, max_survivors: usize, min_dist_from_camp: f32, clear_radius: f32, talk_range: f32, min_zombies_near: usize, per_town: [usize; 2], floor_survivors: usize } // Tuning loaded from `data/rescue.json`.
pub enum RescueLoadError { Io, Json, NotFound } // Errors when loading `data/rescue.json`.
RescueConfig::from_repo() -> Result<Self, RescueLoadError> // Loads rescue configuration from `data/rescue.json` using repo path discovery.
RescueConfig::from_file(path: &Path) -> Result<Self, RescueLoadError> // Loads rescue configuration from an explicit file path.
RescueConfig::from_json(json: &str) -> Result<Self, RescueLoadError> // Parses rescue configuration from JSON text.
pub enum RescueBlocker { NotFound, AlreadyRescued, OutOfRange, ZombiesNearby, TeamFull } // Reason a survivor cannot be rescued right now.
pub struct RescueState { config: RescueConfig, spots: Vec<RescueSpot>, rescued_ids: HashSet<String> } // Tracks unrescued world spots and the set of already-rescued survivor IDs.
RescueState::new(config: RescueConfig, spots: Vec<RescueSpot>) -> Self // Creates a new rescue state from config and deterministic world spots.
RescueState::restore_rescued(&mut self, ids: &[String]) // Applies saved rescued IDs so those survivors never reappear.
RescueState::rescued_ids_sorted(&self) -> Vec<String> // Sorted list of rescued survivor IDs for deterministic saving.
RescueState::active_spots(&self) -> &[RescueSpot] // Active (unrescued) survivor spots remaining in the world.
RescueState::is_rescued(&self, id: &str) -> bool // True if `id` has already been rescued.
RescueState::has_survivor_at_poi(&self, poi_id: &str) -> bool // True if an unrescued survivor is currently placed at `poi_id`.
RescueState::is_area_clear(&self, spot: &RescueSpot, living_zombies: &[Vec3]) -> bool // True when no living zombie is within `config.clear_radius` (flat XZ) of `spot`.
RescueState::nearest_in_range(&self, player_pos: Vec3) -> Option<&RescueSpot> // Closest active survivor within `config.talk_range` (flat XZ) of `player_pos`.
RescueState::can_rescue(&self, id: &str, player_pos: Vec3, living_zombies: &[Vec3], hired_count: usize, max_recruits: usize,) -> Result<(), RescueBlocker> // Validates whether `id` can currently be rescued by the player.
RescueState::prompt_for(&self, player_pos: Vec3, living_zombies: &[Vec3], hired_count: usize, max_recruits: usize,) -> Option<(&RescueSpot, String)> // Interaction prompt when player is within talk range and area is clear of living zombies.
RescueState::try_rescue(&mut self, id: &str, player_pos: Vec3, living_zombies: &[Vec3], recruits: &mut GuildRecruits, max_recruits: usize,) -> Result<GuildRecruit, RescueBlocker> // Rescues `id`, adds them to `recruits` for free with Follow order, and removes the spot.
RescueState::try_rescue_nearest(&mut self, player_pos: Vec3, living_zombies: &[Vec3], recruits: &mut GuildRecruits, max_recruits: usize,) -> Result<GuildRecruit, RescueBlocker> // Rescues the nearest survivor within talk range, if any.
RescueState::joined_message(name: &str) -> String // Toast message shown when a survivor joins the player's team.
pub struct RescueSave { rescued_ids: Vec<String> } // Save slice for rescued survivor IDs stored with the `"guild"` save entry.

game_camp/src/rescue_floor.rs
pub struct FloorRescueSeed { poi_id: String, building_id: String, position: Vec3, yaw: f32 } // A stop-floor POI where a survivor can wait.
pub fn is_climb_floor_poi(poi_id: &str) -> bool // True if `poi_id` names a climb-tower stop floor.
pub fn floor_rescue_spots(seeds: &[FloorRescueSeed], cfg: &RescueConfig, recruits: &[RecruitDef],) -> Vec<RescueSpot> // Builds one rescue spot per seed, up to `cfg.floor_survivors`.

game_camp/src/rescue_place.rs
pub const RESCUE_BUILDINGS: &[&str] // POI building IDs eligible to hold a trapped survivor.
pub const TOWN_RESCUE_BUILDINGS: &[&str] // Town building models eligible to hold a trapped survivor.
pub struct RescueSpot { id: String, poi_id: String, building_id: String, name: String, role: RecruitRole, level: u32, daily_wage: u32, max_health: u32, position: Vec3, yaw: f32 } // A deterministic world spot where a survivor is waiting to be rescued.
RescueSpot::to_recruit(&self) -> GuildRecruit // Converts this rescue spot into a free hired teammate with standing order Follow.
pub fn is_rescue_building(building_id: &str) -> bool // True if `building_id` is a house or shop POI type that can hold a survivor.
pub fn is_town_rescue_building(building: &str) -> bool // True if `building` is an enclosed town building model that can hold a survivor.
pub fn parse_recruit_role(role: &str) -> RecruitRole // Parses a recruit role string from `data/guild.json` into `RecruitRole`.
pub fn place_survivors(world_seed: i32, pois: &[PoiInstance], poi_config: &PoiConfigData, camp_centers: &[Vec3], cfg: &RescueConfig, recruits: &[RecruitDef],) -> Vec<RescueSpot> // Deterministically selects up to `cfg.max_survivors` rescue spots from the given POIs.
pub fn collect_candidate_pois(world_gen: &WorldGenerator) -> Vec<PoiInstance> // Collects candidate POIs across wild chunks around camp, the city, and the lake village.
pub fn place_town_survivors(world_seed: i32, towns: &[TownSite], cfg: &RescueConfig, recruits: &[RecruitDef], id_offset: usize, used_names: &mut HashSet<String>,) -> Vec<RescueSpot> // Deterministically places `cfg.per_town` (e.g. 1-2) rescue spots per town from eligible town lots.
pub fn place_survivors_in_world(world_gen: &WorldGenerator, cfg: &RescueConfig, recruits: &[RecruitDef],) -> Vec<RescueSpot> // Places rescue survivors for a `WorldGenerator` and snaps their Y coordinate to terrain height.

game_camp/src/team_anim.rs
pub enum NpcAnimRole { Fighter, Guard, Scavenger, CampGuard, Resident } // Role determining weapon stance and attack clip for a teammate or camp NPC.
pub struct TeamLodConfig { near_distance: f32, mid_distance: f32, far_offscreen_distance: f32, near_interval: f32, mid_interval: f32, far_interval: f32, offscreen_near_interval: f32, offscreen_far_interval: f32 } // Distance-based LOD update intervals from `data/team_anim.json`.
TeamLodConfig::interval(&self, distance: f32, on_screen: bool) -> f32 // Returns the `HumanoidAnimator::set_update_interval` value for `distance` and `on_screen`.
pub struct RoleAnimConfig { weapon: String, attack_clip: String, attack_speed: f32, is_ranged: bool } // Weapon and attack clip configuration for one NPC role.
pub struct TeamRolesConfig { fighter: RoleAnimConfig, guard: RoleAnimConfig, scavenger: RoleAnimConfig, camp_guard: RoleAnimConfig } // Per-role animation definitions from `data/team_anim.json`.
pub struct TeamAnimConfig { version: u32, lod: TeamLodConfig, roles: TeamRolesConfig, walk_speed: f32, run_speed: f32, hit_clip: String, hit_speed: f32, hit_damage_threshold: f32 } // Root configuration loaded from `data/team_anim.json`.
TeamAnimConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses a `TeamAnimConfig` from JSON text.
TeamAnimConfig::from_repo() -> Result<Self, String> // Loads `data/team_anim.json` from the repository root.
TeamAnimConfig::load_shared() -> &'static Self // Loads and caches the shared `data/team_anim.json`, falling back to defaults.
TeamAnimConfig::role_config(&self, role: NpcAnimRole) -> Option<&RoleAnimConfig> // Returns the weapon/attack configuration for `role`, or `None` for unarmed residents.
pub struct NpcAnimTrack { was_attacking: bool, was_downed: bool } // Per-NPC edge-trigger memory across frames so one-shot actions fire once per transition.
pub struct NpcAnimInput<'a> { role: NpcAnimRole, companion_anim: Option<CompanionAnim>, camp_clip: Option<&'a str>, aiming_at_target: bool, just_fired: bool, just_hit: bool, velocity: Vec3, yaw: f32, distance_to_camera: f32, on_screen: bool } // Frame input for [`plan_npc_anim`].
pub struct NpcAnimPlan<'a> { weapon: Option<&'a str>, aiming: bool, gun_fired: bool, action_clip: Option<(&'a str, f32)>, play_die: bool, reset_alive: bool, held_pose: Option<&'a str>, move_velocity: Vec3, move_speed: f32, yaw: f32, lod_interval: f32 } // Resolved `HumanoidAnimator` commands for one NPC this frame.
pub fn plan_npc_anim<'a>(cfg: &'a TeamAnimConfig, input: &NpcAnimInput<'a>, track: &mut NpcAnimTrack,) -> NpcAnimPlan<'a> // Maps an NPC's gameplay state to `HumanoidAnimator` parameters and one-shot triggers.

game_camp/src/team_anim/companion.rs

game_camp/src/towers/config.rs
pub struct TowerConfigData { count: u32, search_radius_m: f32, search_step_m: f32, hill_probe_m: f32, min_spacing_m: f32, reveal_radius_m: f32, climb_seconds: f32, interact_range_m: f32, top_height_m: f32, platform_half_m: f32, leg_half_m: f32, leg_height_m: f32, model: String, marker_label: String, marker_color: String } // Every radio tower number and name (data/towers.json).
TowerConfigData::from_repo() -> Result<Self, String> // Reads data/towers.json from the repo.
TowerConfigData::from_json(text: &str) -> Result<Self, String> // Parses and checks the tower numbers.
TowerConfigData::validate(&self) -> Result<(), String> // Checks the numbers are usable (a bad file turns towers off instead of panicking).

game_camp/src/towers/mod.rs

game_camp/src/towers/place.rs
pub struct TowerSpot { id: String, position: Vec2 } // One radio tower placed in the world (XZ metres).
pub fn place_towers(seed: i32, cfg: &TowerConfigData, height: impl Fn(f32, f32) -> f32, blocked: impl Fn(Vec2) -> bool,) -> Vec<TowerSpot> // Places `count` towers on the highest hills within `searchRadiusM` of the origin, deterministic

game_camp/src/towers/state.rs
pub const TOWERS_SAVE_ID: &str // Save key in `systems.extra` for the climbed towers.
pub struct Tower { id: String, position: Vec2, climbed: bool } // One radio tower in the world.
pub struct Towers { list: Vec<Tower>, pending: Vec<usize> } // Every radio tower plus the climbs not yet shown on the map this frame.
Towers::new(spots: &[TowerSpot]) -> Self // Fresh towers at the placed spots.
Towers::climb(&mut self, index: usize) -> bool // Climbs tower `index`. False when the index is wrong or it was already climbed.
Towers::is_climbed(&self, index: usize) -> bool // True when tower `index` was climbed.
Towers::climbed_count(&self) -> usize // How many towers were climbed.
Towers::take_pending(&mut self) -> Vec<Vec2> // Positions of the towers climbed since the last call (the map reveals them once).
Towers::to_save(&self) -> serde_json::Value // The save value stored under [`TOWERS_SAVE_ID`].
Towers::load_save(&mut self, value: &serde_json::Value) // Restores the climbed flags by tower id. Unknown ids and bad entries are skipped.
pub fn reveal_tower_fog(map: &mut MapExplore, centre: Vec2, radius: f32) -> usize // Reveals the map fog around a climbed tower. Returns how many cells were new.

game_camp/src/traps/config.rs
pub struct TrapConfigData { active_range_m: f32, check_every_s: f32, remove_range_m: f32, interact_range_m: f32, kinds: HashMap<String, TrapKindDef> } // Every trap number and name (data/traps.json).
pub struct TrapKindDef { name: String, part: String, item: String, model: String, damage: f32, slow_seconds: f32, radius_m: f32, uses: u32, cooldown_s: f32, light_radius_m: f32, light_seconds: f32, noise_radius_m: f32, range_m: f32, ammo_item: String, max_ammo: u32, ammo_per_shot: u32, power_per_shot: f32 } // One trap kind: what it costs, hits and how long it lasts.
TrapConfigData::from_repo() -> Result<Self, String> // Reads data/traps.json from the repo.
TrapConfigData::from_json(text: &str) -> Result<Self, String> // Parses and checks the trap numbers.
TrapConfigData::validate(&self) -> Result<(), String> // Checks the numbers are usable (a bad file turns traps off instead of panicking).
TrapConfigData::kind_for_part(&self, part: &str) -> Option<(&str, &TrapKindDef)> // The kind placed by a build part id.
TrapConfigData::kind_for_item(&self, item: &str) -> Option<(&str, &TrapKindDef)> // The kind of an item id.

game_camp/src/traps/mod.rs

game_camp/src/traps/state.rs
pub const TRAPS_SAVE_ID: &str // Save key in `systems.extra` for the placed traps.
pub struct Trap { id: u64, kind: String, position: Vec3, yaw: f32, uses_left: u32, ammo: u32, cooldown: f32, burning_s: f32 } // One trap placed in the world.
pub struct Traps { list: Vec<Trap>, next_id: u64 } // Every placed trap, with ids that stay unique across saves.
Traps::place(&mut self, kind: &str, cfg: &TrapConfigData, position: Vec3, yaw: f32,) -> Option<u64> // Places a trap of `kind` (from the data) at a spot. None when the kind is unknown.
Traps::remove(&mut self, id: u64) -> Option<Trap> // Drops the trap with this id.
Traps::remove_nearest(&mut self, at: Vec3, max_dist: f32) -> Option<Trap> // Drops the trap nearest `at` within `max_dist`.
Traps::is_empty(&self) -> bool // True when no trap is placed.
Traps::len(&self) -> usize // How many traps are placed.
Traps::to_save(&self) -> serde_json::Value // The save value stored under [`TRAPS_SAVE_ID`].
Traps::load_save(&mut self, value: &serde_json::Value) // Restores the placed traps. Bad entries are skipped.

game_camp/src/traps/trigger.rs
pub struct TrapTarget { id: u64, position: Vec3 } // One zombie (or other thing a trap may hit) near the player.
pub enum TrapEvent { Hit, Shot, Flare } // What one trap did this tick, for the game to apply to the world.
Traps::tick(&mut self, cfg: &TrapConfigData, dt: f32, targets: &[TrapTarget], powered: bool,) -> Vec<TrapEvent> // Steps every trap for `dt` seconds against the targets: damage and slow, turret shots,

game_camp/src/workstations/config.rs
pub struct StationItem { id: String, count: u32 } // One ingredient or result line: an item id and how many (same shape as recipes.json).
StationItem::new(id: impl Into<String>, count: u32) -> Self
StationItem::label(&self) -> String // "2 Iron Ore" style label for prompts.
pub struct StationXp { skill: String, amount: f32 } // Skill XP a finished station recipe gives.
pub struct StationRecipeDef { id: String, name: String, inputs: Vec<StationItem>, outputs: Vec<StationItem>, seconds: f32, xp: Option<StationXp> } // One recipe a workstation can run.
pub struct PassiveDef { item: String, seconds: f32, max: u32 } // A station that makes something by itself over time (rain collector).
pub struct StationDef { name: String, model: String, range: f32, max_queue: usize, recipes: Vec<StationRecipeDef>, passive: Option<PassiveDef> } // One workstation kind: its name, model, reach, recipes and optional passive output.
pub struct WorkstationsConfigData { stations: BTreeMap<String, StationDef> } // Shape of `data/workstations.json`.
pub enum WorkstationsLoadError { Io, Parse, Validation }
pub struct WorkstationsConfig // Loader and validator for `data/workstations.json`.
WorkstationsConfig::from_repo() -> Result<WorkstationsConfigData, WorkstationsLoadError> // Loads the real file from the repository root.
WorkstationsConfig::load(path: &Path) -> Result<WorkstationsConfigData, WorkstationsLoadError> // Reads and validates a workstations.json at `path`.
WorkstationsConfig::from_json(text: &str) -> Result<WorkstationsConfigData, WorkstationsLoadError> // Parses workstations.json text and validates it.
WorkstationsConfig::validate(data: &WorkstationsConfigData) -> Result<(), WorkstationsLoadError> // Checks that every station can actually run something and that counts are sane.

game_camp/src/workstations/manager.rs
pub const WORKSTATIONS_SAVE_ID: &str // Save key of the workstation manager.
pub const USE_REACH: f32 // Default reach when a station definition has none.
pub const USE_FACING_DOT: f32 // How much the player must face a station to use it.
pub struct PlacedStation { part_id: u32, kind: String, position: Vec3, queue: StationQueue, passive_elapsed: f32, passive_ready: u32 } // One station standing in the world.
pub struct StationEvent { part_id: u32, kind: String, name: String, outputs: Vec<StationItem>, xp_skill: String, xp: f32 } // Something a finished job did, for toasts and skill XP.
pub enum UseOutcome { Collected, Started, Full, Missing, Nothing } // What pressing E at a station did.
pub struct WorkstationManager { config: WorkstationsConfigData, stations: BTreeMap<u32, PlacedStation>, restored: BTreeMap<u32, StationSave> } // All placed workstations and their queues.
WorkstationManager::new(config: WorkstationsConfigData) -> Self
WorkstationManager::from_repo() -> Result<Self, WorkstationsLoadError> // Loads `data/workstations.json` from the repository root.
WorkstationManager::config(&self) -> &WorkstationsConfigData
WorkstationManager::placed(&self) -> &BTreeMap<u32, PlacedStation>
WorkstationManager::station(&self, part_id: u32) -> Option<&PlacedStation>
WorkstationManager::def(&self, kind: &str) -> Option<&StationDef>
WorkstationManager::is_station_part(&self, part: &str) -> bool // True when this build part id is one of our station kinds.
WorkstationManager::sync_from_base(&mut self, base: &BaseState) // Matches the stations to the station parts standing in the base:
WorkstationManager::tick(&mut self, dt: f32) -> Vec<StationEvent> // Advances every station queue and passive producer by `dt` seconds.
WorkstationManager::nearest(&self, pos: Vec3, facing: Vec3) -> Option<u32> // Nearest station in front of the player, within its own reach.
WorkstationManager::prompt(&self, part_id: u32, bag: &Inventory) -> Option<String> // The "[E] ..." line for a station, or None when it is not a station.
WorkstationManager::use_station(&mut self, part_id: u32, bag: &mut Inventory) -> UseOutcome // E at a station: collect what is ready first, otherwise start the first
WorkstationManager::to_save(&self) -> Value // Writes every station queue (part ids are stable in the base save).
WorkstationManager::from_save(&mut self, data: &Value) // Reads saved queues; they attach to their parts on the next sync.

game_camp/src/workstations/mod.rs
pub mod config
pub mod manager
pub mod queue

game_camp/src/workstations/queue.rs
pub struct QueuedJob { recipe_id: String, name: String, inputs: Vec<StationItem>, outputs: Vec<StationItem>, seconds: f32, elapsed: f32, xp_skill: String, xp: f32 } // One queued job with its own timer.
QueuedJob::new(def: &StationRecipeDef) -> Self // A fresh job from a recipe definition.
QueuedJob::remaining(&self) -> f32 // Seconds left on this job (never below 0).
QueuedJob::progress(&self) -> f32 // Share done from 0.0 to 1.0.
pub struct FinishedJob { recipe_id: String, name: String, outputs: Vec<StationItem>, xp_skill: String, xp: f32 } // A job that just finished, reported by [`StationQueue::tick`].
pub fn merge_item(list: &mut Vec<StationItem>, id: &str, count: u32) // Adds `count` of `id` into a list, merging with an existing line.
pub struct StationQueue { jobs: Vec<QueuedJob>, ready: Vec<StationItem> } // Ordered jobs and the finished outputs waiting to be picked up.
StationQueue::new() -> Self
StationQueue::jobs(&self) -> &[QueuedJob]
StationQueue::ready(&self) -> &[StationItem]
StationQueue::ready_mut(&mut self) -> &mut Vec<StationItem>
StationQueue::len(&self) -> usize
StationQueue::is_empty(&self) -> bool
StationQueue::front(&self) -> Option<&QueuedJob> // The job running right now (the first in line).
StationQueue::enqueue(&mut self, def: &StationRecipeDef) // Adds a job at the back of the line.
StationQueue::tick(&mut self, dt: f32) -> Vec<FinishedJob> // Advances the front job by `dt` seconds. Returns every job that finished
StationQueue::take_ready(&mut self) -> Vec<StationItem> // Takes all finished outputs out of the queue.
StationQueue::clear(&mut self) // Drops every job and finished output.

game_camp/src/world_aging/config.rs
pub struct WorldAgingConfig { first_day: i32, lamp_dead_per_day: f32, lamp_dead_max_share: f32, loot_fresh_per_day: f32, loot_fresh_floor: f32, vine_per_day: f32, vine_max_share: f32, vine_max_strips: u32, vine_height_m: f32, vine_width_m: f32, vine_spread_m: f32, seed: u32 } // The whole of `data/world_aging.json`. Shares are fractions in `0..=1`.
WorldAgingConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text of `data/world_aging.json`.
WorldAgingConfig::from_repo() -> Result<Self, String> // Reads `data/world_aging.json` from the repo.

game_camp/src/world_aging/decay.rs
pub fn days_passed(cfg: &WorldAgingConfig, day: i32) -> f32 // Whole game days past `first_day` (zero on and before the first day).
pub fn pos_hash(x: f32, z: f32, seed: u32, salt: u32) -> f32 // Seeded hash in `[0, 1)` of a world position (x and z) and a salt.
pub fn lamp_dead_share(cfg: &WorldAgingConfig, day: i32) -> f32 // Share of street and house lamps that are dead for good on `day`.
pub fn lamp_is_dead(cfg: &WorldAgingConfig, x: f32, z: f32, day: i32) -> bool // True when the lamp at `(x, z)` is dead on `day`. Once dead it stays dead, because
pub fn fresh_food_chance(cfg: &WorldAgingConfig, base: f32, day: i32) -> f32 // Fresh-food loot chance on `day`: the base chance, less what the days have taken,

game_camp/src/world_aging/mod.rs

game_camp/src/world_aging/save.rs
pub const SAVE_KEY: &str // The key this block is saved under.
pub struct WorldAgingSave { highest_day: i32 } // The highest game day seen, so the world never looks younger after a reload.
WorldAgingSave::observe(&mut self, day: i32) -> i32 // Records `day` and returns the day the world ages by (never lower than before).
pub fn journal_line(day: i32) -> String // The journal line that shows the world age.

game_camp/src/world_aging/vines.rs
pub struct WallSpot { pos: [f32; 3], yaw: f32 } // One wall spot that could carry vines: its base point (y is the ground under it) and yaw.
pub struct VineStrip { pos: [f32; 3], yaw: f32, height_m: f32, width_m: f32 } // One vine strip to draw: its bottom centre, the wall yaw, and its size.
pub fn vine_wall_share(cfg: &WorldAgingConfig, day: i32) -> f32 // Share of walls with vines on `day`. Never above `vine_max_share`.
pub fn vine_strips(cfg: &WorldAgingConfig, day: i32, walls: &[WallSpot]) -> Vec<VineStrip> // Vine strips for the given wall spots on `day`. Each wall that is picked gets

game_camp/src/world_events/config.rs
pub struct EventDef { id: String, weight: f32, title: String, hud_text: String, journal_text: String, acid_damage_per_second: f32, fuel_price_mult: f32, fuel_loot_mult: f32, trader_price_mult: f32, trader_stock_mult: f32, zombie_speed_mult: f32, zombie_spawn_mult: f32, mega_herd_extra: u32 } // One kind of curveball event: its text and what it changes while it runs.
pub struct WorldEventsConfig { why: Option<String>, every_days_min: i32, every_days_max: i32, duration_days_min: i32, duration_days_max: i32, first_event_day: i32, banner_seconds: f32, events: Vec<EventDef> } // All world-event tuning: the cadence and the event table.
pub enum WorldEventsLoadError { Io, Parse, Validation }
WorldEventsConfig::from_repo() -> Result<Self, WorldEventsLoadError> // Reads data/world_events.json from the repo.
WorldEventsConfig::load(path: &Path) -> Result<Self, WorldEventsLoadError> // Reads a world_events.json file at `path`.
WorldEventsConfig::from_json(text: &str) -> Result<Self, WorldEventsLoadError> // Parses world_events.json text and checks the numbers.
WorldEventsConfig::event(&self, id: &str) -> Option<&EventDef> // The event with this id, if the table has it.

game_camp/src/world_events/effects.rs
pub struct EventEffects { acid_damage_per_second: f32, fuel_price_mult: f32, fuel_loot_mult: f32, trader_price_mult: f32, trader_stock_mult: f32, zombie_speed_mult: f32, zombie_spawn_mult: f32, mega_herd_extra: u32 } // The effect numbers of one running event (neutral when no event runs).
EventEffects::none() -> Self // Nothing running: every multiplier is 1 and no damage.
EventEffects::of(def: &EventDef) -> Self // The effects of one event definition.
EventEffects::night_zombie(&self, night: bool) -> (f32, f32) // Speed and spawn multipliers for zombies, applied only at night.

game_camp/src/world_events/mod.rs

game_camp/src/world_events/state.rs
pub const WORLD_EVENTS_SAVE_ID: &str // Save key of the world events in `systems.extra`.
pub struct ActiveEvent { id: String, title: String, hud_text: String, journal_text: String, started_day: i32, ends_day: i32, effects: EventEffects } // One event that is running (or just started).
pub enum EventChange { Started, Ended } // What one day check changed, for the banner and the message line.
pub struct WorldEventsState { config: WorldEventsConfig, seed: i32, current: Option<ActiveEvent>, next_day: i32, last_day: i32 } // The curveball calendar: which event runs, when the next one is due, and the last day seen.
WorldEventsState::new(config: WorldEventsConfig, seed: i32) -> Self // A fresh calendar: no event yet, the first one due on the config's first day.
WorldEventsState::config(&self) -> &WorldEventsConfig
WorldEventsState::seed(&self) -> i32
WorldEventsState::current(&self) -> Option<&ActiveEvent> // The event running now, if any.
WorldEventsState::effects(&self) -> EventEffects // What the running event changes (neutral when none runs).
WorldEventsState::roll_index(seed: i32, day: i32, config: &WorldEventsConfig) -> usize // Weighted, deterministic pick for `day`: the same seed and day always give the same event.
WorldEventsState::tick(&mut self, day: i32) -> Vec<EventChange> // Once per day: ends an event on its last day and starts the next one when it is due.
WorldEventsState::to_save(&self) -> Value // The state as JSON for `systems.extra["world_events"]`.
WorldEventsState::from_save(&mut self, value: &Value) -> Result<(), String> // Restores the state. A damaged value clears the running event and returns Err.
