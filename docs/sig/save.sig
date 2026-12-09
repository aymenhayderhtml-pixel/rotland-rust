save/examples/check_godot.rs

save/src/backup.rs
pub struct BackupConfig { keep_count: usize } // Backup settings, read from `data/save_backup.json`.
BackupConfig::from_json(text: &str) -> Result<Self, serde_json::Error>
pub fn backup_path(main: &Path, n: usize) -> PathBuf // Path of backup number `n` for the main file: `<main>.bak<n>`.
pub fn rotate(main: &Path, keep: usize) -> std::io::Result<()> // Shifts the backups up by one (dropping the oldest) and copies `main` to `bak1`.
pub fn rotate_if_good(main: &Path, keep: usize) // Rotates the backups only when the current main file is a good save.
pub fn newest_good(main: &Path, keep: usize, parses: impl Fn(&str) -> bool,) -> Option<(usize, String)> // The first of `bak1..bakN` whose text passes `parses` (`bak1` is the newest), with its number.
pub fn remove_all(main: &Path, keep: usize) // Removes `bak1..bakN` (missing files are ignored).
Slots::with_backups(mut self, keep: usize) -> Self // Keeps `keep` backup copies of each slot file (0 = no backups, the default).
Slots::read_with_source(&self, slot: usize) -> Result<LoadedSave, SaveError> // Reads the main file if it is good, else the newest good backup, else returns the main file's error.
pub struct LoadedSave { file: SaveFile, from_backup: Option<usize> } // A loaded save and where it came from.

save/src/error.rs
pub enum SaveError { Io, Json, ProtectedPath, SlotNotFound, InvalidSlot, UnsupportedVersion, Corrupted }

save/src/file.rs
pub const FORMAT_VERSION: i32
pub fn utc_now_iso8601() -> String // Formats the current system time as a UTC ISO 8601 string (e.g. "2026-11-16T08:00:00Z").
pub fn format_utc_timestamp(total_seconds: u64) -> String // Converts Unix seconds to an ISO 8601 UTC date-time string.
pub struct Systems { player: Option<PlayerSaveData>, stats: Option<StatsSaveData>, inventory: Option<InventorySaveData>, time: Option<TimeSaveData>, world: Option<WorldSaveData>, worldstate: Option<WorldStateSaveData>, difficulty: Option<DifficultySaveData>, wallet: Option<WalletSaveData>, weapons: Option<WeaponsSaveData>, settlements: Option<SettlementsSaveData>, base: Option<BaseSaveData>, extra: HashMap<String, serde_json::Value> } // The systems map containing known typed systems and preserving unknown systems as `serde_json::Value`.
Systems::new() -> Self
Systems::new_populated(seed: i32) -> Self // Creates a Systems struct with all typed systems populated with default values.
pub struct SaveFile { version: i32, saved_at_utc: String, systems: Systems } // Root Godot save file structure: `{ "version": 1, "savedAtUtc": "...", "systems": { ... } }`.
SaveFile::new() -> Self
SaveFile::new_populated(seed: i32) -> Self
SaveFile::from_json_str(s: &str) -> Result<Self, SaveError>
SaveFile::to_json_pretty(&self) -> Result<String, SaveError>

save/src/lib.rs
pub mod backup
pub mod error
pub mod file
pub mod slots
pub mod systems

save/src/slots.rs
pub const DEFAULT_SLOT_COUNT: usize // Three save slots per Godot's SaveSlots.Count = 3.
pub enum SlotState { Empty, Damaged, Filled } // Slot state for slot picker / info.
pub struct SlotInfo { slot: usize, state: SlotState, seed: i32, day: i32, play_time_s: f32, difficulty: String, saved_at: String } // Summary of a save slot for the picker.
SlotInfo::empty(slot: usize) -> Self
SlotInfo::damaged(slot: usize) -> Self
pub fn normalize_path(path: &Path) -> PathBuf // Normalizes a path by removing CurDir (.) and resolving ParentDir (..).
pub fn resolve_symlinks(path: &Path) -> PathBuf // Resolves symlinks in a path as far as possible (even for paths whose final file does not exist yet).
pub fn is_subpath_or_same(path: &Path, base: &Path) -> bool // Returns true if `path` is equal to or inside `base`.
pub fn default_base_dir() -> PathBuf // The Rust game's own save directory `<XDG_DATA_HOME or ~/.local/share>/rotland-rust/saves`.
pub fn godot_save_dir() -> PathBuf // The Godot game's save directory `~/.local/share/godot/app_userdata/Rotland/saves`.
pub fn is_protected_path(path: &Path) -> bool // Guard: returns true if the path is protected against write/delete.
pub struct Slots { base_dir: PathBuf, keep: usize } // Manages save slots in a directory.
Slots::new(base_dir: impl Into<PathBuf>) -> Self
Slots::path_for(&self, slot: usize) -> Result<PathBuf, SaveError>
Slots::info(&self, slot: usize) -> SlotInfo // Slot summary info matching `SaveSlots.Info`.
Slots::read(&self, slot: usize) -> Result<SaveFile, SaveError> // Reads and parses the save file at `slot`.
Slots::write(&self, slot: usize, save: &SaveFile) -> Result<(), SaveError> // Writes `save` to `slot` using a temp file then rename (matching `SaveFile.Write`).
Slots::delete(&self, slot: usize) -> Result<(), SaveError> // Deletes the save file for `slot`.
Slots::import_godot(&self, slot: usize) -> Result<SaveFile, SaveError> // Imports a Godot save slot into this Rust slot by READING the Godot file only.
Slots::import_godot_from(&self, slot: usize, godot_dir: &Path) -> Result<SaveFile, SaveError> // Imports from a custom Godot directory (useful for testing).
pub fn import_godot(slot: usize, dest: &Slots) -> Result<SaveFile, SaveError> // Copies a Godot slot into a Rust slot by READING the Godot file only.
pub fn import_godot_from(slot: usize, godot_dir: &Path, dest: &Slots) -> Result<SaveFile, SaveError> // Copies a slot from `godot_dir` into `dest` by READING only.

