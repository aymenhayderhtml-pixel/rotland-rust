game_core/src/actions.rs
pub struct Actions { move_vec: Vec2, sprint: bool, crouch: bool, jump: bool, toggle_camera: bool, zoom: f32, aim: bool, look_delta: (f32, f32) } // Player input actions for one frame, mapped from raw device input.

game_core/src/armor.rs
pub struct ArmorItemDef { slot: String, reduce: f32, weight: f32, noise: f32 } // One wearable armor item entry in `data/armor.json`.
pub struct ArmorConfig { max_reduce: f32, items: BTreeMap<String, ArmorItemDef> } // Armor configuration loaded from `data/armor.json`.
ArmorConfig::from_repo() -> Result<Self, String> // Loads `data/armor.json` from the repository root.
ArmorConfig::load(path: &Path) -> Result<Self, String> // Reads an armor JSON file at `path`.
ArmorConfig::from_json(raw: &str) -> Result<Self, String> // Parses armor configuration from JSON text.
pub fn armor_reduction(inventory: &Inventory, cfg: &ArmorConfig) -> f32 // Sums the best `reduce` per armor slot carried in `inventory`, capped at `cfg.max_reduce`.
pub fn armor_weight(inventory: &Inventory, cfg: &ArmorConfig) -> f32 // Total weight in kg of the best armor piece per slot carried in `inventory`.
pub fn armor_run_noise(inventory: &Inventory, cfg: &ArmorConfig) -> f32 // Run noise of the worn armor: the sum of the best piece per slot. Heavier metal is louder.
pub fn apply_armor_damage(damage: f32, reduction: f32) -> f32 // Applies armor damage reduction to a raw bite damage `d`: `d * (1 - reduction)`.

game_core/src/damage.rs
pub struct DamageInfo { amount: f32, source: Option<u64>, hit_point: Vec3, direction: Vec3, damage_type: String, headshot: bool, leg_hit: bool } // One hit on anything with health (port of scripts/Combat/DamageInfo.cs).
DamageInfo::new(amount: f32) -> Self // A plain hit of the given amount with no source and the "generic" tag.