save/src/systems/base.rs
pub struct BasePartSaveData { id: u32, part: String, cell_x: i32, cell_z: i32, floor: u32, rot: u8, hp: f32, door_open: bool, position: Vec3Data, yaw: f32, boards: u32, tier: String } // One placed building part in a save slot.
pub struct BaseSaveData { next_id: u32, parts: Vec<BasePartSaveData> } // Base building system save data.
BaseSaveData::new(next_id: u32, parts: Vec<BasePartSaveData>) -> Self

save/src/systems/difficulty.rs
pub enum DeathRule { LoseAll, KeepHalf, KeepAll } // What happens on death.
pub struct DifficultySaveData { zombies: f32, loot: f32, damage: f32, death: DeathRule } // Multipliers and death rules for world difficulty.
DifficultySaveData::new(zombies: f32, loot: f32, damage: f32, death: DeathRule) -> Self
DifficultySaveData::label(&self) -> &'static str // Returns "Relaxed", "Normal", "Hard", or "Custom" matching `DifficultySettings.Label()`.

save/src/systems/inventory.rs
pub struct SavedSlot { slot: usize, id: String, count: u32, wear: Option<f32>, mods: Vec<String> } // One stack entry in inventory save data.
SavedSlot::new(slot: usize, id: impl Into<String>, count: u32) -> Self
pub struct InventorySaveData { stacks: Vec<SavedSlot> } // Inventory contents: backpack and hotbar (the first 6 slots, 0..5).
InventorySaveData::new(stacks: Vec<SavedSlot>) -> Self

save/src/systems/mod.rs
pub mod base
pub mod difficulty
pub mod inventory
pub mod player
pub mod settlements
pub mod stats
pub mod time
pub mod wallet
pub mod weapons
pub mod world
pub mod worldstate

save/src/systems/player.rs
pub struct Vec3Data { x: f32, y: f32, z: f32 } // 3D vector matching Godot's `{ "x": float, "y": float, "z": float }`.
Vec3Data::new(x: f32, y: f32, z: f32) -> Self
pub struct PlayerSaveData { position: Vec3Data, body_yaw: f32, camera_yaw: f32, camera_pitch: f32, health: f32, spawn: Vec3Data } // Player position, angles, health, and spawn point.

save/src/systems/settlements.rs
pub struct UpgradeInProgressSaveData { line: String, target_level: u8, hours_left: f32 } // Upgrade in progress save data.
pub struct CampUpgradesSaveData { walls_level: u8, guards_level: u8, workshop_level: u8, traders_level: u8, gunsmith_level: u8, in_progress: Option<UpgradeInProgressSaveData>, wall_hp: f32 } // Camp upgrades save data.
pub struct SettlementsSaveData { visited: Vec<String>, respawn: Option<String>, camp_upgrades: CampUpgradesSaveData } // Settlement watcher data: visited settlement IDs and respawn settlement.
SettlementsSaveData::new(visited: Vec<String>, respawn: Option<String>) -> Self

save/src/systems/stats.rs
pub struct StatsSaveData { kills: HashMap<String, u32>, headshots: u32, deaths: u32, highest_day: i32, play_time: f64, distance: f32 } // Lifetime stats for the player profile.

save/src/systems/time.rs
pub struct TimeSaveData { hour: f32, day: i32 } // In-game clock state.
TimeSaveData::new(hour: f32, day: i32) -> Self

save/src/systems/wallet.rs
pub struct WalletSaveData { dollars: i32 } // Player cash on hand.
WalletSaveData::new(dollars: i32) -> Self

save/src/systems/weapons.rs
pub struct WeaponsSaveData { equipped: String, magazines: HashMap<String, i32> } // Weapon holder data: equipped weapon and magazine counts for all guns used.
WeaponsSaveData::new(equipped: impl Into<String>, magazines: HashMap<String, i32>) -> Self

save/src/systems/world.rs
pub struct WeatherSaveData { kind: String, intensity: f32, wind: [f32; 2] } // Saved weather snapshot stored inside [`WorldSaveData`].
pub struct WorldSaveData { seed: i32, weather: Option<WeatherSaveData>, body_temp: Option<f32> } // World generator seed and optional weather state.
WorldSaveData::new(seed: i32) -> Self

save/src/systems/worldstate.rs
pub struct DroppedItemData { id: String, count: u32, x: f32, y: f32, z: f32 } // Item dropped on the ground in the open world.
DroppedItemData::new(id: impl Into<String>, count: u32, x: f32, y: f32, z: f32) -> Self
pub struct CampfireData { x: f32, y: f32, z: f32, hours: f32 } // Campfire placed in the open world (burns for up to 5 hours).
CampfireData::new(x: f32, y: f32, z: f32, hours: f32) -> Self
pub struct WorldStateSaveData { looted: Vec<String>, dropped: HashMap<String, Vec<DroppedItemData>>, fallen_trees: Vec<String>, campfires: HashMap<String, Vec<CampfireData>>, visited_pois: Vec<String> } // Changes to the open world: looted crates, dropped items, fallen trees, campfires, visited POIs.