game_core/src/dev_panel.rs
pub const FPS_HISTORY_CAPACITY: usize // Number of recent frame durations retained by [FpsHistory].
pub const FRAME_MS_60FPS: f32 // Frame-time budget in milliseconds for 60 FPS (1000 / 60).
pub const FRAME_MS_30FPS: f32 // Frame-time budget in milliseconds for 30 FPS (1000 / 30).
pub const DEV_TELEPORT_GROUND_OFFSET: f32 // Vertical clearance added above ground height when teleporting the player (metres).
pub const DEV_ZOMBIE_SPAWN_DISTANCE: f32 // Forward distance in front of the player where dev-spawned zombies appear (metres).
pub const DEV_KILL_ZOMBIE_RADIUS: f32 // Radius around the player cleared by the "Kill all zombies" button (metres).
pub const DEV_KILL_ZOMBIE_DAMAGE: f32 // Lethal damage dealt per zombie by the "Kill all zombies" dev action.
pub const DEV_DEFAULT_POI_OFFSET: f32 // Fallback radial offset from a POI centre when building dimensions are unknown (metres).
pub const DEV_POI_APPROACH_BUFFER: f32 // Extra clearance outside a POI lot reach + margin when teleporting adjacent to it (metres).
pub const DEV_ZOMBIE_TYPES: &[&str] // Spawnable zombie kinds defined in data/zombies.json.
pub const DEV_ALL_ITEM_IDS: &[&str] // Sorted catalogue of all item ids defined in data/items.json.
pub struct FpsHistory { samples: [f32; FPS_HISTORY_CAPACITY], len: usize } // Fixed-capacity ring buffer storing up to 300 chronological frame durations in milliseconds.
FpsHistory::new() -> Self // Creates an empty frame-time history buffer.
FpsHistory::push(&mut self, ms: f32) // Appends a frame duration in milliseconds, dropping the oldest sample once full.
FpsHistory::len(&self) -> usize // Number of recorded frame samples (`0..=300`).
FpsHistory::is_empty(&self) -> bool // Returns `true` if no frame durations have been recorded yet.
FpsHistory::as_slice(&self) -> &[f32] // Chronological slice of recorded frame durations in milliseconds (oldest to newest).
FpsHistory::avg_ms(&self) -> f32 // Mean frame duration in milliseconds, or `0.0` when empty.
FpsHistory::max_ms(&self) -> f32 // Maximum frame duration in milliseconds, or `0.0` when empty.
pub fn parse_at_flag(s: &str) -> Option<(f32, f32)> // Parses comma-separated world coordinates "X,Z" for the --at=X,Z CLI flag and custom teleport.
pub fn filter_items<'a>(items: &'a [&'a str], query: &str) -> Vec<&'a str> // Filters items by case-insensitive substring match against query.
pub fn dev_zombie_spawn_spot(player_pos: Vec3, player_yaw: f32, distance: f32) -> Vec3 // Computes the world target point `distance` metres in front of the player using Godot yaw.
pub fn dev_adjacent_poi_spot(player_pos: Vec3, poi_pos: Vec3, offset: f32) -> Vec3 // Offsets a POI centre horizontally toward the player so teleporting lands adjacent to the lot.

game_core/src/difficulty/config.rs
pub struct DifficultyPresetData { id: String, name: String, zombies: f32, loot: f32, damage: f32, death: String }
pub struct DeathRuleData { id: String, name: String }
pub struct DifficultyConfigData { min_multiplier: f32, max_multiplier: f32, step: f32, default_preset: String, presets: Vec<DifficultyPresetData>, death_rules: Vec<DeathRuleData> } // Difficulty settings shape from data/difficulty.json (port of scripts/Difficulty/DifficultyConfigData.cs and DifficultyConfig.cs).
DifficultyConfigData::from_repo() -> Result<Self, Box<dyn std::error::Error>>
DifficultyConfigData::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
DifficultyConfigData::from_json(text: &str) -> Result<Self, serde_json::Error>
DifficultyConfigData::validate(&self) -> Result<(), String> // Validates preset death rules and default preset, matching C# DifficultyConfig.Load.
DifficultyConfigData::preset(&self, id: &str) -> Option<&DifficultyPresetData> // Finds a preset by id.
DifficultyConfigData::death_rule_name(&self, rule: DeathRule) -> &str // Name of the death rule shown to the player, or its id if not found.
DifficultyConfigData::loot_multiplier(&self, preset_id: &str) -> f32 // Returns the loot multiplier for a preset, or 1.0 if not found.
DifficultyConfigData::default_loot_multiplier(&self) -> f32 // Returns the loot multiplier for the default preset ("normal").

game_core/src/difficulty/death_bag.rs
pub struct DeathBag { pos: Vec3, items: Vec<ItemStack> } // The newest bag of lost items. Dying again replaces it.
pub fn lost_stacks(before: &[Option<ItemStack>], after: &[Option<ItemStack>]) -> Vec<ItemStack> // What was lost by a death rule: per slot, the count that is gone from `before` to `after`.
pub fn take_back(items: &mut Vec<ItemStack>, inv: &mut Inventory) -> u32 // Puts as many bag items back into `inv` as fit. What does not fit stays in `items`.

game_core/src/difficulty/death_rule.rs
pub enum DeathRule { LoseAll, KeepHalf, KeepAll } // What happens to carried items and equipment on player death.
DeathRule::id(&self) -> &'static str // Saved string id ("lose_all", "keep_half", "keep_all").
DeathRule::from_id(id: &str) -> Option<Self> // Parses a death rule id, returning None for unknown values.
DeathRule::apply_to_inventory(&self, inventory: &mut Inventory, rng: &mut impl FnMut() -> f32,) -> DeathPenaltyResult // Applies the death penalty to an inventory.
DeathRule::apply_to_inventory_with_seed(&self, inventory: &mut Inventory, seed: u64,) -> DeathPenaltyResult // Convenience helper using a pseudo-random seed (PCG-like LCG).
pub struct DeathPenaltyResult { lost_count: u32, lost_value: u32 } // Tally of items and total dollar value lost upon player death.
pub fn tally_inventory(inventory: &Inventory) -> (u32, u32) // Counts carried items and their total dollar value without altering the inventory.

game_core/src/difficulty/mod.rs

game_core/src/difficulty/run.rs
pub struct RunDifficulty { current: DifficultySettings } // Runtime difficulty applied during gameplay (port of scripts/Difficulty/RunDifficulty.cs).
RunDifficulty::new(current: DifficultySettings) -> Self
RunDifficulty::scale_incoming(&self, damage_type: &str, is_player: bool, amount: f32) -> f32 // Scales zombie bite damage dealt to the player.

game_core/src/difficulty/settings.rs
pub struct DifficultySettings { zombie_amount: f32, loot_amount: f32, zombie_damage: f32, death: DeathRule } // One world's difficulty settings (port of scripts/Difficulty/DifficultySettings.cs).
DifficultySettings::new(zombie_amount: f32, loot_amount: f32, zombie_damage: f32, death: DeathRule) -> Self
DifficultySettings::from_preset(preset: &DifficultyPresetData, config: &DifficultyConfigData) -> Self // Settings configured from a preset definition.
DifficultySettings::default_preset(config: &DifficultyConfigData) -> Self // The default preset (Normal), as a new game starts with.
DifficultySettings::label(&self, config: &DifficultyConfigData) -> String // Returns the preset name these values match, or "Custom".
DifficultySettings::same_as(&self, other: &Self) -> bool // True if all multipliers and death rules match approximately (epsilon 0.001).
DifficultySettings::clamped(&self, config: &DifficultyConfigData) -> Self // Keeps each multiplier inside the range from data/difficulty.json.
DifficultySettings::to_save(&self) -> serde_json::Value // Converts to Godot save dictionary format.
DifficultySettings::from_save(data: &serde_json::Value, config: &DifficultyConfigData) -> Self // Reads saved values, defaulting to Normal if fields are absent, and clamping.

game_core/src/dir.rs
pub fn yaw_forward(yaw: f32) -> Vec3 // Forward unit vector for a given yaw angle in radians.
pub fn yaw_right(yaw: f32) -> Vec3 // Right unit vector perpendicular to `yaw_forward(yaw)`.

game_core/src/fire/config.rs
pub enum FuelKind { Grass, Bush, Wood, Bare, Road, Water, Stone, Snow } // What a ground cell is made of, for fire. Bare ground, roads, water, stone and snow never burn.
pub struct FuelDef { burnable: bool, burn_s: f32, spread_mul: f32 } // How one fuel kind burns (an entry of `fuel` in `data/fire.json`).
pub struct FuelTable { grass: FuelDef, bush: FuelDef, wood: FuelDef, bare: FuelDef, road: FuelDef, water: FuelDef, stone: FuelDef, snow: FuelDef } // The fuel table: one entry per fuel kind.
FuelTable::def(&self, kind: FuelKind) -> FuelDef // The burn rules for one fuel kind.
pub struct FireDamage { min_intensity: f32, zombie_per_s: f32, player_per_s: f32 } // Hurt per second from fire (the `damage` entry).
pub struct MolotovFire { radius_m: f32, pool_s: f32 } // Molotov numbers (the `molotov` entry).
pub struct FireDraw { flame_cells_max: usize, lights_max: usize, decal_radius_m: f32, mark_lift_m: f32, char_color: [u8; 4] } // Drawing budgets (the `draw` entry).
pub struct FireConfig { cell_m: f32, road_half_m: f32, camp_safe_m: f32, sim_radius_m: f32, max_burning: usize, max_burnt: usize, ignite_intensity: f32, spread_per_s: f32, wind_ref_mps: f32, wind_downwind_k: f32, wind_upwind_k: f32, rise_per_s: f32, douse_per_s: f32, wet_out: f32, wet_slow: f32, fuel: FuelTable, damage: FireDamage, explosion_radius_m: f32, molotov: MolotovFire, draw: FireDraw } // Every fire number.
FireConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text and checks the ranges.
FireConfig::load() -> Result<Self, String> // Loads `data/fire.json` from the repository.

game_core/src/fire/grid.rs
pub struct FireGrid { cfg: FireConfig, seed: u64, step_no: u64, cells: BTreeMap<(i32, i32), CellState>, fuel: BTreeMap<(i32, i32), FuelKind>, burnt: VecDeque<(i32, i32)> } // The whole fire state of the world (cells that are not plain ground).

game_core/src/fire/grid/access.rs
FireGrid::new(cfg: FireConfig, seed: u64) -> Self // An empty grid (no fire) with this config and seed.
FireGrid::cfg(&self) -> &FireConfig
FireGrid::cell_of(&self, p: Vec2) -> (i32, i32) // The cell a world point (x, z) is in.
FireGrid::centre(&self, cell: (i32, i32)) -> Vec2 // The centre of a cell in world metres (x, z).
FireGrid::state(&self, cell: (i32, i32)) -> Option<CellState> // The state of a cell, or None for plain ground.
FireGrid::fuel_at(&mut self, cell: (i32, i32), sample: &impl Fn(Vec2) -> FuelKind) -> FuelKind // Fuel of a cell, sampled once at its centre and then remembered.
FireGrid::counts(&self) -> FireCounts // How many cells are burning, in a flame pool, and burnt.
FireGrid::burning_cells(&self) -> Vec<(Vec2, f32, bool)> // Burning cells as (centre, intensity, pool), in a fixed order.
FireGrid::lit_cells(&self) -> Vec<(i32, i32)> // Every cell that is burning or burnt, in a fixed order.
FireGrid::burnt_cells(&self) -> Vec<Vec2> // Char marks as cell centres, oldest first.

game_core/src/fire/grid/ignite.rs
FireGrid::ignite_area(&mut self, centre: Vec2, radius: f32, pool_s: f32, sample: &impl Fn(Vec2) -> FuelKind, safe: &impl Fn(Vec2) -> bool,) -> usize // Lights every cell whose centre is within `radius` of `centre` that can burn (a molotov burst

game_core/src/fire/grid/step.rs
FireGrid::step(&mut self, dt: f32, env: &super::FireEnv, centre: Vec2, sample: &impl Fn(Vec2) -> FuelKind, safe: &impl Fn(Vec2) -> bool,) // Advances the fire by `dt` seconds. Every burning cell rises, burns out to char and goes out in

game_core/src/fire/grid/types.rs
pub enum CellState { Burning, Burnt } // The state of a cell that is not plain ground.
pub struct FireEnv { wind: Vec2, wetness: f32, raining: bool } // What the weather is doing to the fire this step.
pub struct FireCounts { burning: usize, pools: usize, burnt: usize } // How many cells are in each state.

game_core/src/fire/mod.rs

game_core/src/fire/spread.rs
pub fn wind_factor(cfg: &FireConfig, dir: Vec2, wind: Vec2) -> f32 // Scales the spread chance by the wind. `dir` is the unit step from a burning cell to its
pub fn spread_rate(cfg: &FireConfig, def: &FuelDef, intensity: f32, dir: Vec2, wind: Vec2, wetness: f32) -> f32 // Chance per second (before the time step) that burning cell `intensity` lights a neighbour
pub fn roll(seed: u64, cell: (i32, i32), step: u64) -> f32 // A deterministic value in 0..1 for one cell, one step and one seed. The same inputs always give
pub fn damage_per_s(cfg: &FireConfig, intensity: f32, zombie: bool) -> f32 // Hurt per second from flames of `intensity` (0..1). `zombie` picks the zombie or the player rate.

game_core/src/footprints/config.rs
pub struct FootprintConfig { max_footprints: usize, lifetime_sec: f32, fade_sec: f32, stride_m: f32, sprint_stride_m: f32, side_offset_m: f32, size_m: f32, lift_m: f32, far_skip_m: f32, wet_ground_min: f32 } // Footprint settings.
FootprintConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text and checks the numbers.
FootprintConfig::surface_for(&self, biome_key: &str, wetness: f32) -> Option<Surface> // What a step leaves on this ground: snow and swamp always, other ground when `wetness` is high enough.
FootprintConfig::load() -> Result<Self, String> // Loads `data/footprints.json` from the repository.

game_core/src/footprints/mod.rs

game_core/src/footprints/pool.rs
pub enum Surface { Snow, Mud } // What a print is left in.
pub struct Footprint { pos: Vec3, surface: Surface, age: f32 } // One print on the ground (world position, feet on the ground) with its age in seconds.
pub struct StepTrail { last: Option<Vec2>, right: bool } // Walking distance tracker: a step is due every `stride` metres, and the feet alternate sides.
pub fn step_due(trail: &mut StepTrail, pos: Vec2, stride_m: f32) -> Option<bool> // Returns `Some(right_foot)` when `pos` is at least `stride_m` from the last step.
pub struct FootprintPool { ring: Ring<Footprint>, lifetime: f32, fade: f32 } // The ring of prints and their fading.
FootprintPool::new(cfg: &FootprintConfig) -> Self // An empty pool sized and timed from the config.
FootprintPool::push(&mut self, pos: Vec3, surface: Surface) // Adds a print at `pos` (feet on the ground). A print on a foot's side is placed by the caller.
FootprintPool::tick(&mut self, dt: f32) // Ages every print by `dt` seconds.
FootprintPool::scale_at(&self, age: f32) -> f32 // Scale of a print at `age`: 1 while fresh, fading to 0 over the last `fade` seconds.
FootprintPool::visible(&self) -> impl Iterator<Item = (Footprint, f32)> + '_ // Prints still visible, with their draw scale.
FootprintPool::len(&self) -> usize // Prints held (faded or not).
FootprintPool::is_empty(&self) -> bool // True when no print is held.
FootprintPool::clear(&mut self) // Removes every print.

game_core/src/gore/config.rs
pub struct GoreConfigError(pub String) // Error reading `data/gore.json`.
pub struct LimbDef { name: String, joints: Vec<String>, cut: String, lethal: bool } // One limb that a strong hit can knock off. `joints` are the rig joints a hit must land near;
pub struct GoreConfig { strong_melee_min: f32, strong_damage_types: Vec<String>, limb_radius_m: f32, explosion_limb_radius_m: f32, explosion_hit_height_m: f32, max_wounds_per_zombie: usize, wound_fresh_sec: f32, wound_lift_m: f32, wound_radius_m: f32, stump_radius_m: f32, max_loose_limbs: usize, loose_limb_sec: f32, loose_limb_length_m: f32, loose_limb_thick_m: f32, loose_limb_throw_ms: f32, loose_limb_up_ms: f32, loose_gravity_ms2: f32, loose_friction_per_sec: f32, loose_spin_rad_s: f32, armless_bite_mul: f32, puff_particle_preset: String, limbs: Vec<LimbDef> }
GoreConfig::load() -> Result<Self, GoreConfigError> // Reads and checks `data/gore.json`.
GoreConfig::from_json(text: &str) -> Result<Self, GoreConfigError> // Parses and checks the JSON text.
GoreConfig::limb_index(&self, name: &str) -> Option<usize> // Index of the limb with this name.

game_core/src/gore/limbs.rs
pub struct LimbCut { joint: usize, anchor: Vec3, axis: Vec3, subtree: Vec<usize> } // Where a limb is cut: the cut joint, the cut point in its bind space, the outward axis of the
pub struct LostLimb { limb: usize, cut: LimbCut } // A limb that came off: its index in `GoreConfig::limbs` and where it was cut.
pub struct LossOutcome { limb: usize, lethal: bool } // What a loss did: whether it kills the zombie.
pub struct LimbState { lost: Vec<LostLimb> }
LimbState::is_lost(&self, limb: usize) -> bool
LimbState::any_lost_non_lethal(&self, cfg: &GoreConfig) -> bool // Losing an arm (any non-lethal limb) makes the zombie bite weaker.
LimbState::lose(&mut self, cfg: &GoreConfig, limb: usize, enabled: bool, cut: LimbCut) -> Option<LossOutcome> // Records a loss of `limb` at `cut`. Returns None when gore is off (`enabled` false), the limb
pub fn pick_limb(cfg: &GoreConfig, state: &LimbState, joint_point: &dyn Fn(&str) -> Option<Vec3>, point: Vec3, radius: f32,) -> Option<usize> // The limb a hit at `point` (model space) is on: the limb whose nearest joint is closest, if that
pub fn subtree_of(parents: &[Option<usize>], root: usize) -> Vec<usize> // The joints in the subtree rooted at `root` (`root` included), by walking each joint's parent

game_core/src/gore/loose.rs
pub struct LooseLimb { owner: u64, pos: Vec3, vel: Vec3, ground: f32, yaw: f32, spin: f32, age: f32 } // One piece in the world. `ground` is the height it lands on.
pub struct LooseParams { gravity: f32, friction_per_sec: f32, life_sec: f32 } // Physics numbers for the step (from `gore.json`).
pub struct LooseLimbs { items: Vec<LooseLimb>, max: usize }
LooseLimbs::new(max: usize) -> Self
LooseLimbs::spawn(&mut self, piece: LooseLimb) -> bool // Adds a piece. At the cap the oldest piece goes first. Returns true when one was dropped.
LooseLimbs::step(&mut self, dt: f32, p: LooseParams) // Moves every piece by `dt`: falls, bounces once, slides to a stop and spins down.
LooseLimbs::retain(&mut self, life_sec: f32, alive: &dyn Fn(u64) -> bool) // Drops pieces whose owner is gone (`alive` false) or whose life is over.
LooseLimbs::items(&self) -> &[LooseLimb]
LooseLimbs::len(&self) -> usize
LooseLimbs::is_empty(&self) -> bool

game_core/src/gore/mod.rs

game_core/src/gore/strong.rs
pub fn is_strong_hit(cfg: &GoreConfig, amount: f32, damage_type: &str) -> bool // A hit is strong when it is heavy melee (`strongMeleeMin` or more) or its damage type is in

game_core/src/gore/wounds.rs
pub struct Wound { joint: usize, q: Vec3, normal: Vec3, age: f32 } // One wound mark. `q` is the point in the joint's bind space, `normal` the outward direction in
pub struct WoundList { items: Vec<Wound> }
WoundList::push(&mut self, wound: Wound, cap: usize) -> bool // Adds a mark. At the cap the oldest mark goes first. Returns true when one was dropped.
WoundList::tick(&mut self, dt: f32) // Ages every mark by `dt` seconds.
WoundList::items(&self) -> &[Wound]
WoundList::len(&self) -> usize
WoundList::is_empty(&self) -> bool
pub fn is_fresh(wound: &Wound, fresh_sec: f32) -> bool // A fresh mark is wet and red; after `fresh_sec` it is a dried, near-black mark.

game_core/src/health.rs
pub enum IgnoredReason { Dead, Invulnerable } // Why a hit did nothing.
pub struct DamageResult { dealt: f32, died_now: bool, ignored: Option<IgnoredReason> } // What one `Health::take_damage` call did.
pub enum HealthEvent { Changed, Damaged, Died } // The Godot signals as data. The caller drains them with `Health::drain_events`, so no callbacks.
pub struct Health { max: f32, bonus_max: f32, current: f32, invulnerability_time: f32, dead: bool, since_hit: Option<f32>, events: Vec<HealthEvent> } // Hit points for anything that can be damaged (port of scripts/Combat/Health.cs).
Health::new(max: f32) -> Self // Full health, no invulnerability window.
Health::set_current(&mut self, value: f32) // Sets health directly (loading a save). 0 or less counts as full health, like a revive.
Health::with_invulnerability(mut self, seconds: f32) -> Self // Sets the invulnerability window in seconds (0 = off).
Health::max(&self) -> f32
Health::base_max(&self) -> f32 // The maximum without temporary buffs (the base value from `Health::new`).
Health::set_max_multiplier(&mut self, multiplier: f32) // Sets the temporary maximum multiplier from buffs (V10 S3 meals); 1.0 = none.
Health::current(&self) -> f32
Health::is_dead(&self) -> bool
Health::invulnerability_time(&self) -> f32
Health::tick(&mut self, dt: f32) // Advances the invulnerability clock. Call once per game step with the step length in seconds, so
Health::take_damage(&mut self, info: DamageInfo) -> DamageResult // Applies one hit. Dead bodies and hits inside the invulnerability window are ignored.
Health::heal(&mut self, amount: f32) // Adds health up to max. Does nothing on a dead body.
Health::clamp_to(&mut self, cap: f32) // Lowers health to `cap` (an infection's reduced maximum) without counting as a hit
Health::revive(&mut self, amount: Option<f32>) // Brings the body back. Full health unless an amount is given (clamped to 0..=max). Clears the
Health::kill(&mut self) // Kills instantly, ignoring invulnerability. Does nothing if already dead.
Health::drain_events(&mut self) -> Vec<HealthEvent> // Returns the events since the last call, oldest first.

game_core/src/hints/config.rs
pub struct HintConfigData { enabled: bool, show_seconds: f32, hints: Vec<HintDef> } // Shape of data/hints.json.
pub struct HintConfig
HintConfig::from_json(json: &str) -> Result<HintConfigData, String> // Loads hint configuration from a JSON string and validates every entry.
HintConfig::load_from_file(path: impl AsRef<Path>) -> Result<HintConfigData, String> // Loads hint configuration from a file path.
HintConfig::load_default() -> Result<HintConfigData, String> // Loads the real data/hints.json file from the repository data folder.
HintConfig::check(data: &HintConfigData) -> Result<(), String> // Validates all hint entries, ensuring non-empty and unique IDs, valid triggers,

game_core/src/hints/context.rs
pub struct HintContext { nearest_zombie_dist: Option<f32>, nearest_crate_dist: Option<f32>, nearest_board_dist: Option<f32>, npc_distances: HashMap<String, f32>, needs: HashMap<String, f32>, hour: f32, bag_weight_ratio: Option<f32>, inventory_items: HashSet<String>, is_menu_open: bool, is_dead: bool, hints_wanted: bool, temp_cold: bool, temp_hot: bool } // Environmental and player context required to evaluate hint triggers.
HintContext::new() -> Self

game_core/src/hints/def.rs
pub struct HintDef { id: String, text: String, trigger: String, done_when: Option<String> } // One first-time tip definition from data/hints.json.
HintDef::new(id: impl Into<String>, text: impl Into<String>, trigger: impl Into<String>, done_when: Option<String>,) -> Self

game_core/src/hints/mod.rs

game_core/src/hints/system.rs
pub const POLL_SECONDS: f32
pub const GAP_SECONDS: f32
pub struct HintSystem { config: HintConfigData, shown: HashSet<String>, times_shown: HashMap<String, u32>, queue: VecDeque<HintDef>, queued: HashSet<String>, done_seen: HashSet<String>, current: Option<HintDef>, shown_for: f32, gap_left: f32, poll_left: f32, play_time: f32, was_in_camp: bool, left_camp: bool, outside_safe_zone: bool, dead: bool, died: bool, died_and_respawned: bool } // First-time tips manager. Each tip shows once per save.
HintSystem::new(config: HintConfigData) -> Self
HintSystem::from_repo() -> Result<Self, String> // Loads the hint system with the real data/hints.json config.
HintSystem::config(&self) -> &HintConfigData
HintSystem::current(&self) -> Option<&HintDef>
HintSystem::current_id(&self) -> Option<&str>
HintSystem::is_shown(&self, id: &str) -> bool
HintSystem::is_queued(&self, id: &str) -> bool
HintSystem::times_shown(&self, id: &str) -> u32
HintSystem::request(&mut self, id: &str) -> bool // Requests a specific tip to be queued next.
HintSystem::tick(&mut self, dt: f32, ctx: &HintContext) -> Option<&HintDef> // Advances simulation time, polls triggers, updates display timers and queue.
HintSystem::on_event(&mut self, event: &str) // Records an event such as "npc_talked", "item_used", or a game event.
HintSystem::on_safe_zone_changed(&mut self, inside: bool)
HintSystem::to_save(&self) -> serde_json::Value
HintSystem::from_save(&mut self, data: &serde_json::Value)

game_core/src/hints/triggers.rs
pub const TRIGGER_NAMES: [&str
pub const NUMBER_TRIGGERS: [&str
pub const DONE_NAMES: [&str
pub fn split(text: &str) -> (&str, &str) // Splits "name:arg" into ("name", "arg") or ("name", "") if no colon exists.
pub fn parse_number(arg: &str) -> f32 // Parses a float argument, returning 0.0 if invalid.
pub fn split_npc(arg: &str) -> (&str, f32) // Splits "breeder:6" into ("breeder", 6.0).
pub fn check_trigger(trigger: &str) -> Result<(), String> // Validates a trigger string from data/hints.json.

game_core/src/hud_math.rs
pub const MIN_HUD_SCALE: f32 // Minimum and maximum scale factors for HUD scaling across resolutions.
pub const MAX_HUD_SCALE: f32
pub const BASELINE_HEIGHT: f32
pub const HALF_VIEW_DEG: f32 // Half of the compass view field in degrees (from Godot `CompassMath.HalfViewDeg = 90f`).
pub const BEHIND_MIN_DISTANCE: f32 // Minimum distance in metres where a camp behind the view gets labeled "(behind)"
pub const SCOPE_CLEAR_RADIUS_FRACTION: f32 // Fraction of screen's shorter side for scope clear circular aperture
pub const SCOPE_RETICLE_GAP_FRACTION: f32 // Reticle gap as a fraction of clear radius (from Godot `ScopeOverlay gap = radius * 0.06f`).
pub const SCOPE_RETICLE_ENDS_FRACTION: f32 // Reticle length as a fraction of clear radius (from Godot `ScopeOverlay ends = radius * 0.96f`).
pub fn hud_scale(screen_height: f32) -> f32 // Computes the proportional HUD scale factor based on screen height, clamped to [0.6, 1.5].
pub fn relative_angle_deg(from_x: f32, from_z: f32, target_x: f32, target_z: f32, yaw_rad: f32) -> f32 // Computes the angle in degrees from the player's view direction to a world target on flat ground (X/Z).
pub fn bearing_to_view_deg(bearing_deg: f32, yaw_rad: f32) -> f32 // Maps a bearing in degrees (0 = North, 90 = East, 180 = South, 270 = West)
pub fn marker_x(angle_deg: f32, strip_width: f32) -> f32 // Horizontal position in the compass strip (0.0 at left edge, `strip_width` at right edge).
pub fn direction_name(bearing_deg: i32) -> &'static str // Short cardinal/intercardinal direction name for multiples of 45°: N, NE, E, SE, S, SW, W, NW.
pub fn shows_behind(marker_visible: bool, camp_angle_deg: f32, distance_metres: f32) -> bool // Determines whether the camp marker should be labeled "(behind)".
pub enum HeldKind { None, Melee, Gun, Other } // Kind of item or weapon currently held in the player's hand.
pub fn is_crosshair_visible(dead: bool, scoped: bool, held: HeldKind) -> bool // Determines whether the central crosshair should be drawn on screen.
pub fn scope_clear_radius(screen_w: f32, screen_h: f32) -> f32 // Radius of clear circle aperture for rifle scope overlay in pixels.
pub fn scope_reticle_gap(radius: f32) -> f32 // Center reticle gap for scope overlay in pixels.
pub fn scope_reticle_ends(radius: f32) -> f32 // Center reticle outer length for scope overlay in pixels.
pub struct HudRect { min_x: f32, min_y: f32, max_x: f32, max_y: f32 } // A 2D bounding rectangle for layout collision testing.
HudRect::new(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Self
HudRect::from_min_size(min_x: f32, min_y: f32, width: f32, height: f32) -> Self
HudRect::overlaps(&self, other: &HudRect) -> bool // Returns true if two rectangles overlap with non-zero area.
pub struct HudLayoutRects { minimap_reserved: HudRect, fps: HudRect, clock: HudRect, compass: HudRect, vitals: HudRect, hotbar: HudRect, ammo: HudRect } // Layout rectangles of all main persistent HUD widgets.
pub fn compute_hud_layout(screen_w: f32, screen_h: f32) -> HudLayoutRects // Computes the bounding rectangles of HUD widgets for a given screen dimension.
pub const DEFAULT_DAMAGE_FADE_S: f32
pub const DEFAULT_PICKUP_FADE_S: f32
pub const DEFAULT_NOTIFICATION_DURATION_S: f32
pub const DEFAULT_TRAIL_SHRINK_RATE: f32
pub const DEFAULT_TRAIL_DELAY_S: f32
pub const DEFAULT_PULSE_SPEED: f32
pub fn damage_direction_angle_rad(player_x: f32, player_z: f32, attacker_x: f32, attacker_z: f32, camera_yaw_rad: f32,) -> f32 // Computes the angle in radians on the 2D screen from the player to the attacker,
pub fn damage_screen_direction(angle_rad: f32) -> (f32, f32) // Converts a screen angle in radians (0 = Up, PI/2 = Right, PI = Down, -PI/2 = Left)
pub fn damage_arc_points(center_x: f32, center_y: f32, radius_x: f32, radius_y: f32, angle_rad: f32, span_rad: f32, segments: usize,) -> Vec<(f32, f32)> // Generates a series of 2D screen points along an elliptical arc centered at (center_x, center_y).
pub fn damage_alpha(elapsed_s: f32, duration_s: f32) -> f32 // Computes the remaining alpha fraction for an element fading linearly over `duration_s`.
pub fn vitals_trail_update(current_trail: f32, target_value: f32, dt: f32, shrink_rate: f32) -> f32 // Updates a vital bar's recent damage trail toward the actual current value.
pub fn bar_pulse_factor(time: f64, speed: f32) -> f32 // Computes a pulse factor in range [0.0, 1.0] for pulsing HUD elements (e.g. low health/food/water).

game_core/src/items/data_error.rs
pub struct DataError { file_name: String, message: String } // Error when loading required game data files. Names the specific file that failed.
pub fn load_world_generator(seed: i32, data_dir: impl AsRef<Path>,) -> Result<world::WorldGenerator, DataError> // Loads a `WorldGenerator` from the given data directory with clean file-naming error reporting.

game_core/src/items/def.rs
pub enum ItemCategory { Food, Drink, Medical, Weapon, Ammo, Material, Tool, Placeable, Fuel, Attachment, Clothing } // Categories of items in Rotland (matches scripts/Items/ItemRegistry.cs Categories).
ItemCategory::as_str(&self) -> &'static str
pub struct ItemEffects { hunger: f32, thirst: f32, health: f32 } // Change to each survival stat when an item is used (port of scripts/Items/ItemEffects.cs).
pub struct SkillBookDef { skill: String, xp_boost: f32 } // Skill book boost metadata loaded from `data/items.json` (`skillBook`).
pub struct ItemDef { id: String, name: String, short_name: String, category: ItemCategory, weight: f32, max_stack: u32, value: u32, sell_value: Option<u32>, color: String, description: String, effects: ItemEffects, weapon_id: String, ammo_type: String, holdable: bool, heavy: bool, skill_book: Option<SkillBookDef>, spoil_days: f32 } // One item type definition loaded from data/items.json (port of scripts/Items/ItemDef.cs).
ItemDef::hotbar_label(&self) -> &str // The label the hotbar shows: short_name when set, otherwise name.
ItemDef::is_weapon(&self) -> bool
ItemDef::is_perishable(&self) -> bool // True when this item spoils over time in the bag (V10 S3: raw meat, fish, fruit...).
ItemDef::weapon<'a>(&self, weapons: &'a WeaponRegistry) -> Option<&'a WeaponDef> // Links an item to its weapon definition in WeaponRegistry by weapon_id.

game_core/src/items/hotbar.rs
pub const HOTBAR_SIZE: usize // The first six backpack slots, bound to keys 1–6 (from scripts/Player/Hotbar.cs).
pub enum HotbarAction { EquipWeapon, UnequipWeapon, UseItem, Empty, InvalidKey } // Result of pressing a hotbar slot key.
pub struct Hotbar { slot_count: usize, equipped_item_id: Option<String> } // The hotbar: manages the first 1..N backpack slots, selecting items and equipping weapons (port of scripts/Player/Hotbar.cs).
Hotbar::new() -> Self // Creates a hotbar with default size (6 slots).
Hotbar::new_game(inventory: &Inventory) -> Self // Creates a hotbar initialized for a new game, equipping the first slot.
Hotbar::with_size(slot_count: usize) -> Self // Creates a hotbar with a custom slot count.
Hotbar::slot_count(&self) -> usize // Number of hotbar slots (default 6).
Hotbar::equipped_item_id(&self) -> Option<&str> // The inventory item id of the weapon currently in hand, or None.
Hotbar::selected_item(&self) -> Option<&str> // Alias for equipped_item_id: the currently selected weapon item.
Hotbar::slot_entry<'a>(&self, key: usize, inventory: &'a Inventory) -> Option<&'a ItemStack> // Returns the inventory entry shown by hotbar key 1..N (slot index key - 1).
Hotbar::entries<'a>(&self, inventory: &'a Inventory) -> &'a [Option<ItemStack>] // Slice of inventory slots shown on the hotbar.
Hotbar::press(&mut self, key: usize, inventory: &Inventory, registry: &ItemRegistry,) -> HotbarAction // Acts on hotbar key 1..N (slot index key - 1). Weapons are toggled; usable items are used.
Hotbar::select(&mut self, key: usize, inventory: &Inventory, registry: &ItemRegistry,) -> Option<&str> // Selects key 1..N. Returns the selected weapon item id if equipped, or None if holstered or empty.
Hotbar::select_slot(&mut self, slot_index: usize, inventory: &Inventory, registry: &ItemRegistry,) -> Option<&str> // Selects by 0-based slot index (slot_index 0 = key 1).
Hotbar::toggle_equip_item(&mut self, item_id: &str, inventory: &Inventory, registry: &ItemRegistry,) -> bool // Puts a carried weapon in hand, or away if it is already in hand. False when not a carried weapon.
Hotbar::holster(&mut self) // Puts away any equipped weapon.
Hotbar::unequip(&mut self) // Alias for holster().
Hotbar::on_inventory_changed(&mut self, inventory: &Inventory) // A weapon whose item was used up or removed can no longer stay in hand.
Hotbar::selected_weapon<'a>(&self, registry: &ItemRegistry, weapons: &'a WeaponRegistry,) -> Option<&'a WeaponDef> // Resolves the equipped weapon in hand through WeaponRegistry.
Hotbar::equip_slot(&mut self, slot_index: usize, inventory: &Inventory) -> Option<&str> // Equips the item in the specified 0-based inventory slot index, or holsters if empty.
Hotbar::fixup_equipped_from_save(&mut self, hand_item: Option<&str>, inventory: &mut Inventory,) // Fixes up the equipped hand item when loading a save.

game_core/src/items/inventory.rs
pub struct Inventory { slots: Vec<Option<ItemStack>>, max_weight: f32, registry: Arc<ItemRegistry>, changed: bool, events: Vec<InventoryEvent> } // The player's bag: fixed slots holding stacks of items, limited by weight (port of scripts/Items/Inventory.cs).
Inventory::new() -> Self // Creates an inventory with default slots (24), default weight (40 kg), and shared item registry.
Inventory::with_registry(registry: Arc<ItemRegistry>) -> Self
Inventory::from_registry(registry: ItemRegistry) -> Self
Inventory::with_capacity(slot_count: usize, max_weight: f32) -> Self // Creates an inventory with custom slots and weight, and shared item registry.
Inventory::with_capacity_and_registry(slot_count: usize, max_weight: f32, registry: Arc<ItemRegistry>) -> Self
Inventory::slots(&self) -> &[Option<ItemStack>]
Inventory::slots_mut(&mut self) -> &mut [Option<ItemStack>]
Inventory::slot(&self, index: usize) -> Option<&ItemStack>
Inventory::slot_count(&self) -> usize
Inventory::resize_slots(&mut self, slots: usize) -> usize // Grows or shrinks the number of slots (storage upgrades). Shrinking never drops
Inventory::max_weight(&self) -> f32
Inventory::set_max_weight(&mut self, max_weight: f32)
Inventory::grow_slots(&mut self, n: usize) // Adds empty slots at the end (roof rack storage). Existing stacks keep their index.
Inventory::shrink_empty_slots(&mut self, n: usize) -> usize // Removes up to `n` empty slots from the end. Returns how many went; a slot holding
Inventory::registry(&self) -> &ItemRegistry
Inventory::set_registry(&mut self, registry: Arc<ItemRegistry>)
Inventory::total_weight(&self) -> f32 // Total weight of everything carried, in kg.
Inventory::total_weight_with(&self, registry: &ItemRegistry) -> f32 // Total weight calculated with an explicitly provided ItemRegistry.
Inventory::count(&self, id: &str) -> u32 // Returns the total count of an item across all slots.
Inventory::has(&self, id: &str, n: u32) -> bool
Inventory::can_add(&self, id: &str, count: u32) -> bool // True if Add would take all of this count without overflow. Does not modify anything.
Inventory::can_add_with(&self, id: &str, count: u32, registry: &ItemRegistry) -> bool // True if Add would take all of this count using an explicit ItemRegistry.
Inventory::max_add_with(&self, id: &str, registry: &ItemRegistry) -> u32 // How many units of `id` fit right now (slot room and weight), with an explicit ItemRegistry.
Inventory::max_add(&self, id: &str) -> u32 // How many units of `id` fit right now (slot room and weight).
Inventory::max_fit_by_weight_with(&self, def: &ItemDef, registry: &ItemRegistry) -> u32
Inventory::add(&mut self, id: &str, count: u32) -> u32 // Adds items, filling existing stacks first, then empty slots. Returns leftover count.
Inventory::add_with_registry(&mut self, id: &str, count: u32, registry: &ItemRegistry) -> u32 // Adds items using an explicit ItemRegistry. Returns leftover.
Inventory::add_stack(&mut self, stack: ItemStack) -> u32 // Adds a stack keeping its wear and mods. Plain stacks fill plain stacks first; a stack
Inventory::remove(&mut self, id: &str, count: u32) -> bool // All or nothing: removes from the last stacks first. False and no change if there are not enough.
Inventory::take_slot(&mut self, index: usize) -> Option<ItemStack> // Empties one slot and returns what was in it, or None if it was empty.
Inventory::remove_from_slot(&mut self, index: usize, count: u32) -> u32 // Removes items from one slot only. Count 0 takes the whole stack. Returns how many were removed.
Inventory::swap_slots(&mut self, a: usize, b: usize) // Swaps two slots. If both hold the same item and there is room, the second stack merges
Inventory::clear(&mut self) // Empties every slot.
Inventory::clear_changed(&mut self)
Inventory::set_changed(&mut self)
Inventory::drain_events(&mut self) -> Vec<InventoryEvent> // Drains all accumulated inventory events and resets the changed flag.
Inventory::save(&self) -> InventorySaveData // Saves the slots into an InventorySaveData structure.
Inventory::load_save(&mut self, save: &InventorySaveData) // Replaces the contents with saved stacks. Unknown items or invalid slots are skipped.

game_core/src/items/mod.rs
pub mod data_error
pub mod def
pub mod hotbar
pub mod inventory
pub mod registry
pub mod save
pub mod stack
pub mod start

game_core/src/items/registry.rs
pub enum ItemLoadError { Io, Parse, Validation }
pub struct ItemRegistry { defs: BTreeMap<String, ItemDef> } // Registry of all item definitions from data/items.json (port of scripts/Items/ItemRegistry.cs).
ItemRegistry::shared() -> Arc<Self> // Returns the process-wide cached `ItemRegistry`.
ItemRegistry::from_repo() -> Result<Self, ItemLoadError> // Loads from the default repo path `data/items.json`.
ItemRegistry::load(path: &Path) -> Result<Self, ItemLoadError> // Reads an items.json file at `path`. A missing or broken file is an error, never an empty registry.
ItemRegistry::from_json(text: &str) -> Result<Self, ItemLoadError> // Parses items.json text, sets item ids from keys, and validates every entry.
ItemRegistry::validate_weapons(&self, weapons: &WeaponRegistry) -> Result<(), ItemLoadError> // Validates that all weapon items refer to valid weapons in the WeaponRegistry.
ItemRegistry::get(&self, id: &str) -> Option<&ItemDef> // Looks up an item definition by id.
ItemRegistry::try_get(&self, id: &str) -> Option<&ItemDef> // Returns None for an unknown id instead of panicking.
ItemRegistry::contains(&self, id: &str) -> bool
ItemRegistry::len(&self) -> usize
ItemRegistry::is_empty(&self) -> bool
ItemRegistry::iter(&self) -> impl Iterator<Item = &ItemDef> // Iterates over all item definitions in id order.
ItemRegistry::all(&self) -> impl Iterator<Item = &ItemDef> // Alias for iter().

game_core/src/items/save.rs
pub struct SavedSlot { slot: usize, id: String, count: u32, wear: Option<f32>, mods: Vec<String> } // One stack entry in save data (port of scripts/Items/InventorySave.cs).
pub struct InventorySaveData { stacks: Vec<SavedSlot> } // Serialized inventory data matching the structure of InventorySave.cs.
InventorySaveData::write_from_slots(slots: &[Option<ItemStack>]) -> Self // Extracts save data from an inventory's slots (matching InventorySave.Write).
InventorySaveData::read_into_inventory(&self, inventory: &mut Inventory) // Reads saved stacks into an inventory (matching InventorySave.Read).

game_core/src/items/stack.rs
pub const DEFAULT_SLOT_COUNT: usize // Default backpack slot count (24 slots, from scripts/Items/Inventory.cs).
pub const DEFAULT_MAX_WEIGHT: f32 // Default carry capacity in kg (40 kg, from scripts/Items/Inventory.cs).
pub const WEIGHT_EPSILON: f32 // Float rounding must not stop a load that exactly fills the weight limit.
pub struct ItemStack { item_id: String, count: u32, wear: Option<f32>, mods: Vec<String> } // A number of one item type sitting in one inventory slot (port of scripts/Items/ItemStack.cs).
ItemStack::new(item_id: impl Into<String>, count: u32) -> Self
ItemStack::condition(&self) -> f32 // Weapon condition in 0.0..=1.0; `None` means brand new (1.0).
ItemStack::has_mod(&self, id: &str) -> bool // True if the given attachment id is fitted to this stack.
ItemStack::is_plain(&self) -> bool // True if the stack has no per-instance wear or attachments and may merge with identical plain stacks.
pub enum InventoryEvent { Changed }

game_core/src/items/start.rs
pub struct StartItemEntry { id: String, count: u32 } // One line of data/start_inventory.json (port of scripts/Items/StartItemEntry.cs).
pub enum StartInventoryLoadError { Io, Parse, Empty }
pub fn load_start_inventory_entries(path: &Path) -> Result<Vec<StartItemEntry>, StartInventoryLoadError> // Loads starting item entries from a JSON file.
pub fn try_start_inventory(registry: &ItemRegistry) -> Result<Inventory, StartInventoryLoadError> // Attempts to create a new Inventory pre-populated from `data/start_inventory.json`.
pub fn start_inventory(registry: &ItemRegistry) -> Inventory // Creates a new Inventory pre-populated with starting items from data/start_inventory.json.
pub fn start_inventory_from_path(registry: &ItemRegistry, path: &Path,) -> Result<Inventory, StartInventoryLoadError> // Creates a new Inventory pre-populated from the specified start_inventory.json path.

game_core/src/journal/category.rs
pub enum JournalCategory { Zombies, Animals, Ores, Recipes, Factions, Notes, Fragments }
JournalCategory::key(&self) -> &'static str // The key of the page in data/journal.json and in the save.
JournalCategory::label(&self) -> &'static str // The tab label on the journal screen.
JournalCategory::from_key(key: &str) -> Option<Self> // The page with this key, None for an unknown key.

game_core/src/journal/data.rs
pub struct SeeDistances { zombie_metres: f32, animal_metres: f32, ore_metres: f32 } // How close something must be to count as seen. Numbers live in data/journal.json `see`.
SeeDistances::metres(&self, category: JournalCategory) -> f32 // The see distance of one page (0 for pages that unlock on an action, not on sight).
pub struct JournalData { see: SeeDistances, zombies: Vec<JournalEntry>, animals: Vec<JournalEntry>, ores: Vec<JournalEntry>, recipes: Vec<JournalEntry>, factions: Vec<JournalEntry>, notes: Vec<JournalEntry>, fragments: Vec<JournalEntry> } // Shape of data/journal.json: the see distances and one entry list per page.
JournalData::from_json(text: &str) -> Result<Self, String> // Parses and checks the JSON text of data/journal.json.
JournalData::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads data/journal.json from a path.
JournalData::from_repo() -> Result<Self, String> // Reads the repo's data/journal.json.
JournalData::validate(&self) -> Result<(), String> // Every id is non-empty and used once per page.
JournalData::entries(&self, category: JournalCategory) -> &[JournalEntry] // The entries of one page, in file order.
JournalData::entry(&self, category: JournalCategory, id: &str) -> Option<&JournalEntry> // One entry of a page by id.
JournalData::count(&self, category: JournalCategory) -> usize // How many entries a page has.

game_core/src/journal/entry.rs
pub struct JournalEntry { id: String, name: String, text: String, weak: Option<String> } // One entry of a journal page: a zombie kind, an animal species, an ore, a recipe, a faction
JournalEntry::new(id: impl Into<String>, name: impl Into<String>, text: impl Into<String>) -> Self // A plain entry with no weak spot.

game_core/src/journal/mod.rs

game_core/src/journal/state.rs
pub const JOURNAL_SAVE_ID: &str // Save key of the journal in `systems.extra`.
pub struct Journal { data: JournalData, seen: BTreeSet<String> } // The auto journal. The text comes from data/journal.json; only the unlocked ids are saved.
Journal::new(data: JournalData) -> Self // A journal with the given text and nothing unlocked yet.
Journal::from_repo() -> Result<Self, String> // Loads the real data/journal.json.
Journal::data(&self) -> &JournalData
Journal::unlock(&mut self, category: JournalCategory, id: &str) -> bool // Unlocks one entry. Returns true the first time it happens (false when already there or
Journal::has(&self, category: JournalCategory, id: &str) -> bool // True when the entry is unlocked.
Journal::see_zombie(&mut self, kind: &str) -> bool // A zombie kind was seen.
Journal::see_animal(&mut self, species: &str) -> bool // An animal species was seen.
Journal::mine_ore(&mut self, ore: &str) -> bool // An ore rock was seen or mined.
Journal::learn_recipe(&mut self, recipe: &str) -> bool // A recipe was first crafted.
Journal::meet_faction(&mut self, faction: &str) -> bool // A faction was met (its standing changed from where it started).
Journal::entries(&self, category: JournalCategory) -> Vec<&JournalEntry> // The unlocked entries of a page, in data/journal.json order.
Journal::unlocked_count(&self, category: JournalCategory) -> usize // How many entries of a page are unlocked.
Journal::total_count(&self, category: JournalCategory) -> usize // How many entries a page has in total.
Journal::see_zombie_metres(&self) -> f32 // How close a zombie must be to be recorded as seen.
Journal::see_animal_metres(&self) -> f32 // How close an animal must be to be recorded as seen.
Journal::see_ore_metres(&self) -> f32 // How close an ore rock must be to be recorded as seen.
Journal::to_save(&self) -> Value // The save value: `{"seen": ["zombies/walker", ...]}`.
Journal::from_save(&mut self, value: &Value) // Reads a save value. Entries that no longer exist in data/journal.json are dropped, so an

game_core/src/lib.rs
pub mod actions
pub mod armor
pub mod damage
pub mod dev_panel
pub mod difficulty
pub mod dir
pub mod fire
pub mod footprints
pub mod gore
pub mod health
pub mod hints
pub mod hud_math
pub mod items
pub mod journal
pub mod loot
pub mod marks
pub mod nav
pub mod particles
pub mod profile_stats
pub mod ragdoll
pub mod skills
pub mod wetness
pub mod wind_carry
pub mod springs
pub mod weapons

game_core/src/loot/difficulty.rs

game_core/src/loot/mod.rs
pub mod difficulty
pub mod roller
pub mod state
pub mod table
pub mod world_items

game_core/src/loot/roller.rs
pub struct LootRoller // Bit-exact port of C# LootRoller (scripts/World/LootRoller.cs).
LootRoller::seed(world_seed: i32, crate_id: &str) -> i32 // A stable seed from the world seed and the crate id.
LootRoller::scale_rolls(rolls: i32, amount: f32) -> i32 // Scales the number of rolls by the loot multiplier from difficulty (1.0 = table as written).
LootRoller::roll(table: &LootTableData, world_seed: i32, crate_id: &str, amount: f32) -> Vec<ItemStack> // Rolls a loot table deterministically from (world_seed, crate_id).
LootRoller::roll_cash(table: &LootTableData, world_seed: i32, crate_id: &str) -> i32 // Dollars the crate holds, or 0. Seeded apart from items using crate_id + "#cash".
pub fn crate_seed(world_seed: i32, crate_id: &str) -> i32 // A stable seed from the world seed and the crate id (port of LootRoller.Seed).
pub fn scale_rolls(rolls: i32, amount: f32) -> i32 // Rolls after the loot multiplier (port of LootRoller.ScaleRolls).
pub fn roll(table: &LootTableData, world_seed: i32, crate_id: &str, amount: f32) -> Vec<ItemStack> // Rolls a loot table deterministically from (world_seed, crate_id).
pub fn roll_cash(table: &LootTableData, world_seed: i32, crate_id: &str) -> i32 // Dollars the crate holds, or 0 (port of LootRoller.RollCash).

game_core/src/loot/state.rs
pub struct LootState { looted: HashSet<String>, by_chunk: HashMap<IVec2, HashSet<String>> } // Tracks which crates have been looted across the world and per chunk (port of WorldState._looted).
LootState::new() -> Self
LootState::is_looted(&self, crate_id: &str) -> bool // True if the crate with `crate_id` has been looted.
LootState::mark_looted(&mut self, crate_id: impl Into<String>) // Marks a crate as looted. If the crate id encodes a chunk coordinate ("{x}_{z}_{idx}"),
LootState::mark_chunk_looted(&mut self, coord: IVec2, crate_id: impl Into<String>) // Explicitly marks a crate as looted in a specific chunk.
LootState::is_chunk_looted(&self, coord: IVec2, crate_id: &str) -> bool // True if the crate is recorded as looted in the specified chunk or overall.
LootState::all_looted(&self) -> &HashSet<String> // All looted crate ids.
LootState::len(&self) -> usize // Total number of looted crates.
LootState::is_empty(&self) -> bool
LootState::clear(&mut self)
LootState::parse_chunk_coord(crate_id: &str) -> Option<IVec2> // Parses chunk coordinate "{x}_{z}_..." from a standard crate id.

game_core/src/loot/table.rs
pub trait BiomeKey // Accepts either a `BiomeId` or a string biome key in `LootTableRegistry::for_biome`.
BiomeKey::as_biome_key(&self) -> &str
pub enum LootLoadError { Io, Parse, Validation }
pub struct LootEntryData { id: String, weight: i32, count: [i32; 2] } // One weighted line of a loot table: an item and how many of it a roll can give (port of scripts/World/LootEntryData.cs).
pub struct LootCashData { chance: f64, min: i32, max: i32 } // Dollars a crate may hold: a chance (0 to 1) and [min, max] dollars (port of scripts/World/LootCashData.cs).
pub struct LootTableData { rolls: [i32; 2], entries: Vec<LootEntryData>, cash: Option<LootCashData> } // One loot table from data/loot_tables.json: how many rolls, and weighted entries (port of scripts/World/LootTableData.cs).
pub struct LootTableRegistry { tables: BTreeMap<String, LootTableData> } // Registry of all loot tables loaded from data/loot_tables.json (port of scripts/World/LootTableRegistry.cs).
LootTableRegistry::from_repo() -> Result<Self, LootLoadError> // Loads loot tables from the default repository path `data/loot_tables.json`.
LootTableRegistry::load(path: &Path) -> Result<Self, LootLoadError> // Reads and validates a loot_tables.json file at `path`.
LootTableRegistry::from_json(text: &str) -> Result<Self, LootLoadError> // Parses loot_tables.json text and validates every table.
LootTableRegistry::validate_items(&self, items: &ItemRegistry) -> Result<(), LootLoadError> // Validates that all items used by loot tables exist in the given ItemRegistry.
LootTableRegistry::for_biome(&self, biome: impl BiomeKey) -> &LootTableData // Returns the loot table for a biome (accepts `BiomeId` or a string key),
LootTableRegistry::get(&self, name: &str) -> Option<&LootTableData> // Looks up a loot table by name.
LootTableRegistry::contains(&self, name: &str) -> bool
LootTableRegistry::len(&self) -> usize
LootTableRegistry::is_empty(&self) -> bool
LootTableRegistry::iter(&self) -> impl Iterator<Item = (&String, &LootTableData)>

game_core/src/loot/world_items.rs
pub struct WorldItem { item_id: String, count: u32, position: Vec3 } // An item lying on the ground (port of scripts/World/DroppedItem.cs and scripts/Items/WorldItem.cs).
WorldItem::new(item_id: impl Into<String>, count: u32, position: Vec3) -> Self
WorldItem::id(&self) -> &str
WorldItem::item_id(&self) -> &str
pub struct WorldItems { items: Vec<WorldItem> } // A list of dropped items in the world (port of WorldState dropped items).
WorldItems::new() -> Self
WorldItems::add(&mut self, item_id: impl Into<String>, count: u32, position: Vec3) // Adds a dropped item to the world.
WorldItems::push(&mut self, item: WorldItem)
WorldItems::remove(&mut self, index: usize) -> Option<WorldItem> // Removes the item at index. Returns the removed item, or None if out of bounds.
WorldItems::nearest_within(&self, pos: Vec3, radius: f32) -> Option<(usize, &WorldItem)> // Finds the nearest dropped item within `radius` of `pos`.
WorldItems::nearest(&self, pos: Vec3, radius: f32) -> Option<&WorldItem> // Finds the nearest dropped item within `radius` of `pos`.
WorldItems::get(&self, index: usize) -> Option<&WorldItem>
WorldItems::get_mut(&mut self, index: usize) -> Option<&mut WorldItem>
WorldItems::items(&self) -> &[WorldItem]
WorldItems::items_mut(&mut self) -> &mut [WorldItem]
WorldItems::len(&self) -> usize
WorldItems::is_empty(&self) -> bool
WorldItems::clear(&mut self)
WorldItems::iter(&self) -> impl Iterator<Item = &WorldItem>
WorldItems::chunk_key(pos: Vec3) -> String // Converts world position to 64m chunk coordinate key ("{chunk_x}_{chunk_z}").
WorldItems::to_save_json(&self) -> serde_json::Value // Serializes dropped items to a Godot-compatible JSON Value mapping chunk keys to item lists.
WorldItems::from_save_json(&mut self, data: &serde_json::Value) // Deserializes dropped items from a Godot-compatible JSON Value mapping chunk keys to item lists.

game_core/src/marks/config.rs
pub struct ImpactMarksConfig { version: u32, max_bullet_holes: usize, hole_lifetime_sec: f32, hole_fade_sec: f32, hole_radius_m: f32, hole_lift_m: f32 } // Bullet hole settings.
ImpactMarksConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text.
ImpactMarksConfig::load() -> Result<Self, String> // Loads `data/impact_marks.json` from the repository.

game_core/src/marks/holes.rs
pub struct BulletHole { pos: Vec3, normal: Vec3, age: f32 } // One hole: where it is, which way its surface faces, and how old it is.
pub struct BulletHoles { ring: Ring<BulletHole>, lifetime: f32, fade: f32 } // Pool of bullet holes.
BulletHoles::new(cfg: &ImpactMarksConfig) -> Self // An empty pool sized and timed from the config.
BulletHoles::push(&mut self, pos: Vec3, normal: Vec3) // Adds a hole at `pos` on a surface facing `normal` (a zero normal becomes up).
BulletHoles::tick(&mut self, dt: f32) // Ages every hole by `dt` seconds.
BulletHoles::scale_at(&self, age: f32) -> f32 // Scale of a hole at `age`: 1 while fresh, fading to 0 over the last `fade` seconds,
BulletHoles::visible(&self) -> impl Iterator<Item = (BulletHole, f32)> + '_ // Holes still visible, with their draw scale (skips fully faded ones).
BulletHoles::len(&self) -> usize // Number of holes held (faded or not).
BulletHoles::is_empty(&self) -> bool // True when no hole is held.
BulletHoles::clear(&mut self) // Removes every hole.

game_core/src/marks/mod.rs

game_core/src/marks/ring.rs
pub struct Ring<T> { items: Vec<T>, capacity: usize, next: usize } // A ring of at most `capacity` items, oldest first.
Ring<T>::new(capacity: usize) -> Self // A ring that holds up to `capacity` items (at least 1).
Ring<T>::push(&mut self, item: T) // Adds `item`; once full, the oldest item is replaced.
Ring<T>::len(&self) -> usize // Number of items held (never more than the capacity).
Ring<T>::is_empty(&self) -> bool // True when no item is held.
Ring<T>::capacity(&self) -> usize // Most items the ring holds.
Ring<T>::iter(&self) -> std::slice::Iter<'_, T> // Every held item, in storage order (not age order).
Ring<T>::iter_mut(&mut self) -> std::slice::IterMut<'_, T> // Mutable access to every held item.
Ring<T>::clear(&mut self) // Removes everything.

game_core/src/nav/build.rs
pub struct BuiltNavTile { coord: NavTileCoord, revision: u64, mesh: Option<ValidNavigationMesh<RotlandCoords>> } // Result of building a single navmesh tile (suitable for returning from a background worker).
pub fn build_tile_navmesh(coord: NavTileCoord, cfg: &NavConfig, input: &NavInputMesh,) -> Option<ValidNavigationMesh<RotlandCoords>> // Rasterizes one tile into a `rerecast::PolygonNavmesh` and validates it for `landmass`.

game_core/src/nav/config.rs
pub struct NavConfig { tile_size_m: f32, cell_size_m: f32, cell_height_m: f32, agent_radius_m: f32, agent_height_m: f32, walkable_climb_m: f32, walkable_slope_deg: f32, min_region_size: u16, merge_region_size: u16, edge_max_len_factor: u16, max_simplification_error: f32, max_vertices_per_polygon: u16, active_radius_m: f32, keep_radius_m: f32, max_sync_tile_builds_per_frame: usize, max_tile_build_time_ms: f32, max_gather_time_ms: f32, min_height_m: f32, max_height_m: f32, sample_horiz_m: f32, sample_above_m: f32, sample_below_m: f32, waypoint_reach_m: f32, repath_interval_s: f32, target_move_repath_m: f32, stuck_check_interval_s: f32, stuck_min_move_m: f32, fallback_timeout_s: f32, direct_distance_m: f32, door_open_reach_m: f32 } // Data-driven configuration loaded from `data/navigation.json`.
NavConfig::from_repo() -> Self // Loads `data/navigation.json`, falling back to compiled defaults if absent.
NavConfig::load(path: &Path) -> Result<Self, String> // Loads config from a specific JSON path.
NavConfig::point_sample_distance(&self) -> PointSampleDistance3d // Returns landmass point-sampling tolerances derived from this config.
NavConfig::tile_voxels(&self) -> u16 // Returns the tile voxel count per axis (`tile_size_m / cell_size_m`).
NavConfig::border_margin_m(&self) -> f32 // Returns border padding width in meters added around each tile for voxel erosion & stitching.
pub fn world_to_tile(pos: Vec3, cfg: &NavConfig) -> NavTileCoord // Converts a world-space position to its enclosing tile coordinate.
pub fn tile_bounds(coord: NavTileCoord, cfg: &NavConfig) -> ([f32 // Returns the XZ `(min, max)` bounds in meters for `coord`.
pub fn tile_center(coord: NavTileCoord, cfg: &NavConfig) -> [f32 // Returns the horizontal center of tile `coord`.
pub struct RotlandCoords // Coordinate bridge mapping Rotland world space (`+X` right, `+Y` up, `-Z` forward)

game_core/src/nav/follower.rs
pub struct NavAgentOutput { steer_target: Vec3, using_nav_path: bool, waypoints: Vec<Vec3> } // Steering result produced by `NavPathFollower::steer_towards`.
pub struct NavPathFollower { waypoints: Vec<Vec3>, cursor: usize, cached_goal: Vec3, cached_revision: u64, repath_timer: f32, stuck_timer: f32, stuck_anchor: Vec3, fallback_timer: f32, fallback_sign: f32, has_initialized: bool } // Reusable path-following state embedded in dogs, squad companions, and camp survivors.
NavPathFollower::reset(&mut self) // Clears cached waypoints (for example when an agent stops moving or changes goal mode).
NavPathFollower::active_polyline(&self, pos: Vec3) -> Option<Vec<Vec3>> // Returns the remaining smoothed waypoints ahead of `pos` (including `pos` as start when pathing).
NavPathFollower::steer_towards(&mut self, pos: Vec3, goal: Vec3, dt: f32, direct_blocked: bool, nav: Option<&dyn NavQuery>,) -> NavAgentOutput // Computes steering toward `goal`, using `nav` when far or when direct XZ segment isn't trivial,
pub fn smooth_collinear_waypoints(raw: &[Vec3]) -> Vec<Vec3> // Drops redundant near-collinear interior points so movement stays crisp between corners.
pub fn ray_blocked_xz(pos: Vec3, target: Vec3, physics: &physics::PhysicsWorld) -> bool // Checks if a horizontal physics ray at chest height (`+0.90 m`, above low benches/campfires,
pub fn ray_blocked_wide_xz(pos: Vec3, target: Vec3, physics: &physics::PhysicsWorld) -> bool // Wide blocking check requiring both the center line and a `±0.35 m` shoulder probe to hit,

game_core/src/nav/geometry.rs
pub struct NavInputMesh { vertices: Vec<[f32; 3]>, triangles: Vec<[u32; 3]>, walkable_candidate: Vec<bool> } // Accumulates terrain and collider triangles for rasterizing one navmesh tile.
NavInputMesh::push_mesh(&mut self, vertices: &[[f32 // Appends an already world-transformed triangle mesh.
NavInputMesh::push_terrain_grid(&mut self, min_xz: [f32 // Samples a regular terrain grid over `[min_xz..max_xz]`, marking submerged triangles unwalkable
NavInputMesh::to_rerecast_trimesh(&self, walkable_slope_rad: f32) -> TriMesh // Converts accumulated geometry into a `rerecast::TriMesh`, keeping non-candidates unwalkable

game_core/src/nav/mod.rs
pub mod build
pub mod config
pub mod follower
pub mod geometry
pub mod system

game_core/src/nav/system.rs
pub struct NavDebugSnapshot { boundary_edges: Vec<[Vec3; 2]>, interior_edges: Vec<[Vec3; 2]>, tile_links: Vec<[Vec3; 2]>, agent_paths: Vec<Vec<Vec3>> } // Snapshot of F1 navigation debug geometry: navmesh boundary/connectivity edges and active agent paths.
pub trait NavQuery: Sync // Trait allowing gameplay crates (`game_world`, `game_camp`) to query nav paths and tile revisions
NavQuery::find_path(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>>
NavQuery::has_tile_at(&self, pos: Vec3) -> bool
NavQuery::revision(&self) -> u64
NavQuery::config(&self) -> &NavConfig
pub struct NavSystem { config: NavConfig, archipelago: Archipelago<RotlandCoords>, islands: HashMap<NavTileCoord, IslandId>, dirty_queue: VecDeque<NavTileCoord>, dirty_set: HashSet<NavTileCoord>, pending_tiles: HashSet<NavTileCoord>, built_tiles: HashSet<NavTileCoord>, deferred_dirty: HashSet<NavTileCoord>, tile_revisions: HashMap<NavTileCoord, u64>, revision: u64, next_tile_revision: u64, last_focus_tile: Option<NavTileCoord>, last_focus: Option<Vec3>, active_paths: Vec<Vec<Vec3>> } // Manages cached per-tile `landmass` islands, time-sliced/queued rebuilds, and path queries.
NavSystem::new(cfg: NavConfig) -> Self // Creates an empty nav system configured from `cfg`.
NavSystem::config(&self) -> &NavConfig
NavSystem::dirty_count(&self) -> usize
NavSystem::update_focus(&mut self, focus: Vec3) // Ensures all tiles within `active_radius_m` of `focus` exist (or are queued) and evicts tiles
NavSystem::mark_tile_dirty(&mut self, coord: NavTileCoord) // Marks one tile dirty (e.g. a door opened/closed, plank broke, tree felled, car parked).
NavSystem::mark_bounds_dirty(&mut self, min_xz: [f32 // Marks every tile overlapping the world XZ AABB `[min_xz..max_xz]` plus border margin as dirty.
NavSystem::requeue_dirty(&mut self, coord: NavTileCoord) // Puts a popped tile back at the front of the queue without reserving a new revision
NavSystem::pop_dirty_batch(&mut self, focus: Vec3, max_take: usize) -> Vec<(NavTileCoord, u64)> // Pops up to `max_take` dirty tiles closest to `focus`, reserving their latest revision numbers.
NavSystem::step_sync_budget(&mut self, focus: Vec3, max_builds: usize, max_ms: f32, mut gather_input: impl FnMut(NavTileCoord, &NavConfig) -> NavInputMesh,) -> usize // Synchronously builds queued dirty tiles within `max_builds` and `max_ms` time slice.
NavSystem::apply_built_tiles(&mut self, built: Vec<BuiltNavTile>) // Applies one or more finished tile builds into `Archipelago` and links seams.
NavSystem::set_active_paths(&mut self, paths: Vec<Vec<Vec3>>) // Replaces the current frame's active agent paths displayed when F1 nav view is toggled on.
NavSystem::debug_snapshot(&self) -> NavDebugSnapshot // Extracts navmesh edges and active agent polylines for F1 debug rendering.

game_core/src/particles/config.rs
pub struct PresetDef { count: u32, rate: f32, life_sec: [f32; 2], size_m: [f32; 2], size_end: f32, speed: [f32; 2], spread_deg: f32, gravity: f32, drag: f32, additive: bool, color_start: [f32; 4], color_end: [f32; 4] } // One particle kind: how many (burst) or how fast (`rate`, per second) it spawns, how it
pub struct Budgets { low: usize, medium: usize, high: usize } // Particle budgets per graphics preset.
pub struct ParticleConfig { version: u32, budgets: Budgets, ground_normal_min_y: f32, presets: BTreeMap<String, PresetDef> } // All particle settings.
ParticleConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text.
ParticleConfig::load() -> Result<Self, String> // Loads `data/particles.json` from the repository.
ParticleConfig::preset(&self, name: &str) -> Option<&PresetDef> // The preset named `name`, if it exists.
ParticleConfig::budget_for(&self, quality: &str) -> usize // Particle cap for a graphics preset name (`low`, `medium` or `high`; other names use medium).

game_core/src/particles/emit.rs
pub fn hash01(seed: u64) -> f32 // SplitMix64 hash of `seed` mapped to [0, 1).
pub struct RateEmitter { carry: f32 } // Number of particles a steady `rate` (per second) makes in `dt`, carrying the fraction over.
RateEmitter::step(&mut self, rate: f32, dt: f32) -> u32 // Returns how many particles to spawn this step.
pub fn spawn_burst(pool: &mut ParticlePool, preset: &PresetDef, origin: Vec3, dir: Vec3, seed: u64,) -> u32 // Spawns one particle per `count` (from the preset) around `dir` at `origin`. Returns how many
pub fn spawn_steady(pool: &mut ParticlePool, preset: &PresetDef, origin: Vec3, dir: Vec3, n: u32, seed: u64,) -> u32 // Spawns `n` particles of `preset` from a steady emitter at `origin` (a fire), direction `dir`.

game_core/src/particles/mod.rs

game_core/src/particles/pool.rs
pub struct Particle { pos: Vec3, vel: Vec3, age: f32, life: f32, size0: f32, size1: f32, color0: [f32; 4], color1: [f32; 4], gravity: f32, drag: f32, additive: bool } // One live particle.
pub struct ParticleInstance { pos: Vec3, size: f32, color: [f32; 4], additive: bool } // What the renderer needs for one particle: where, how big, what colour (already blended over
pub struct ParticlePool { items: Vec<Particle>, cap: usize } // Fixed-capacity pool of particles.
ParticlePool::new(cap: usize) -> Self // An empty pool that never holds more than `cap` particles.
ParticlePool::spawn(&mut self, p: Particle) -> bool // Adds a particle; returns false (and drops it) when the pool is full.
ParticlePool::update(&mut self, dt: f32) // Ages every particle by `dt` seconds and removes the ones whose life is over.
ParticlePool::len(&self) -> usize // Particles alive now.
ParticlePool::is_empty(&self) -> bool // True when no particle is alive.
ParticlePool::capacity(&self) -> usize // Most particles the pool holds.
ParticlePool::clear(&mut self) // Removes every particle.
ParticlePool::fill_instances(&self, additive: bool, out: &mut Vec<ParticleInstance>) // Writes one instance per live particle into `out` (cleared first; reuses its memory).
pub fn instance_of(p: &Particle) -> ParticleInstance // The instance for one particle at its current age.

game_core/src/profile_stats/mod.rs
pub const STATS_MAX_STEP_METRES: f32 // Maximum distance in metres a player can move in one physics frame before being considered a teleport.
pub struct ProfileStats { kills: HashMap<String, u32>, headshots: u32, deaths: u32, highest_day: i32, play_time_seconds: f64, distance_walked: f32, distance_driven: f32, last_xz: Option<glam::Vec2> } // Lifetime numbers for the hub's Profile tab.
ProfileStats::new() -> Self // Creates a new `ProfileStats` instance with default values (day 1, zero counters).
ProfileStats::record_kill(&mut self, zombie_id: &str, headshot: bool) // Records a kill made by the player for a specific zombie type.
ProfileStats::on_kill(&mut self, headshot: bool) // Convenience helper for recording an unknown/generic kill with headshot status.
ProfileStats::record_death(&mut self) // Records a death of the player.
ProfileStats::on_death(&mut self) // Convenience alias for `record_death`.
ProfileStats::on_day(&mut self) // Advances the highest day reached by 1.
ProfileStats::record_day(&mut self, day: i32) // Updates the highest day reached if `day` is higher.
ProfileStats::add_play_time(&mut self, seconds: f64) // Adds play time in seconds (pausing stops the clock).
ProfileStats::add_walked(&mut self, metres: f32) // Adds walking distance in metres.
ProfileStats::add_driven(&mut self, metres: f32) // Adds driving distance in metres.
ProfileStats::update_position(&mut self, pos_xz: glam::Vec2) // Tracks walking distance from horizontal movement, filtering out jumps >= 5m as teleports.
ProfileStats::reset_position(&mut self) // Resets the position tracker (e.g. after teleport or respawn).
ProfileStats::kills(&self) -> u32 // Total kills across all zombie types.
ProfileStats::kills_by_type(&self) -> &HashMap<String, u32> // Kills breakdown by zombie type.
ProfileStats::headshots(&self) -> u32 // Total headshot kills.
ProfileStats::deaths(&self) -> u32 // Total player deaths.
ProfileStats::highest_day(&self) -> i32 // The highest day reached.
ProfileStats::days_survived(&self) -> i32 // Full days after day 1 that the player has survived through.
ProfileStats::play_time_seconds(&self) -> f64 // Total play time in seconds.
ProfileStats::play_time(&self) -> f64 // Total play time in seconds (convenience alias).
ProfileStats::distance_metres(&self) -> f32 // Total distance in metres (walked + driven).
ProfileStats::distance_walked(&self) -> f32 // Distance walked in metres.
ProfileStats::distance_driven(&self) -> f32 // Distance driven in metres.
ProfileStats::to_save(&self) -> serde_json::Value // Saves stats to JSON using exact Godot save keys.
ProfileStats::from_save(&mut self, data: &serde_json::Value) // Loads stats from JSON using exact Godot save keys.
ProfileStats::from_save_value(data: &serde_json::Value) -> Self // Constructs a `ProfileStats` instance from a saved JSON value.

game_core/src/ragdoll/bones.rs
pub fn joint_anchors(names: &[String], parents: &[Option<usize>], plan: &[SegmentPlan]) -> Vec<Option<usize>> // For each joint (in rig order), the index of the segment that drives it, or None.
pub fn joint_offsets(seg_world: &[Mat4], anchors: &[Option<usize>], globals: &[Mat4]) -> Vec<Mat4> // Offsets of every joint from its anchor segment, given the segments' spawn matrices and the
pub fn joint_globals(seg_world: &[Mat4], anchors: &[Option<usize>], offsets: &[Mat4]) -> Vec<Mat4> // Joint globals for the current segment matrices. Unanchored joints use their stored offset as is.

game_core/src/ragdoll/config.rs
pub struct RagdollConfigError(pub String) // Error reading `data/ragdoll.json`.
pub struct SegmentDef { name: String, from: String, to: Option<String>, length: f32, parent: Option<String>, radius: f32, limit_deg: f32, mass: f32 } // One body segment: a capsule that follows the rig bones `from` (and `to`, when given).
pub struct RagdollConfig { version: u32, ragdoll_cap_by_preset: std::collections::BTreeMap<String, usize>, near_distance_m: f32, strong_knock_m: f32, strong_impulse_scale: f32, impulse_scale: f32, max_speed_ms: f32, settle_speed_ms: f32, settle_seconds: f32, max_ragdoll_seconds: f32, corpse_seconds: f32, sink_seconds: f32, sink_depth_m: f32, corpse_cap: usize, ground_half_m: f32, ground_cell_m: f32, segments: Vec<SegmentDef> } // Tuning for active ragdolls and corpses.
RagdollConfig::from_json(text: &str) -> Result<Self, RagdollConfigError> // Parses the JSON text.
RagdollConfig::load() -> Result<Self, RagdollConfigError> // Loads `data/ragdoll.json` from the repository.
RagdollConfig::ground_size(&self) -> usize // Samples per side of the ground grid (odd, so the body's own cell is in the middle).
RagdollConfig::cap_for(&self, preset: &str) -> usize // Active ragdoll cap for a graphics preset name (unknown names get the medium cap).

game_core/src/ragdoll/layout.rs
pub struct SegmentPlan { name: String, center: Vec3, rot: Quat, half_len: f32, radius: f32, mass: f32, parent: Option<usize>, parent_anchor: Vec3, child_anchor: Vec3, limit_rad: f32, from_bone: String } // One capsule in its spawn pose, in model space (the zombie's feet at the origin).
pub fn plan_segments(cfg: &RagdollConfig, bone: &dyn Fn(&str) -> Option<Vec3>) -> Option<Vec<SegmentPlan>> // Builds the segment plan. `bone` gives a rig bone's model-space position by name; None if the
pub fn plan_segments_omitting(cfg: &RagdollConfig, bone: &dyn Fn(&str) -> Option<Vec3>, omit: &dyn Fn(&str) -> bool,) -> Option<Vec<SegmentPlan>> // Like `plan_segments`, but a segment whose start bone is `omit` (a lost limb, R87) is left out,

game_core/src/ragdoll/mod.rs

game_core/src/ragdoll/pool.rs
pub struct RagdollPool { cap: usize, active: Vec<(u64, f32)> } // Active ragdolls, oldest first. When a new one needs room, the oldest becomes a plain corpse.
RagdollPool::new(cap: usize) -> Self
RagdollPool::cap(&self) -> usize
RagdollPool::set_cap(&mut self, cap: usize) -> Vec<u64> // Changes the cap (graphics preset). Lowering it evicts the oldest; returns the evicted ids.
RagdollPool::admit(&mut self, id: u64) -> Option<u64> // Adds a ragdoll. Returns the id of the oldest one that was turned into a corpse to make room
RagdollPool::tick(&mut self, dt: f32) // Ages every active ragdoll by `dt` seconds.
RagdollPool::remove(&mut self, id: u64) -> bool // Takes a ragdoll out (it settled, or its zombie was removed). True when it was active.
RagdollPool::contains(&self, id: u64) -> bool
RagdollPool::len(&self) -> usize
RagdollPool::is_empty(&self) -> bool
RagdollPool::ids(&self) -> impl Iterator<Item = u64> + '_
pub fn corpses_to_drop(dead: &[(u64, f32)], cap: usize) -> Vec<u64> // Dead bodies to remove so that at most `cap` stay. `dead` is (id, seconds dead); the longest
pub fn sink_offset(dead_for: f32, corpse_seconds: f32, sink_seconds: f32, sink_depth: f32) -> f32 // How far a corpse has sunk (metres, 0 = not sinking yet). It starts sinking `sink_seconds`
pub struct SettleTracker { rest_time: f32, total_time: f32 } // Decides when a ragdoll has come to rest. Counts time while the fastest body is slower than
SettleTracker::step(&mut self, dt: f32, max_body_speed: f32, speed: f32, seconds: f32, max_seconds: f32) -> bool // Advances by `dt` with the fastest body speed `max_body_speed`. True when settled or timed out.

game_core/src/skills/def.rs
pub struct SkillDef { id: String, name: String, max_level: u32, xp_base: f32, xp_growth: f32, bonus_per_level: HashMap<String, f32> } // Stats and scaling for one skill (port of scripts/Skills/SkillDef.cs).
SkillDef::xp_to_next(&self, level: u32) -> u32 // XP needed to advance from this level to the next.

game_core/src/skills/mod.rs

game_core/src/skills/perks.rs
pub struct XpRewardsConfig { medical_item: f32, build_place: f32, build_upgrade: f32, camp_upgrade: f32, metres_per_stealth_xp: f32, stealth_kill: f32, vehicle_repair: f32, camp_job_claim: f32, recruit_hire: f32, max_book_xp_boost: f32 } // Tuning numbers for skill XP sources and book caps loaded from `data/perks.json`.
pub struct PerkDef { id: String, name: String, description: String, bonuses: HashMap<String, f32> } // One selectable perk at a 5-level skill milestone.
pub struct PerkTier { level: u32, choices: Vec<PerkDef> } // A binary perk tier for one skill (unlocked at `level`, offering 2 choices).
pub struct PerkRegistry { tiers: Vec<u32>, skills: HashMap<String, Vec<PerkTier>>, xp_rewards: XpRewardsConfig } // Registry of skill perk tiers and XP reward tuning loaded from `data/perks.json`.
PerkRegistry::shared() -> Arc<Self> // Process-wide cached `PerkRegistry` loaded from `data/perks.json`.
PerkRegistry::from_repo() -> Result<Self, String> // Loads `data/perks.json` from the repository root.
PerkRegistry::load(path: &Path) -> Result<Self, String> // Reads and validates a perks JSON file at `path`.
PerkRegistry::from_json(text: &str) -> Result<Self, String> // Parses and validates `data/perks.json` text.
PerkRegistry::tiers(&self) -> &[u32] // Milestone levels defined in `data/perks.json` (e.g. `[5, 10, 15, 20]`).
PerkRegistry::tiers_for(&self, skill_id: &str) -> &[PerkTier] // All perk tiers for `skill_id`, ordered by level.
PerkRegistry::tier_for(&self, skill_id: &str, level: u32) -> Option<&PerkTier> // The perk tier at `level` for `skill_id`, if any.
PerkRegistry::get_perk(&self, skill_id: &str, level: u32, perk_id: &str) -> Option<&PerkDef> // Looks up a perk definition by skill, tier level, and perk id.
PerkRegistry::xp_rewards(&self) -> &XpRewardsConfig // XP reward tuning loaded from `data/perks.json`.

game_core/src/skills/registry.rs
pub struct SkillRegistry { defs: HashMap<String, SkillDef>, all: Vec<SkillDef> } // Registry of all skills loaded from data/skills.json (port of scripts/Skills/SkillRegistry.cs).
SkillRegistry::from_repo() -> Result<Self, Box<dyn std::error::Error>>
SkillRegistry::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
SkillRegistry::from_json(text: &str) -> Result<Self, serde_json::Error>
SkillRegistry::all(&self) -> &[SkillDef] // All skills in the order defined in skills.json.
SkillRegistry::get(&self, id: &str) -> Option<&SkillDef> // Finds a skill definition by its id.
SkillRegistry::contains(&self, id: &str) -> bool

game_core/src/skills/rewards.rs
pub const HEADSHOT_MULTIPLIER: f32 // Headshot kill XP multiplier (port of scripts/Skills/XpRewards.cs HeadshotMultiplier).
pub const METRES_PER_AGILITY_XP: f32 // Metres of sprinting required for 1 Agility XP (port of scripts/Skills/XpRewards.cs MetresPerAgilityXp).
pub fn combat_xp_for_kill(base_xp: f32, is_headshot: bool) -> f32 // Calculates Combat XP awarded for killing a zombie.
pub struct AgilityTracker { sprint_metres: f32 } // Tracks sprinting distance and awards Agility XP (port of scripts/Skills/XpRewards.cs).
AgilityTracker::new() -> Self
AgilityTracker::add_sprint_distance(&mut self, horizontal_metres: f32) -> u32 // Adds horizontal sprinting distance in metres and returns integer Agility XP earned.
pub struct StealthTracker { sneak_metres: f32 } // Tracks crouched sneaking distance and awards Stealth XP.
StealthTracker::new() -> Self
StealthTracker::add_sneak_distance(&mut self, horizontal_metres: f32, metres_per_xp: f32) -> u32 // Adds horizontal crouched sneaking distance in metres and returns integer Stealth XP earned.

game_core/src/skills/system.rs
pub struct SkillProgress { level: u32, xp: f32 } // Current level and partial XP inside the level for one skill.
pub struct SkillSystem { registry: Arc<SkillRegistry>, perks: Arc<PerkRegistry>, skills: HashMap<String, SkillProgress>, picked_perks: HashMap<String, HashMap<u32, String>>, xp_boosts: HashMap<String, f32>, xp_multiplier: f32, legacy_xp_bonus: f32 } // The player's skill progression, perks, book XP boosts, and stat bonuses.
SkillSystem::new(registry: Arc<SkillRegistry>) -> Self // Creates a fresh skill system with all skills at level 1 and 0 XP.
SkillSystem::with_perks(registry: Arc<SkillRegistry>, perks: Arc<PerkRegistry>) -> Self // Creates a skill system with an explicit perk registry (useful in unit tests).
SkillSystem::from_repo() -> Result<Self, Box<dyn std::error::Error>> // Loads SkillRegistry and PerkRegistry from repo and initializes all skills.
SkillSystem::registry(&self) -> &SkillRegistry
SkillSystem::perks(&self) -> &PerkRegistry // Perk definitions and XP reward tuning.
SkillSystem::picked_perk(&self, skill_id: &str, tier_level: u32) -> Option<&str> // Returns the perk id chosen for `(skill_id, tier_level)`, if any.
SkillSystem::can_pick_perk(&self, skill_id: &str, tier_level: u32, perk_id: &str) -> bool // True if `perk_id` is unlocked, unpicked at `tier_level`, and valid for `skill_id`.
SkillSystem::pick_perk(&mut self, skill_id: &str, tier_level: u32, perk_id: &str,) -> Result<&PerkDef, String> // Picks `perk_id` at milestone `tier_level` for `skill_id`.
SkillSystem::pending_perk_count(&self, skill_id: &str) -> usize // Number of unlocked perk tiers for `skill_id` that still need a choice.
SkillSystem::total_pending_perks(&self) -> usize // Total number of unpicked unlocked perks across all skills.
SkillSystem::xp_boost(&self, skill_id: &str) -> f32 // Permanent XP multiplier bonus from skill books for `skill_id` (e.g. 0.25 = +25% XP).
SkillSystem::apply_skill_book(&mut self, skill_id: &str, boost: f32) -> Result<f32, String> // Applies a skill book's permanent XP boost to `skill_id`, up to the configured cap.
SkillSystem::set_xp_multiplier(&mut self, multiplier: f32) // Temporary XP multiplier applied to every add (the Rested comfort buff). 1.0 turns it off.
SkillSystem::xp_multiplier(&self) -> f32 // The temporary XP multiplier in force (1.0 when nothing is active).
SkillSystem::set_legacy_xp_bonus(&mut self, bonus: f32) // Sets the permanent legacy XP bonus as a fraction (0.05 = +5%).
SkillSystem::legacy_xp_bonus(&self) -> f32 // The permanent legacy XP bonus in force (0.0 when none).
SkillSystem::get_level(&self, id: &str) -> u32 // Current level of a skill (starts at 1). Returns 1 if unknown.
SkillSystem::get_xp(&self, id: &str) -> f32 // XP earned inside the current level. Returns 0.0 if unknown.
SkillSystem::get_xp_to_next(&self, id: &str) -> u32 // XP still needed to reach the next level. Returns 0 at or above max level.
SkillSystem::get_bonus(&self, stat: &str) -> f32 // Sum over all skills of (bonus per level) * (level - 1), plus all chosen perk bonuses.
SkillSystem::add_xp(&mut self, id: &str, amount: f32) -> (f32, Vec<u32>) // Adds XP (scaled by any active skill-book XP boost) and handles level-ups.
SkillSystem::to_save(&self) -> serde_json::Value // Saves each skill as `{ "level": int, "xp": float }`, plus optional `_perks` and `_xp_boosts`.
SkillSystem::from_save(&mut self, data: &serde_json::Value) // Loads saved skills, perks, and book XP boosts. Unknown ids are ignored and values clamped.

game_core/src/springs/config.rs
pub struct SpringConfigError(pub String) // Error reading `data/springs.json`.
pub struct SpringConfig { version: u32, recoil_omega: f32, recoil_zeta: f32, hit_shove_omega: f32, hit_shove_zeta: f32, hit_shove_max_m: f32, hit_shove_impulse_m: f32, hit_shove_knock_ref_m: f32 } // Tuning for every spring in the game.
SpringConfig::from_json(text: &str) -> Result<Self, SpringConfigError> // Parses the JSON text.
SpringConfig::load() -> Result<Self, SpringConfigError> // Loads `data/springs.json` from the repository.

game_core/src/springs/mod.rs
pub const MAX_SUBSTEP_SEC: f32 // Largest integration step (seconds). Keeps `omega * step` small so the spring stays stable.
pub const MAX_SUBSTEPS: u32 // Most sub-steps in one call, so a huge frame time cannot stall the game.
pub fn substeps(dt: f32) -> u32 // Number of equal sub-steps for `dt` seconds (0 for a non-positive or non-finite `dt`).
pub struct Spring1 { pos: f32, vel: f32 } // One-dimensional spring toward 0.
Spring1::kick(&mut self, impulse: f32) // Adds a velocity change (an impulse, per unit mass).
Spring1::step(&mut self, dt: f32, omega: f32, zeta: f32) // Moves the spring forward by `dt` seconds with the given `omega` and `zeta`.
Spring1::settled(&self, eps: f32) -> bool // True when the spring is at rest (within `eps` in both position and speed).
pub struct Spring3 { pos: glam::Vec3, vel: glam::Vec3 } // Three-dimensional spring toward the origin (same maths per axis).
Spring3::kick(&mut self, impulse: glam::Vec3) // Adds a velocity change along `impulse`.
Spring3::step(&mut self, dt: f32, omega: f32, zeta: f32) // Moves the spring forward by `dt` seconds.

game_core/src/springs/shove.rs
pub fn shove_kick(cfg: &SpringConfig, knock: Vec3) -> Vec3 // Speed (m/s) that a hit with `knock` (flat knockback) gives the shove spring.
pub fn step_shove(s: &mut Spring3, dt: f32, cfg: &SpringConfig) // Steps one shove spring by `dt` and clamps its offset to `hitShoveMaxM`.

game_core/src/weapons/ammo.rs
pub enum AmmoEffect { Standard, HollowPoint, ArmorPiercing, Slug, Buckshot, Fire } // What one ammo item does to a hit.
AmmoEffect::tag(&self) -> &'static str // Short tag put on a `DamageInfo` damage type, e.g. `"bullet_ap"`.
AmmoEffect::from_tag(tag: &str) -> Self // Reads an effect back from a damage type tag (`"shotgun_slug"` -> Slug).
pub struct AmmoDef { id: String, name: String, effect: AmmoEffect, damage_mult: f32, armored_mult: f32, ignore_armor: bool, pellets: u32, range_mult: f32, burn: bool } // One ammo variant from `data/ammo_types.json`, keyed by the ammo item id.
AmmoDef::damage(&self, base: f32) -> f32 // Damage of one hit after this ammo.
AmmoDef::range(&self, base: f32) -> f32 // Range of one shot after this ammo.
AmmoDef::pellets_or(&self, weapon_pellets: u32) -> u32 // Pellets for one shot: the ammo's own count, or the weapon's when the ammo sets none.
AmmoDef::armor_multiplier(&self, base_armor: f32) -> f32 // The target's armor multiplier after this ammo. Armor piercing ignores it; hollow point
AmmoDef::damage_tag(&self, base: &str) -> String // Damage type of one hit, so the live hit code can read the ammo back.
pub fn armor_mult_for_tag(tag: &str, base_armor: f32) -> f32 // The armor multiplier a hit of this damage tag gets on top of the target's own armor.
pub struct AmmoRegistry { defs: BTreeMap<String, AmmoDef> } // Every ammo variant from `data/ammo_types.json`, keyed by item id.
pub enum AmmoLoadError { Io, Parse }
AmmoRegistry::from_repo() -> Result<Self, AmmoLoadError> // Loads `data/ammo_types.json` from the repository root.
AmmoRegistry::load(path: &Path) -> Result<Self, AmmoLoadError> // Reads an ammo file at `path`.
AmmoRegistry::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses ammo JSON text. Each entry's `id` is set from its key.
AmmoRegistry::get(&self, id: &str) -> Option<&AmmoDef> // The ammo variant with this item id, or None.
AmmoRegistry::len(&self) -> usize
AmmoRegistry::is_empty(&self) -> bool
AmmoRegistry::iter(&self) -> impl Iterator<Item = &AmmoDef> // Every ammo variant, in id order.

game_core/src/weapons/attachments.rs
pub enum AttachSlot { Optic, Muzzle, Magazine, Grip, Stock, MeleeMod } // Mount slot on a weapon. At most one attachment per slot can be active at a time.
AttachSlot::as_str(&self) -> &'static str // Lowercase slot key used in JSON files (`data/attachments.json`, `data/weapon_mounts.json`).
pub struct AttachEffects { spread_mult: f32, kick_mult: f32, noise_mult: f32, mag_bonus: f32, reload_mult: f32, scope_fov: Option<f32>, hip_spread_mult: f32, melee_damage: f32, bleed_chance: f32, swing_speed: f32, weapon_light: bool } // Stat modifiers applied by one attachment.
pub struct AttachmentDef { id: String, name: String, slot: AttachSlot, fits: Vec<String>, model: String, price_scrap: u32, effects: AttachEffects } // One weapon attachment loaded from `data/attachments.json`.
AttachmentDef::fits_weapon(&self, weapon_id: &str) -> bool // Returns true if this attachment can be mounted on `weapon_id`.
pub enum AttachmentLoadError { Io, Parse, Validation }
pub struct AttachmentRegistry { defs: BTreeMap<String, AttachmentDef> } // Every attachment from `data/attachments.json`, keyed by id.
AttachmentRegistry::from_repo() -> Result<Self, AttachmentLoadError> // Loads `data/attachments.json` from the repo root via `paths::repo_path`.
AttachmentRegistry::load(path: &Path) -> Result<Self, AttachmentLoadError> // Reads an attachments JSON file from `path`.
AttachmentRegistry::from_json(text: &str) -> Result<Self, AttachmentLoadError> // Parses attachments JSON text, assigns each entry's `id`, and validates numeric fields.
AttachmentRegistry::get(&self, id: &str) -> Option<&AttachmentDef>
AttachmentRegistry::contains(&self, id: &str) -> bool
AttachmentRegistry::len(&self) -> usize
AttachmentRegistry::is_empty(&self) -> bool
AttachmentRegistry::iter(&self) -> impl Iterator<Item = &AttachmentDef> // Every attachment definition in id order.
AttachmentRegistry::for_weapon<'a>(&'a self, weapon_id: &'a str) -> impl Iterator<Item = &'a AttachmentDef> // Every attachment that fits on `weapon_id`, in id order.
pub fn can_fit(attachment_id: &str, weapon_id: &str, reg: &AttachmentRegistry) -> bool // Returns true if `attachment_id` exists in `reg` and fits `weapon_id`.
pub fn kick_mult(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 // Combined recoil/kick multiplier for `mods` fitted to `weapon_id`.
pub fn melee_damage_bonus(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 // Sum of flat melee damage bonuses from fitted `mods` (bayonet, serrated edge).
pub fn bleed_chance(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 // Total bleed chance (0..1) from fitted `mods` (nail wrap).
pub fn swing_speed_mult(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> f32 // Swing speed multiplier from fitted `mods` (grip tape); 1.0 when none fit.
pub fn has_weapon_light(mods: &[String], weapon_id: &str, reg: &AttachmentRegistry) -> bool // True when a fitted mod turns on the under-barrel weapon light.
pub fn effective_stats(base: &WeaponDef, mods: &[String], reg: &AttachmentRegistry) -> WeaponDef // Computes a weapon's effective stats with `mods` applied.

game_core/src/weapons/mod.rs
pub mod ammo
pub mod attachments
pub mod wear
pub enum WeaponKind { Melee, Gun, Bow, Throwable } // Melee weapons swing; guns fire; bows shoot arrows; throwables are thrown. Unknown kinds fail the load so a typo in data is caught early.
pub struct WeaponAnim { attack: Option<String>, impact: f32, aim: Option<String>, fire: Option<String>, reload: Option<String>, bash: Option<String> } // Clip names the player plays with a weapon (the "anim" block of weapons.json).
pub struct WeaponHold { pos: [f32; 3], rot: [f32; 3] } // Offset of the model from the default grip. Pos in metres, rot in degrees (x, y, z).
pub struct WeaponScope { fov: f32, sensitivity: f32 } // Zoom while aiming: `fov` in degrees, mouse look scaled by `sensitivity`.
pub struct WeaponDef { id: String, name: String, kind: WeaponKind, damage: f32, range: f32, arc_deg: f32, windup: f32, cooldown: f32, stamina_cost: f32, knockback: f32, stagger: f32, max_targets: u32, noise_radius: f32, two_handed: bool, headshot_multiplier: f32, fire_interval: f32, magazine_size: u32, ammo_item: String, ammo_types: Vec<String>, reload_time: f32, spread_hip_deg: f32, spread_aim_deg: f32, pellets: u32, scope: Option<WeaponScope>, auto: bool, recoil_climb: f32, bash_damage: f32, bash_impact: f32, mag_swap: Option<[f32; 2]>, gravity: f32, draw_time: f32, arrow_speed: f32, projectile_model: String, throwable: bool, throw_speed: f32, throw_damage: f32, pickup_chance: f32, max_flight_seconds: f32, bounce_restitution: f32, fuse: f32, blast_radius: f32, blast_damage: f32, min_edge_frac: f32, anim: WeaponAnim, model: String, hold: WeaponHold, aim_hold: Option<WeaponHold>, fp_hold: Option<WeaponHold>, tags: Vec<String>, color: String, size: [f32; 3] } // Stats for one weapon, one entry of data/weapons.json (port of scripts/Combat/WeaponDef.cs).
WeaponDef::is_gun(&self) -> bool
WeaponDef::is_bow(&self) -> bool
WeaponDef::is_throwable(&self) -> bool
pub struct WeaponRegistry { defs: BTreeMap<String, WeaponDef> } // Every weapon from weapons.json, keyed by id (port of scripts/Combat/WeaponRegistry.cs).
pub enum WeaponLoadError { Io, Parse }
WeaponRegistry::load(path: &Path) -> Result<Self, WeaponLoadError> // Reads a weapons.json file. Callers pass the path (see `paths::repo_path`), so tests and the
WeaponRegistry::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses weapons.json text. Each weapon's `id` is set from its key.
WeaponRegistry::get(&self, id: &str) -> Option<&WeaponDef> // The weapon with this id, or None if there is none.
WeaponRegistry::len(&self) -> usize
WeaponRegistry::is_empty(&self) -> bool
WeaponRegistry::iter(&self) -> impl Iterator<Item = &WeaponDef> // Every weapon, in id order.

game_core/src/weapons/wear.rs
pub enum WearLoadError { Io, Parse } // Errors returned when loading `data/weapon_wear.json`.
pub struct WeaponWearEntry { wear_per_shot: f32, wear_per_hit: f32 } // Per-weapon wear rates from `data/weapon_wear.json`.
pub struct WearConfig { jam_below: f32, jam_chance_max: f32, spread_below: f32, spread_mult_max: f32, melee_damage_mult_at_zero: f32, weapons: BTreeMap<String, WeaponWearEntry> } // Global and per-weapon wear settings loaded from `data/weapon_wear.json`.
WearConfig::from_repo() -> Result<Self, WearLoadError> // Loads `data/weapon_wear.json` from the repository root.
WearConfig::load(path: &Path) -> Result<Self, WearLoadError> // Reads a weapon wear JSON file at `path`.
WearConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses weapon wear configuration from JSON text.
WearConfig::wear_per_shot(&self, weapon_id: &str) -> f32 // Condition lost per shot for the given weapon id (0.0 if not configured).
WearConfig::wear_per_hit(&self, weapon_id: &str) -> f32 // Condition lost per melee hit for the given weapon id (0.0 if not configured).
pub fn apply_shot_wear(stack: &mut ItemStack, cfg: &WearConfig) // Applies one shot's wear to a weapon stack (guns and bows). Never drops below 0.0.
pub fn apply_hit_wear(stack: &mut ItemStack, cfg: &WearConfig) // Applies one melee hit's wear to a weapon stack. Never drops below 0.0.
pub fn is_broken(cond: f32) -> bool // True when a weapon has reached zero condition and cannot fire until repaired.
pub fn jam_chance(cond: f32, cfg: &WearConfig) -> f32 // Jam probability in 0.0..=jam_chance_max for the given condition.
pub fn jam_roll(cond: f32, cfg: &WearConfig, mut rng: impl FnMut() -> f32) -> bool // Rolls whether a shot jams at `cond` using an RNG closure returning `[0.0, 1.0)`.
pub fn spread_mult(cond: f32, cfg: &WearConfig) -> f32 // Spread multiplier at `cond`: 1.0 at or above `spread_below`, rising smoothly to `spread_mult_max` at 0.0.
pub fn melee_damage_mult(cond: f32, cfg: &WearConfig) -> f32 // Melee damage multiplier at `cond`: 1.0 when brand new, scaling smoothly down to `melee_damage_mult_at_zero` at 0.0.
pub const GUN_PARTS_REPAIR_AMOUNT: f32 // Default condition restored by one `gun_parts` item (50 points out of 100).
pub fn repair_with_parts(stack: &mut ItemStack, amount: f32) -> bool // Raises a weapon stack's condition by `amount` (e.g. `0.5` for `gun_parts`), capped at full (`1.0`).

game_core/src/wetness/config.rs
pub struct PuddleConfig { max: usize, cell_m: f32, range_m: f32, min_wetness: f32, chance_at_full: f32, radius_min_m: f32, radius_max_m: f32, lift_m: f32 } // Puddle numbers (`puddles` in `data/wetness.json`).
pub struct WetnessConfig { rain_rate_per_s: f32, storm_rate_mul: f32, dry_sun_per_s: f32, dry_dark_per_s: f32, wet_look_darken: f32, puddles: PuddleConfig } // Wetness numbers: rain fills it, sun and dark dry it.
WetnessConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text and checks the ranges.
WetnessConfig::load() -> Result<Self, String> // Loads `data/wetness.json` from the repository.

game_core/src/wetness/mod.rs

game_core/src/wetness/model.rs
pub fn rain_strength(cfg: &WetnessConfig, kind: WeatherKind, intensity: f32) -> f32 // How hard the sky is raining for the wetness model (0..1). Rain and storms count; snow and
pub struct Wetness { value: f32 } // Wetness of the ground, 0..1.
Wetness::dry() -> Self // Dry ground.
Wetness::value(&self) -> f32 // Current wetness, 0..1.
Wetness::set(&mut self, value: f32) // Sets the wetness (clamped to 0..1). Used by scenes and tests.
Wetness::step(&mut self, dt: f32, rain: f32, sunny: bool, cfg: &WetnessConfig) // Advances by `dt` game seconds. `rain` is 0..1 (see `rain_strength`); `sunny` is daylight.
Wetness::darken(&self, cfg: &WetnessConfig) -> f32 // The wet look: how much to darken the ground (0 dry .. `wet_look_darken` soaked).

game_core/src/wetness/puddles.rs
pub struct Puddle { x: f32, z: f32, radius: f32 } // One puddle on the ground (x, z in the world, radius in metres).
pub fn fill(wetness: f32, min_wetness: f32) -> f32 // How far a puddle has filled, 0 (none) .. 1 (full size). It shrinks as the ground dries.
pub fn puddle_spots(cfg: &PuddleConfig, centre: (f32, f32), wetness: f32, seed: i32) -> Vec<Puddle> // The puddles around `centre` (x, z) for this wetness, nearest first, at most `cfg.max`.

game_core/src/wind_carry/mod.rs
pub struct WindCarryConfig { min_wind_mps: f32, full_wind_mps: f32, downwind_noise_mul: f32, upwind_noise_mul: f32, scent_drift_m_per_mps: f32, scent_drift_max_m: f32 } // Wind carry numbers.
WindCarryConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text and checks the numbers.
WindCarryConfig::load() -> Result<Self, String> // Loads `data/wind_carry.json` from the repository.
WindCarryConfig::noise_factor(&self, wind: Vec2, source: Vec2, listener: Vec2) -> f32 // Multiplier on a sound's hearing radius for a listener at `listener` when the sound came
WindCarryConfig::scent_drift(&self, wind: Vec2) -> Vec2 // Where a scent drop made at the player's feet ends up: pushed downwind (ground plane).
