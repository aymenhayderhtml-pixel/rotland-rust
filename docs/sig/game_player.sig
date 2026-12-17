game_player/src/boats/camera.rs
pub fn chase_camera(boat: &Boat, cfg: &BoatConfig, water_y: f32) -> (Vec3, Vec3) // Eye and target for the chase camera. The eye sits `chaseCamDistanceM` behind the boat and

game_player/src/boats/config.rs
pub struct ZombieWade { max_depth_m: f32, grab_reach_m: f32 } // Zombie rules for the water around a boat.
pub struct BoatConfig { cruise_speed_mps: f32, turn_rate_deg_per_sec: f32, accel_mps2: f32, brake_mps2: f32, reverse_speed_mps: f32, hull_half_width_m: f32, hull_half_length_m: f32, min_water_depth_m: f32, get_in_range_m: f32, get_out_range_m: f32, seat_offset_m: [f32; 3], chase_cam_distance_m: f32, chase_cam_height_m: f32, noise_radius_m: f32, zombie_wade: ZombieWade, dock_spot_clearance_m: f32 } // Configuration for rowing boats.
BoatConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>>
BoatConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
BoatConfig::from_json(text: &str) -> Result<Self, serde_json::Error>

game_player/src/boats/hold.rs
pub struct HoldConfig { slots: usize, max_weight: f32, reach_m: f32, hold_seconds: f32 } // Size of the motor boat's hold, how far away it opens, and the hold-E time (R61-13).
HoldConfig::from_motor_json(text: &str) -> Result<HoldConfig, String> // Reads the hold keys from the text of `data/motor_boat.json`.
pub fn can_open_hold(distance_m: f32, reach_m: f32, riding: bool) -> bool // The hold opens when the player is close enough and is not riding (no opening while at the wheel).
pub fn empty_hold_config() -> HoldConfig // A hold without items (the boat hold is only for a repaired motor boat, so the caller checks that).

game_player/src/boats/hull_lid.rs
pub struct HullShape { station_spacing_m: f32, waterline_half_beam_m: Vec<f32>, lid_above_water_m: f32 }
HullShape::from_repo() -> Result<Self, Box<dyn std::error::Error>> // Reads `data/boat_hull.json`.
HullShape::station_along(&self, i: usize) -> f32 // Along-boat position of station `i`, from the stern tip.
HullShape::half_beam_at(&self, along: f32) -> f32 // Half beam at the water line at `along` (linear between stations, 0 beyond the tips).
HullShape::lid_outline(&self) -> Vec<Vec2> // The lid outline: a convex loop from the stern to the bow on starboard and back on port, at the

game_player/src/boats/kind.rs
pub const MOTOR_BOAT_ID: &str // The id of the one motor boat in `BoatWorld.boats`.
pub const RIVER_BOAT_ID: &str // The id of the one free rowing boat on the river stretch (R50-08).
pub enum BoatKind { Rowing, Motor } // Rowing boats (the lake's and the river's) or the motor boat.
BoatKind::of(id: &str) -> Self // The kind of the boat with this id. Only the motor boat id is `Motor`.
pub fn is_river(id: &str) -> bool // True for the river boat's id (a rowing boat on the river, not on the lake).

game_player/src/boats/mod.rs
pub mod camera
pub mod config
pub mod hold
pub mod hull_lid
pub mod kind
pub mod motion
pub mod motor_config
pub mod motor_damage
pub mod motor_motion
pub mod motor_noise
pub mod motor_repair
pub mod motor_state
pub mod river_config
pub mod river_motion
pub mod save
pub mod seat
pub mod weapon_rule

game_player/src/boats/motion.rs
pub struct Boat { id: String, pos: Vec2, yaw: f32, speed: f32 } // One rowing boat. `pos` is on the XZ plane.
Boat::forward(&self) -> Vec2 // Forward direction on XZ (AGENTS rule 7: yaw forward = (-sin yaw, -cos yaw)).
pub struct BoatControls { row: f32, turn: f32 } // Player rowing input, each -1..1. `row` +1 rows forward, -1 backs up.
pub enum StepEvent { Moved, BlockedShore, BlockedDock } // What one step did, for the game loop.
pub fn float_y(lake: &LakeLayout) -> f32 // Height of the boat model origin: the hull centre sits on the waterline (R49-03), so this is the
pub fn dock_spot_side_m(lake: &LakeLayout, cfg: &BoatConfig) -> f32 // Distance from the dock centre line to a boat spot beside the dock: just outside the block zone.
pub fn hull_hits_dock(lake: &LakeLayout, p: Vec2, cfg: &BoatConfig) -> bool // True when the hull centred on `p` overlaps a dock footprint.
pub fn step(boat: &mut Boat, controls: BoatControls, dt: f32, lake: &LakeLayout, cfg: &BoatConfig,) -> StepEvent // Advances the boat by `dt` seconds. Each axis is tested on its own, so a

game_player/src/boats/motor_config.rs
pub struct RepairItem { item: String, health: f32 } // One repair item and the health it restores.
pub struct MotorConfig { top_speed_mps: f32, accel_mps2: f32, brake_mps2: f32, coast_decel_mps2: f32, reverse_speed_mps: f32, turn_rate_slow_deg_per_sec: f32, turn_rate_fast_deg_per_sec: f32, paddle_speed_mps: f32, tank_litres: f32, start_fuel_litres: f32, fuel_can_litres: f32, litres_per_metre: f32, idle_litres_per_sec: f32, max_health: f32, start_repair_health: f32, zombie_damage_per_sec: f32, bump_speed_mps: f32, bump_damage: f32, repair_start: BTreeMap<String, u32>, repair_items: Vec<RepairItem>, noise_radius_idle_m: f32, noise_radius_full_m: f32, noise_interval_sec: f32, found_radius_m: f32, model_origin_below_waterline_m: f32, seat_offset_m: [f32; 3], chase_cam_distance_m: f32, chase_cam_height_m: f32, hull: BoatConfig } // Configuration for the motor boat.
MotorConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>> // Reads `data/motor_boat.json` and the hull from `data/boats.json`.
MotorConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
MotorConfig::from_json(text: &str) -> Result<Self, serde_json::Error>

game_player/src/boats/motor_damage.rs
pub fn zombie_damage(dt: f32, cfg: &MotorConfig) -> f32 // Damage from zombies that reach the boat during `dt` seconds.
pub fn bump_damage(bump_speed: f32, cfg: &MotorConfig) -> f32 // Damage from one bump at `bump_speed` (0 when it was not hard enough).
pub fn apply_damage(state: &mut MotorState, amount: f32) // Takes `amount` off the health. Health never goes below 0 and the boat stays repaired.

game_player/src/boats/motor_motion.rs
pub struct MotorStep { moved_m: f32, blocked: Option<StepEvent>, engine_on: bool, out_of_fuel: bool, bump_speed: f32 } // What one motor step did, for the game loop.
pub fn motor_step(boat: &mut Boat, state: &mut MotorState, controls: BoatControls, dt: f32, lake: &LakeLayout, cfg: &MotorConfig,) -> MotorStep // Advances the motor boat by `dt` seconds. A wreck never moves. A repaired boat with fuel and

game_player/src/boats/motor_noise.rs
pub fn motor_noise(state: &MotorState, throttle: f32, pos: Vec3, cfg: &MotorConfig,) -> Option<(Vec3, f32)> // The noise the engine makes now, as `(position, radius)` like a car's noise. `None` when the

game_player/src/boats/motor_repair.rs
pub fn repair_cost(state: &MotorState, cfg: &MotorConfig) -> Vec<(String, u32)> // What the prompt should show. A wreck needs all of `repairStart`. A repaired but damaged boat
pub fn try_repair(state: &mut MotorState, have: &dyn Fn(&str) -> u32, cfg: &MotorConfig,) -> Option<Vec<(String, u32)>> // Repairs the boat if the bag (`have` gives the count of an item) holds what is needed.

game_player/src/boats/motor_state.rs
pub struct MotorState { repaired: bool, health: f32, fuel: f32, found: bool } // Motor boat state. The default value is a wreck (not repaired, no fuel, not found).
MotorState::wreck() -> Self // A new wreck: not repaired, no health, no fuel, not found.
MotorState::is_wrecked(&self) -> bool
MotorState::engine_broken(&self) -> bool // Repaired but out of health: it can only be paddled.
MotorState::has_fuel(&self) -> bool
MotorState::engine_running(&self) -> bool // True when the engine can run: repaired, healthy and with fuel.
MotorState::add_fuel(&mut self, litres: f32, cfg: &MotorConfig) -> f32 // Adds fuel up to the tank size. Returns the litres actually added.
MotorState::burn(&mut self, litres: f32) // Uses fuel, never below 0.

game_player/src/boats/river_config.rs
pub struct RiverBoatConfig { river_name: String, start_m: f32, length_m: f32, spawn_near_start_m: f32, min_depth_m: f32, min_width_m: f32, moor_gap_m: f32, moor_room_m: f32, moor_search_m: f32, exit_dry_within_m: f32, exit_side_step_m: f32 } // The one free rowing boat on a river stretch.
RiverBoatConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>>
RiverBoatConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
RiverBoatConfig::end_m(&self) -> f32 // End of the stretch (arc length, m).

game_player/src/boats/river_motion.rs
pub fn river_hull_fits(pos: Vec2, yaw: f32, water: &dyn Fn(Vec2) -> Option<f32>, in_stretch: &dyn Fn(Vec2) -> bool, cfg: &BoatConfig,) -> bool // True when the whole hull (centre, four corners) stands on river water inside the stretch.
pub fn river_step(boat: &mut Boat, controls: BoatControls, dt: f32, water: &dyn Fn(Vec2) -> Option<f32>, in_stretch: &dyn Fn(Vec2) -> bool, cfg: &BoatConfig,) -> StepEvent // Moves the river boat one step. Each axis is tested on its own, so a boat blocked on one side keeps

game_player/src/boats/save.rs
pub struct BoatRecord { id: String, x: f32, z: f32, yaw: f32, repaired: Option<bool>, fuel: Option<f32>, health: Option<f32>, found: Option<bool> } // One saved boat. Height is not saved (it comes from `float_y`). The motor fields are only
pub struct BoatSave { boats: Vec<BoatRecord> } // The `systems.extra["boats"]` value.
pub fn restore(save: Option<&Value>, lake: &LakeLayout, cfg: &BoatConfig) -> Vec<Boat> // Boats from a save value (rowing and motor, in saved order). `None` (old save) or a bad value
pub fn restore_motor(save: Option<&Value>) -> Option<MotorState> // The motor state from a save value. `None` when the save has no motor record.
pub fn motor_from_record(record: &BoatRecord) -> MotorState // The motor state of a record. Missing fields make a wreck (not repaired, no fuel or health).
pub fn motor_record(state: &MotorState, boat: &Boat) -> BoatRecord // The save record of the motor boat.
pub fn to_json(boats: &[Boat]) -> Value // The save value for the current boats (rowing only; no motor state).
pub fn to_json_with_motor(boats: &[Boat], motor: &MotorState) -> Value // The save value for the current boats, with the motor state written for the motor boat.

game_player/src/boats/seat.rs
pub enum GetOutSpot { Dock, Dry, Water } // Where the player stands after getting out of the boat.
pub fn distance_to_hull(boat: &Boat, p: Vec2, cfg: &BoatConfig) -> f32 // Distance from `p` to the nearest point of the hull rectangle (XZ).
pub fn can_get_in(boat: &Boat, player_xz: Vec2, zone_at_player: LakeZone, on_dock: bool, cfg: &BoatConfig,) -> bool // True when the player may climb in: close enough, and not in deep water
pub fn get_out_spot(boat: &Boat, lake: &LakeLayout, cfg: &BoatConfig) -> GetOutSpot // Chooses where the player lands when getting out.
pub fn dock_spots(lake: &LakeLayout, cfg: &BoatConfig) -> Vec<Boat> // One boat per dock, tied just outside the dock block zone beside the dock end, bow toward land.

game_player/src/boats/weapon_rule.rs
pub fn weapon_allowed_in_boat(two_handed: bool) -> bool // True when the weapon may be used while rowing. Only the `twoHanded` flag decides.

game_player/src/carts/config.rs
pub struct CartConfig { hand_pull_distance_m: f32, hand_max_speed_mps: f32, hand_walk_mul: f32, hand_grip_forward_m: f32, hand_grip_half_width_m: f32, hand_grip_height_m: f32, hand_slots: usize, hand_max_weight: f32, trailer_hitch_gap_m: f32, trailer_max_speed_mps: f32, trailer_yaw_lerp: f32, trailer_slots: usize, trailer_max_weight: f32, interact_range_m: f32, hitch_range_m: f32, hand_model: String, trailer_model: String, hand_id: String, trailer_id: String } // Everything from `data/carts.json`: how the hand cart and the car trailer follow,
CartConfig::from_repo() -> Result<Self, String> // Loads `data/carts.json` from the repository root.
CartConfig::load(path: &Path) -> Result<Self, String> // Reads a carts JSON file at `path`.
CartConfig::from_json(raw: &str) -> Result<Self, String> // Parses cart configuration from JSON text.

game_player/src/carts/follow.rs
pub struct FollowPose { pos: Vec2, yaw: f32 } // Where a cart is and which way it faces after one frame.
pub fn yaw_forward(yaw: f32) -> Vec2 // Forward direction of a yaw on the ground plane (AGENTS rule 5: `(-sin, -cos)`).
pub fn yaw_of(dir: Vec2) -> f32 // The yaw that faces `dir` (the inverse of [`yaw_forward`]).
pub fn wrap_pi(a: f32) -> f32 // Wraps an angle into `(-PI, PI]`, so a turn takes the short way around.
pub fn lerp_angle(from: f32, to: f32, rate: f32, dt: f32) -> f32 // Eases `from` toward `to` along the shortest arc, `rate` per second.
pub fn pull_pose(prev: Vec2, prev_yaw: f32, player: Vec2, player_yaw: f32, cfg: &CartConfig, dt: f32,) -> FollowPose // One frame of the hand cart, pulled like a tow bar (Issue 014): the middle of the two grips is
pub fn hand_grip_points(pos: Vec2, ground_y: f32, yaw: f32, cfg: &CartConfig) -> [Vec3 // World positions `[left, right]` of the hand cart's two grips (left/right as seen from behind
pub fn hitch_pose(prev: Vec2, prev_yaw: f32, car_rear: Vec2, car_yaw: f32, cfg: &CartConfig, dt: f32,) -> FollowPose // One frame of the trailer: it sits `trailerHitchGapM` behind the car's rear point and its yaw

game_player/src/carts/mod.rs

game_player/src/carts/save.rs
pub const CARTS_SAVE_ID: &str // The key in `systems.extra`.
pub fn to_save(carts: &Carts) -> Value // The save value for both carts (`{"carts": [...]}`).
pub fn apply_save(carts: &mut Carts, value: &Value) // Reads a saved value back into the spawned carts, by id. Missing fields keep the spawn value,

game_player/src/carts/state.rs
pub enum CartKind { Hand, Trailer } // What kind of cart this is.
CartKind::save_name(self) -> &'static str // The short name used in save records.
pub struct Cart { id: String, kind: CartKind, pos: Vec2, y: f32, yaw: f32, inventory: Inventory, grabbed: bool, hitched_car: Option<String> } // One cart in the world: where it is, how it faces, what it carries and what pulls it.
Cart::new(id: impl Into<String>, kind: CartKind, cfg: &CartConfig, pos: Vec2, y: f32, yaw: f32,) -> Self // A cart with an empty storage of its kind's size.
Cart::with_inventory(id: impl Into<String>, kind: CartKind, inventory: Inventory, pos: Vec2, y: f32, yaw: f32,) -> Self // A cart around a storage that is already filled (save loading and tests).
Cart::model<'a>(&self, cfg: &'a CartConfig) -> &'a str // The pack model name this cart draws.
Cart::storage_title(&self) -> &'static str // The heading the owner sees in the storage screen.
pub struct Carts { carts: Vec<Cart> } // The cart collection: exactly one hand cart and one trailer in a normal world.
Carts::spawn(cfg: &CartConfig, at: Vec2, ground_y: f32) -> Self // Spawns the one hand cart and the one trailer beside `at`.
Carts::all(&self) -> &[Cart]
Carts::all_mut(&mut self) -> &mut [Cart]
Carts::get(&self, id: &str) -> Option<&Cart>
Carts::get_mut(&mut self, id: &str) -> Option<&mut Cart>
Carts::hand(&self) -> Option<&Cart>
Carts::hand_mut(&mut self) -> Option<&mut Cart>
Carts::trailer(&self) -> Option<&Cart>
Carts::trailer_mut(&mut self) -> Option<&mut Cart>
Carts::nearest(&self, p: Vec2, range: f32) -> Option<&Cart> // The nearest cart to `p` inside `range` (flat distance).
Carts::hand_grabbed(&self) -> bool // True when a hand cart is being pulled (walk slowdown and no sprint).

game_player/src/clothing/armor.rs
ClothingState::bite_armor(&self, cfg: &ClothingConfig) -> f32 // Summed bite armor, capped (0..1).
ClothingState::slash_armor(&self, cfg: &ClothingConfig) -> f32 // Summed slash armor, capped (0..1).
ClothingState::wound_chance_mul(&self, cfg: &ClothingConfig) -> f32 // Multiplier for the bleed and infection chance of a zombie bite:

game_player/src/clothing/config.rs
pub struct ClothingWetnessConfig { rain_soak_per_sec: f32, swim_soak_per_sec: f32, dry_per_sec: f32, dry_near_fire_per_sec: f32, wet_warmth_loss: f32, inner_layer_soak_mul: f32 } // How wet clothing gets and how fast it dries.
pub struct ClothingItemDef { slot: ClothingSlot, warmth: f32, waterproof: f32, bite_armor: f32, slash_armor: f32, carry_kg: f32, quick_slots: usize } // One wearable item's clothing numbers.
pub struct ClothingConfig { max_warmth: f32, max_bite_armor: f32, max_slash_armor: f32, min_wound_chance_mul: f32, wetness: ClothingWetnessConfig, items: BTreeMap<String, ClothingItemDef> } // Everything from `data/clothing.json`.
ClothingConfig::from_repo() -> Result<Self, String> // Loads `data/clothing.json` from the repository root.
ClothingConfig::load(path: &Path) -> Result<Self, String> // Reads a clothing JSON file at `path`.
ClothingConfig::from_json(raw: &str) -> Result<Self, String> // Parses clothing configuration from JSON text.
ClothingConfig::item(&self, item_id: &str) -> Option<&ClothingItemDef> // The clothing stats of an item id, if it is wearable.
ClothingConfig::is_clothing(&self, item_id: &str) -> bool // True when the item id can be worn.

game_player/src/clothing/mod.rs
pub const SAVE_ID: &str // Save key of the clothing state (`systems.extra`).

game_player/src/clothing/save.rs
ClothingState::to_save(&self) -> Value // `{ "worn": { "head": "cloth_cap" }, "wet": { "head": 0.4 } }`.
ClothingState::from_save(&mut self, value: &Value) // Restores the state. A missing or damaged value clears it (old saves have no key).

game_player/src/clothing/slots.rs
pub enum ClothingSlot { Head, Torso, Jacket, Legs, Boots, Gloves, Face } // One layer clothing can be worn on. The ids are the keys used by
ClothingSlot::index(self) -> usize // Position in the state arrays (0..COUNT).
ClothingSlot::id(self) -> &'static str // The data and save id, such as `"head"`.
ClothingSlot::name(self) -> &'static str // The short label the bag screen shows.
ClothingSlot::from_id(id: &str) -> Option<Self> // Parses a slot id; `None` for an unknown one.

game_player/src/clothing/state.rs
pub enum EquipOutcome { Equipped, NotClothing, NoItem, NoRoom } // What happened when a bag item was put on.
pub struct ClothingState { worn: [Option<String>; ClothingSlot::COUNT], wet: [f32; ClothingSlot::COUNT] } // The seven worn layers and their wetness (0 dry .. 1 soaked).
ClothingState::new() -> Self // Nothing worn, everything dry.
ClothingState::worn(&self, slot: ClothingSlot) -> Option<&str> // The item id worn on one layer.
ClothingState::wetness(&self, slot: ClothingSlot) -> f32 // Wetness of one layer (0..1).
ClothingState::worn_count(&self) -> usize // How many layers are worn.
ClothingState::equip(&mut self, slot: ClothingSlot, item_id: &str) -> Option<String> // Puts an item on a layer and returns what was there before. Wetness stays on
ClothingState::unequip(&mut self, slot: ClothingSlot) -> Option<String> // Takes a layer off (and dries it). Returns the item id.
ClothingState::is_worn(&self, item_id: &str) -> bool // True when the item id is worn on any layer.
ClothingState::equip_from_bag(&mut self, bag_slot: usize, inventory: &mut Inventory, cfg: &ClothingConfig,) -> EquipOutcome // Puts one item from a bag slot on. The item leaves the bag; the replaced item goes back in.
ClothingState::unequip_to_bag(&mut self, slot: ClothingSlot, inventory: &mut Inventory) -> Option<String> // Takes a layer off into the bag. Returns the item id, or None when the layer was

game_player/src/clothing/warmth.rs
ClothingState::warmth_points(&self, cfg: &ClothingConfig) -> f32 // Total warmth points of the worn layers, wetness taken off.
ClothingState::warmth_insulation(&self, cfg: &ClothingConfig) -> f32 // Warmth as 0..1 insulation for the body temperature model (`maxWarmth` = 1.0).

game_player/src/clothing/wetness.rs
ClothingState::step_wetness(&mut self, cfg: &ClothingConfig, dt: f32, rain: f32, swimming: bool, near_fire: bool,) // Advances wetness by `dt` seconds. `rain` is 0 (dry) .. 1 (pouring);
ClothingState::wettest(&self) -> f32 // The wettest layer (0..1), for a HUD or a test.

game_player/src/death_anim.rs
pub enum DeathCause { Zombie, Drowned, Other } // Cause of player death used to pick a death animation clip.
DeathCause::as_key(self) -> &'static str // Key used to look up cause-specific clips in `data/death_anim.json`.
pub struct DeathClipSpec { clip: String, speed: f32 } // Clip name and playback speed for one death animation entry.
pub struct ZombieDeathClips { front: DeathClipSpec, back: DeathClipSpec, left: DeathClipSpec, right: DeathClipSpec } // Directional death clips when killed by a zombie.
pub struct DeathAnimConfig { version: u32, default: DeathClipSpec, causes: BTreeMap<String, DeathClipSpec>, zombie_by_side: ZombieDeathClips } // Configuration loaded from `data/death_anim.json`.
pub struct DeathChoice<'a> { clip: &'a str, speed: f32 } // Selected death animation clip and playback speed.
DeathAnimConfig::from_json(s: &str) -> Result<Self, String> // Parses a death animation configuration from a JSON string.
DeathAnimConfig::from_repo() -> Result<Self, String> // Loads `data/death_anim.json` from the repository root.
DeathAnimConfig::pick(&self, cause: DeathCause, player_pos: Vec3, player_yaw: f32, attacker: Option<Vec3>,) -> DeathChoice<'_> // Selects the death clip and speed for `cause` and optional zombie attacker position.
DeathAnimConfig::pick_cause_key(&self, cause_key: &str) -> DeathChoice<'_> // Selects a clip by raw cause key (falls back to `default` when unknown).

game_player/src/downed.rs
pub const BANDAGE_ITEM: &str // Backpack item ID consumed when self-reviving (`data/items.json`).
pub struct DownedConfig { bleed_out_seconds: f32, bite_seconds: f32, teammate_range: f32, revive_seconds: f32, self_revive_seconds: f32, revive_health: f32, crawl_speed_mul: f32, re_down_window_seconds: f32 } // Tuning parameters loaded from `data/downed.json`.
DownedConfig::from_json(s: &str) -> Result<Self, String> // Parses a downed configuration from a JSON string.
DownedConfig::load(path: &Path) -> Result<Self, String> // Loads a downed configuration from disk.
DownedConfig::from_repo() -> Result<Self, String> // Loads `data/downed.json` from the repository root.
pub enum ReviveBy { None, Teammate, SelfBandage } // Who is currently reviving the downed player.
pub enum DownedPhase { Up, Down, Dead } // Current state of the downed state machine.
pub enum DownedEvent { None, Revived, BledOut, BandageUsed } // One-frame outcome emitted by `Downed::tick`.
DownedEvent::is_revived(self) -> bool // True when the player stood back up this frame (`Revived` or `BandageUsed`).
pub struct Downed { config: DownedConfig, phase: DownedPhase, last_revived_at: Option<f64>, downed_at: Option<f64>, down_elapsed: f64 } // Knocked-down state machine tracking bleed-out, revives, and the re-down instant-death window.
Downed::new(config: DownedConfig) -> Self // Creates a new `Up` state machine using `config`.
Downed::on_lethal_hit(&mut self, now: f64) -> DownedPhase // Routes a lethal hit at world time `now` (seconds).
Downed::bite(&mut self) // Applies one zombie bite while downed, shortening the bleed-out timer by `bite_seconds`.
Downed::tick(&mut self, dt: f32, reviving_teammate_in_range: bool, self_revive_held: bool, has_bandage: bool,) -> DownedEvent // Advances bleed-out and revive progress for one frame (`dt` seconds).
Downed::phase(&self) -> DownedPhase // Current state machine phase.
Downed::is_up(&self) -> bool // True while standing/normal (`DownedPhase::Up`).
Downed::is_down(&self) -> bool // True while knocked down (`DownedPhase::Down { .. }`).
Downed::is_dead(&self) -> bool // True after bleeding out or instant re-down death (`DownedPhase::Dead`).
Downed::bleed_remaining(&self) -> f32 // Seconds left until bleed-out when downed, or `0.0` otherwise.
Downed::revive_progress(&self) -> f32 // Current revive progress in seconds when downed, or `0.0` otherwise.
Downed::revive_fraction(&self) -> f32 // Normalized `[0.0, 1.0]` revive completion fraction for the active reviver.
Downed::revive_by(&self) -> ReviveBy // Who is currently reviving the player (`ReviveBy::None` when not downed or not reviving).
Downed::config(&self) -> &DownedConfig // Active tuning configuration.
Downed::reset(&mut self) // Resets back to `Up` and clears re-down history (e.g. on respawn at camp).

game_player/src/fatigue/config.rs
pub struct FatigueConfig { per_game_hour: f32, per_sprint_sec: f32, per_melee_swing: f32, per_mine_hit: f32, regen_from: f32, regen_min_mul: f32, screen_edge_from: f32, pass_out_hours: f32, ground_rest_left: f32, wake_message: String } // Tuning for the fatigue bar. Every value comes from the data file.
FatigueConfig::from_repo() -> Result<Self, String> // Reads `data/fatigue.json`; a missing or broken file gives the defaults.

game_player/src/fatigue/mod.rs
pub mod config
pub mod state

game_player/src/fatigue/state.rs
pub struct FatigueState { value: f32, pass_out_hours: Option<f32> } // Fatigue value and the pending pass-out.
FatigueState::new() -> Self
FatigueState::value(&self) -> f32 // Current fatigue 0..=100.
FatigueState::tick(&mut self, cfg: &FatigueConfig, dt: f32, game_hours: f32, sprinting: bool) -> bool // Adds awake time (game hours) and sprint time (real seconds). Returns true when the
FatigueState::add_work(&mut self, cfg: &FatigueConfig, amount: f32) -> bool // Adds the fatigue of one piece of work (a melee swing or a mine hit). Returns true when
FatigueState::take_pass_out(&mut self) -> Option<f32> // Takes the game hours lost to a pass-out, if one happened.
FatigueState::regen_multiplier(&self, cfg: &FatigueConfig) -> f32 // Stamina regen multiplier: 1.0 below `regen_from`, down to `regen_min_mul` at 100.
FatigueState::edge_strength(&self, cfg: &FatigueConfig) -> f32 // Screen-edge darkening 0..=1: starts at `screen_edge_from`, full at 100.
FatigueState::rest(&mut self, cfg: &FatigueConfig, in_bed: bool) // Sleep in a bed clears fatigue; on the ground half of it is left after resting.
FatigueState::to_save(&self) -> serde_json::Value // Save value (`fatigue` key).
FatigueState::from_save(&mut self, v: Option<&serde_json::Value>) // Restores the value; a missing or broken value starts at 0.

game_player/src/fishing/config.rs
pub struct FishingConfig { max_water_distance: f32, cast_wait_min: f32, cast_wait_max: f32, bite_duration: f32, sweet_spot_min: f32, sweet_spot_max: f32, result_seconds: f32 } // Configuration data for fishing mechanics.
FishingConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>>
FishingConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
FishingConfig::from_json(text: &str) -> Result<Self, serde_json::Error>

game_player/src/fishing/mod.rs
pub mod config
pub mod session
pub mod state
pub fn can_fish_at(player_pos: Vec3, player_yaw: f32, lake: &LakeLayout, max_dist: f32,) -> bool // Checks whether the player can fish at the given location (not swimming in deep water,

game_player/src/fishing/session.rs
pub struct FishingInput { has_rod: bool, can_fish_here: bool, click: bool, hurt: bool, random_01: f32 } // Per-frame player and environment input fed into [`FishingSession::tick`].
pub enum FishingEvent { Cast, Bite, Caught, Escaped, Cancelled } // Discrete gameplay events emitted by [`FishingSession::tick`].
pub struct FishingSession { cfg: FishingConfig, machine: FishingMachine, ready_to_cast: bool } // Stateful fishing controller that handles casting, timing, cancelling, and click ownership.
FishingSession::new(cfg: FishingConfig) -> Self
FishingSession::tick(&mut self, input: &FishingInput, dt: f32) -> Option<FishingEvent> // Advances the fishing session by `dt` seconds and returns any transition event.
FishingSession::machine(&self) -> &FishingMachine
FishingSession::wants_click(&self) -> bool // Returns `true` while clicks belong to fishing so they do not swing a weapon.

game_player/src/fishing/state.rs
pub enum FishingPhase { Idle, Waiting, Bite, Caught, Escaped } // Current phase of the fishing cycle.
pub struct FishingMachine { phase: FishingPhase, wait_timer: f32, wait_duration: f32, bite_timer: f32, bite_duration: f32, sweet_spot_min: f32, sweet_spot_max: f32, result_timer: f32, result_duration: f32 } // State machine driving the fishing loop.
FishingMachine::new(cfg: &FishingConfig) -> Self
FishingMachine::start_cast(&mut self, wait_duration: f32) -> bool // Starts casting if idle.
FishingMachine::progress(&self) -> f32 // Progress through the bite window in [0.0, 1.0].
FishingMachine::result_progress(&self) -> f32 // Progress through the result display window in [0.0, 1.0].
FishingMachine::is_in_sweet_spot(&self) -> bool // Whether the bite progress needle is currently inside the sweet spot.
FishingMachine::pull_rod(&mut self) -> bool // Pulls the rod (attack press). Returns true if a fish was caught.
FishingMachine::reset(&mut self) // Cancels or resets fishing back to Idle.
FishingMachine::update(&mut self, dt: f32) -> Option<FishingPhase> // Updates fishing timers. Returns Some(FishingPhase) on transitions into Bite or Escaped.

game_player/src/fp_motion.rs
pub struct FpMotionConfig { look_stiffness: f32, look_damping: f32, look_lag_scale: f32, max_look_lag: f32, snap_angle: f32, look_tilt_per_lag: f32, look_rot_per_lag: f32, sprint_offset: [f32; 3], sprint_rot_deg: [f32; 3], sprint_bob_multiplier: f32, sprint_bob_amp: [f32; 2], sprint_bob_speed: f32, crouch_offset: [f32; 3], crouch_rot_deg: [f32; 3], air_rise_offset: f32, air_fall_offset: f32, air_ref_speed: f32, air_blend_rate: f32, landing_dip_per_mps: f32, landing_max_dip: f32, landing_stiffness: f32, landing_damping: f32, landing_pitch_per_m: f32, reload_offset: [f32; 3], reload_rot_deg: [f32; 3], reload_blend_rate: f32, switch_drop_distance: f32, switch_raise_time: f32, switch_pitch_deg: f32, breath_amplitude: [f32; 2], breath_period: f32, breath_tired_multiplier: f32, pose_blend_rate: f32, max_offset: [f32; 3] }
FpMotionConfig::from_json(text: &str) -> Result<Self, serde_json::Error>
FpMotionConfig::from_repo() -> Option<Self>
pub struct FpMotionInput { yaw: f32, pitch: f32, horizontal_speed: f32, vertical_velocity: f32, on_floor: bool, sprinting: bool, crouching: bool, reloading: bool, weapon_key: u64, stamina_frac: f32 }
pub struct FpMotion { initialized: bool, last_yaw: f32, last_pitch: f32, last_weapon_key: u64, was_on_floor: bool, last_air_vy: f32, look_pos: Vec2, look_vel: Vec2, sprint_blend: f32, sprint_bob_phase: f32, sprint_speed_blend: f32, crouch_blend: f32, reload_blend: f32, air_y: f32, landing_pos: f32, landing_vel: f32, switch_drop: f32, breath_phase: f32, cached_offset: Vec3, cached_rot_deg: Vec3 }
FpMotion::update(&mut self, dt: f32, input: &FpMotionInput, cfg: &FpMotionConfig)
FpMotion::offset(&self) -> Vec3 // Camera-space offset (+X right, +Y up, +Z toward the camera), metres.
FpMotion::rot_deg(&self) -> Vec3 // Extra rotation in degrees (x pitch, y yaw, z roll), added to the hold rotation.

game_player/src/gun_feel.rs
pub struct GunFeelDefaults { recover_deg_per_sec: f32, fp_back: f32, fp_tilt_deg: f32, flash_light: f32, aim_mul: f32, kick_yaw_deg: f32, fp_recover_sec: f32, flash_duration_sec: f32 } // Shared defaults from `data/gun_feel.json`.
pub struct GunFeelDef { kick_deg: f32, kick_yaw_deg: f32, recover_deg_per_sec: f32, climb: bool, max_climb_deg: f32, aim_mul: f32, fp_back: f32, fp_tilt_deg: f32, fp_recover_sec: f32, flash_light: f32, flash_duration_sec: f32, no_flash: bool } // Resolved gun-feel stats for one weapon id.
pub enum GunFeelLoadError { Io, Parse } // Error returned when loading `data/gun_feel.json`.
pub struct GunFeelConfig { defaults: GunFeelDefaults, weapons: BTreeMap<String, GunFeelDef> } // Per-weapon gun-feel definitions loaded from `data/gun_feel.json`.
GunFeelConfig::load() -> Result<Self, GunFeelLoadError> // Loads `data/gun_feel.json` via `paths::repo_path`.
GunFeelConfig::load_from_path(path: &Path) -> Result<Self, GunFeelLoadError> // Loads gun-feel config from an explicit file path.
GunFeelConfig::from_json(text: &str) -> Result<Self, serde_json::Error> // Parses gun-feel config from JSON text.
GunFeelConfig::get(&self, weapon_id: &str) -> Option<&GunFeelDef> // Returns the gun-feel definition for `weapon_id`, if configured.
pub struct GunFeelState { pitch_deg: f32, yaw_deg: f32, climb_deg: f32, fp_back: f32, fp_tilt_deg: f32, rng_state: u64, kick_vel: [f32; 3] } // Live recoil/kick state updated each shot and recovered each frame.
GunFeelState::on_shot(&mut self, def: &GunFeelDef, aiming: bool) // Applies one shot's view kick, optional climb, and first-person weapon kick.
GunFeelState::on_shot_scaled(&mut self, def: &GunFeelDef, aiming: bool, kick_mult: f32) // Applies one shot's view kick, optional climb, and first-person weapon kick scaled by `kick_mult`.
GunFeelState::update(&mut self, dt: f32, def: Option<&GunFeelDef>) // Springs the first-person kick back over ~`fp_recover_sec` (the view kick is recovered by
GunFeelState::view_kick_deg(&self) -> (f32, f32) // Current camera kick in degrees: `(pitch_deg, yaw_deg)`.
GunFeelState::fp_kick(&self) -> (f32, f32) // Current first-person weapon kick: `(back_metres, tilt_deg)`.

game_player/src/gun_spring.rs
GunFeelState::step_kick_spring(&mut self, dt: f32, cfg: &SpringConfig) // Moves the view kick back toward level by `dt` seconds using the recoil spring.

game_player/src/guns.rs
pub struct ReloadDone { rounds_taken: u32 } // A reload finished: the magazine took `rounds_taken` rounds. The caller removes that many from the bag.
pub struct Gun { rounds: u32, cooldown: f32, reload: Option<Reload> } // One held gun. The caller keeps one per weapon id so magazines survive switching weapons (as in C#).
Gun::new(rounds: u32) -> Self // A gun with this many rounds in the magazine, ready to fire.
Gun::rounds(&self) -> u32
Gun::is_empty(&self) -> bool // True when the magazine is empty. The caller may then start a reload (C# does this on a dry fire).
Gun::is_reloading(&self) -> bool
Gun::try_fire(&mut self, def: &WeaponDef, pressed: bool, held: bool) -> bool // Fires one round if the trigger asks for it. Returns false when the gun is cooling down,
Gun::start_reload(&mut self, def: &WeaponDef, ammo_in_bag: u32) -> bool // Starts a reload from the bag's ammo. Fails if already reloading, the magazine is full, or the bag
Gun::cancel_reload(&mut self) // Ends a reload early without moving any ammo (used when the player switches weapon).
Gun::update(&mut self, dt: f32) -> Option<ReloadDone> // Advances the cooldown and any reload by `dt` seconds. Returns the reload when it finishes.

game_player/src/handcar/config.rs
pub struct UpgradeConfig { armored_cost: u32, turret_cost: u32, cargo_cost: u32, cargo_extra_slots: usize, turret_range_m: f32, turret_cooldown_s: f32, turret_damage: f32 } // Prices and slots of the three train car upgrades.
pub struct HandcarConfig { max_speed_mps: f32, pump_gain_mps: f32, pump_stamina_cost: f32, stamina_max: f32, stamina_regen_per_s: f32, tired_gain_mul: f32, coast_decel_mps2: f32, station_stop_seconds: f32, train_gap_m: f32, board_radius_m: f32, upgrades: UpgradeConfig } // Pump speed, stamina, stop and boarding numbers for the handcar.
HandcarConfig::load() -> Result<Self, String> // Loads `data/handcar.json` from the repo.
HandcarConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads from an explicit file.
HandcarConfig::from_json(json: &str) -> Result<Self, String> // Parses from JSON text.
HandcarConfig::embedded() -> Self // The handcar JSON shipped with the game.

game_player/src/handcar/mod.rs

game_player/src/handcar/save.rs
pub const KEY: &str // The key in `systems.extra`.
pub fn to_value(state: &HandcarState, ups: &CarUpgrades) -> Value // The saved shape: where the handcar is, its stamina and the bought upgrades. A rider is not saved.
pub fn from_value(v: Option<&Value>, cfg: &HandcarConfig) -> (HandcarState, CarUpgrades) // Reads the saved handcar and upgrades. A missing or broken value gives a fresh handcar at 0.

game_player/src/handcar/state.rs
pub enum HandcarEvent { Stopped, Departed, Blocked } // Something the frame wiring must act on.
pub struct HandcarState { s: f32, speed: f32, dir: f32, stamina: f32, dwell: Option<(usize, f32)>, rider: bool } // The handcar's place and motion along the loop.
HandcarState::new(s: f32, cfg: &HandcarConfig) -> Self // A parked handcar at distance `s`, with full stamina.
HandcarState::step(&mut self, dt: f32, presses: u32, dir: f32, line: &RailLine, cfg: &HandcarConfig, train_s: Option<f32>,) -> Vec<HandcarEvent> // One frame. `presses` is how many pump presses happened this frame and `dir` the way
HandcarState::position(&self, line: &RailLine) -> TrackPoint // The track point under the handcar (yaw flips when it rolls backward).
HandcarState::board(&mut self, player_xz: Vec2, line: &RailLine, cfg: &HandcarConfig) -> bool // The player gets on when within `board_radius_m` of the handcar. False if already riding.
HandcarState::dismount(&mut self) // The player gets off.

game_player/src/handcar/upgrades.rs
pub enum CarUpgrade { Armored, Turret, Cargo } // The three upgrades a train car can get.
pub struct CarUpgrades { armored: bool, turret: bool, cargo: bool } // Which upgrades the train owns.
CarUpgrades::owns(&self, up: CarUpgrade) -> bool // True when the upgrade is already bought.
CarUpgrades::cost(up: CarUpgrade, cfg: &UpgradeConfig) -> u32 // The price of one upgrade.
CarUpgrades::buy(&mut self, up: CarUpgrade, funds: &mut u32, cfg: &UpgradeConfig) -> bool // Buys `up` from `funds`. False when it is already owned or the funds are short.
CarUpgrades::blocks_zombie_boarding(&self) -> bool // Zombies cannot board an armored train.
CarUpgrades::extra_storage_slots(&self, cfg: &UpgradeConfig) -> usize // Extra storage slots from the cargo car.
pub fn turret_target(zombies: &[Vec2], car: Vec2, cfg: &UpgradeConfig) -> Option<usize> // The nearest zombie inside the turret's range of the car, as an index into `zombies`.

game_player/src/heavy_carry.rs
pub struct HeavyCarryConfig { speed_mul: f32 } // Walking speed while carrying a heavy item (`data/carry.json`, key `heavySpeedMul`).
HeavyCarryConfig::from_json(text: &str) -> Result<HeavyCarryConfig, String> // Parses the text of `data/carry.json`. Other keys (such as `_why`) are ignored.
HeavyCarryConfig::validate(&self) -> Result<(), String> // Rejects a speed multiplier outside `0.3..=1.0`.
pub fn carries_heavy(inv: &Inventory, items: &ItemRegistry) -> bool // True when any slot of the bag holds an item whose definition is `heavy`.
pub fn heavy_speed_mul(carries: bool, cfg: &HeavyCarryConfig) -> f32 // The walking speed multiplier: the config value when carrying, otherwise 1.0.

game_player/src/hit_feel.rs
pub struct HitFeelConfig { hit_pause_sec: f32, hit_pause_cooldown_sec: f32, flash_duration_sec: f32, shake_amplitude_m: f32, shake_duration_sec: f32, shake_freq_hz: f32, blood_max_marks: usize, blood_lifetime_sec: f32, blood_fade_sec: f32, blood_hit_radius_m: f32, blood_kill_radius_m: f32, blood_y_offset_m: f32 } // Tuning parameters loaded from `data/hit_feel.json`.
HitFeelConfig::from_repo() -> Result<Self, String> // Loads `data/hit_feel.json` from the repository root.
pub struct HitPause { remaining: f32, cooldown: f32 } // Non-stacking combat hit-pause timer with post-pause cooldown.
HitPause::new() -> Self // Creates an inactive hit-pause state.
HitPause::trigger(&mut self, cfg: &HitFeelConfig) // Starts a hit pause only when neither paused nor inside cooldown.
HitPause::tick(&mut self, dt: f32) -> bool // Advances pause and cooldown timers by `dt` seconds and returns whether still paused.
HitPause::is_paused(&self) -> bool // Returns `true` while the hit pause is active.
pub struct MeleeShake { timer: f32, duration: f32, amp: f32, freq_hz: f32, seed: u32 } // Short damped camera shake on player melee hits, suppressed while driving.
MeleeShake::new() -> Self // Creates an idle melee camera shake state.
MeleeShake::trigger(&mut self, cfg: &HitFeelConfig) // Starts a new melee shake and alternates the kick direction seed.
MeleeShake::clear(&mut self) // Immediately clears any active shake.
MeleeShake::update(&mut self, dt: f32, driving: bool, cfg: &HitFeelConfig) // Advances the shake timer or clears immediately when `driving` is true.
MeleeShake::offset(&self, right: Vec3, up: Vec3) -> Vec3 // Returns the world-space camera offset along `right` and `up` for the current shake.
pub struct BloodMark { pos: Vec3, normal: Vec3, yaw: f32, radius: f32, age: f32, lifetime: f32 } // One pooled ground blood splat instance.
pub struct BloodPool { marks: Vec<BloodMark>, max_marks: usize } // Fixed-capacity pool of ground blood marks that reuses the oldest entry at cap.
BloodPool::new(max_marks: usize) -> Self // Creates an empty pool capped at `max_marks` active splats.
BloodPool::spawn(&mut self, pos: Vec3, normal: Vec3, yaw: f32, radius: f32, lifetime: f32) // Spawns a blood mark, overwriting the oldest mark in place when at capacity.
BloodPool::update(&mut self, dt: f32) // Advances mark ages by `dt` seconds and drops expired marks.
BloodPool::clear(&mut self) // Removes all marks from the pool.
BloodPool::marks(&self) -> &[BloodMark] // Returns the slice of active blood marks.
BloodPool::scale_factor(mark: &BloodMark, fade_sec: f32) -> f32 // Returns `1.0` until `lifetime - fade_sec`, then shrinks linearly to `0.0`.

game_player/src/hit_react.rs
pub struct HitReactConfig { version: u32, min_gap_seconds: f32, stagger_knockback: f32, flinch_speed: f32, stagger_fade_in: f32, stagger_fade_out: f32 } // Tuning parameters for player hit reactions.
HitReactConfig::from_json(s: &str) -> Result<Self, String> // Parses a hit reaction configuration from a JSON string.
HitReactConfig::from_repo() -> Result<Self, String> // Loads `data/hit_react.json` from the repository root.
pub enum HitSide { Front, Back, Left, Right } // Relative horizontal side of the player an attack came from.
pub fn hit_side(player_pos: Vec3, player_yaw: f32, attacker_pos: Vec3) -> HitSide // Side of the player the attacker is on.
pub struct HitReaction { clip: &'static str, full_body: bool, speed: f32, fade_in: f32, fade_out: f32 } // Animation clip and playback parameters selected for a player hit.
pub struct HitInput { time: f64, player_pos: Vec3, player_yaw: f32, attacker: Option<Vec3>, knockback: Vec3 } // Per-frame hit context passed into `HitReactState::on_hit`.
pub struct HitReactState { last_flinch_time: Option<f64> } // Tracks the last flinch timestamp to throttle overlapping normal hits.
HitReactState::on_hit(&mut self, input: &HitInput, cfg: &HitReactConfig) -> Option<HitReaction> // Returns the clip to play for this hit, or `None` when inside `min_gap_seconds`

game_player/src/horse_gear/barding.rs
pub struct BardingConfig { item: String, label: String, damage_taken_mul: f32, craft_cost_items: Vec<String> } // Barding numbers (`data/horse_gear.json` `barding`).
BardingConfig::from_json(text: &str) -> Result<Self, String> // Parses the `barding` block text (a whole `horse_gear.json` file).
BardingConfig::from_repo() -> Result<Self, String> // Loads `data/horse_gear.json` via `paths::repo_path`.
BardingConfig::damage_taken(&self, damage: f32, barded: bool) -> f32 // Damage the horse takes after barding. Unbarded horses take the full hit.

game_player/src/horse_gear/breeds.rs
pub enum Breed { Draft, Courser, Mustang } // The three breeds. The order of `Breed::ALL` matches `data/horse_gear.json` `order`.
Breed::key(self) -> &'static str // The key used in `data/horse_gear.json`.
Breed::for_seed(seed: u64) -> Breed // Picks a breed for a wild horse from its spawn seed (same seed, same breed).
pub struct BreedStats { label: String, speed_mul: f32, carry_mul: f32, max_health_mul: f32 } // Multipliers for one breed.
pub struct HorseGearConfig { order: Vec<String>, breeds: BTreeMap<String, BreedStats> } // All horse gear numbers (`data/horse_gear.json`), except the barding and swing blocks
HorseGearConfig::from_json(text: &str) -> Result<Self, String> // Parses the JSON text of `data/horse_gear.json` and checks that every breed is there.
HorseGearConfig::from_repo() -> Result<Self, String> // Loads `data/horse_gear.json` via `paths::repo_path`.
HorseGearConfig::stats(&self, breed: Breed) -> BreedStats // The stats of one breed. Falls back to neutral numbers if a key is missing.
HorseGearConfig::speed_mul(&self, breed: Breed) -> f32 // Ride speed multiplier of a breed (no clone: it runs every frame).
HorseGearConfig::carry_mul(&self, breed: Breed) -> f32 // Saddlebag weight multiplier of a breed.

game_player/src/horse_gear/mod.rs
pub mod barding
pub mod breeds
pub mod mounted_swing

game_player/src/horse_gear/mounted_swing.rs
pub struct MountedSwingConfig { reach_m: f32, damage_mul: f32, cooldown_sec: f32 } // Mounted swing numbers (`data/horse_gear.json` `mountedSwing`).
MountedSwingConfig::from_json(text: &str) -> Result<Self, String> // Parses the `mountedSwing` block (a whole `horse_gear.json` file).
MountedSwingConfig::from_repo() -> Result<Self, String> // Loads `data/horse_gear.json` via `paths::repo_path`.
pub fn mounted_swing_hits(rider_xz: [f32 // True when a target at `target_xz` is inside the swing reach of the rider at `rider_xz`
pub fn mounted_swing_takes(rider_xz: [f32 // True when the mounted swing should damage a target: inside reach and not already hit by the

game_player/src/hygiene/config.rs
pub struct HygieneConfig { dirty_water_sick_chance: f32, water_filter_item: String, gas_mask_item: String, mask_filter_item: String, filter_drain_per_sec: f32, badlands_damage_per_sec: f32, mask_protection: f32 } // Everything from `data/hygiene.json`: dirty water, the gas mask and its filter.
HygieneConfig::from_repo() -> Result<Self, String> // Loads `data/hygiene.json` from the repository root.
HygieneConfig::load(path: &Path) -> Result<Self, String> // Reads a hygiene JSON file at `path`.
HygieneConfig::from_json(raw: &str) -> Result<Self, String> // Parses hygiene configuration from JSON text.

game_player/src/hygiene/mod.rs

game_player/src/hygiene/state.rs
pub const HYGIENE_SAVE_ID: &str // Save id of the hygiene state in the save file's extra systems.
pub struct HygieneTick { toxic_damage: f32, filter_left: f32 } // One frame of hygiene upkeep.
pub struct HygieneState { mask_worn: bool, filter: f32, toxic_rate: f32 } // The worn mask and the filter left in it (save key `hygiene`).
HygieneState::new() -> Self // Mask off and a fresh filter.
HygieneState::mask_worn(&self) -> bool
HygieneState::filter_frac(&self) -> f32 // Filter life left (0..1).
HygieneState::mask_works(&self) -> bool // True when the mask is on and still has filter left.
HygieneState::toxic_rate(&self) -> f32 // Toxic damage per second of the last tick (HUD).
HygieneState::toggle_mask(&mut self) -> bool // Puts the mask on or takes it off; returns true when it is now worn.
HygieneState::refill_filter(&mut self) -> bool // Fills the filter from a fresh one; false when it is already full.
HygieneState::tick(&mut self, dt: f32, in_badlands: bool, cfg: &HygieneConfig) -> HygieneTick // Drains the filter while the mask is worn and works out the badlands toxic damage.
HygieneState::to_save(&self) -> serde_json::Value // Save value for the `hygiene` key.
HygieneState::from_save(&mut self, data: &serde_json::Value) // Restores from a save value; broken data keeps the current state.

game_player/src/hygiene/water.rs
pub const DIRTY_WATER_ITEM: &str // Item id of the dirty water from rivers and lakes.
pub const BOILED_WATER_ITEM: &str // Item id of clean water after boiling or filtering.
pub enum DrinkOutcome { NotWater, Boil, Filtered, Risky } // What drinking a water item does.
pub fn drink_outcome(item_id: &str, near_fire: bool, has_filter: bool) -> DrinkOutcome // Decides what happens when `item_id` is drunk: dirty water is clean near a fire or with a

game_player/src/ladders/builder.rs
pub fn ladders_from_markers(markers: &[Marker], model_matrix: Mat4) -> Vec<LadderRail> // Pairs each `ladder_bottom*` marker with the `ladder_top*` marker sharing the same suffix.

game_player/src/ladders/climb.rs
pub struct ClimbInput { up: f32, jump: bool, interact: bool } // Input for climbing ladders each frame.
ClimbInput::new(up: f32, jump: bool, interact: bool) -> Self
pub enum ClimbPhase { Climbing, Transition } // Climbing phase: on the rungs or moving through a scripted transition path.
pub const CLIMB_SPEED: f32 // Speed of climbing along the ladder in m/s.
pub const TRANSITION_SECONDS: f32 // Time in seconds for the step onto or off the deck.
pub const START_GRACE: f32 // Release presses are ignored this long, so the E that started the climb cannot end it.
pub const SETTLE_LIFT: f32 // Lift above the deck when the climb ends, so feet settle on the floor.
pub const GRAB_RANGE: f32 // Maximum reach distance to grab a ladder end.
pub struct LadderClimb { active: bool, rail: Option<LadderRail>, phase: ClimbPhase, grace: f32, path: Vec<Vec3>, path_length: f32, path_distance: f32, finishing: bool } // Ladder climbing state machine.
LadderClimb::new() -> Self
LadderClimb::is_active(&self) -> bool // True from the start of a climb until the player lets go or reaches an end.
LadderClimb::is_on_rungs(&self) -> bool // True while hands are on the rungs (not during transition path).
LadderClimb::phase(&self) -> ClimbPhase
LadderClimb::rail(&self) -> Option<&LadderRail> // The ladder being climbed, or None when not climbing.
LadderClimb::grace(&self) -> f32
LadderClimb::start(&mut self, rail: LadderRail, from_deck: bool, current_pos: Vec3) // Starts a climb from the foot or from the deck (climbing down).
LadderClimb::stop(&mut self) // Ends the climb immediately.
LadderClimb::step(&mut self, dt: f32, input: &ClimbInput, position: &mut Vec3, velocity: &mut Vec3, yaw: &mut f32,) -> bool // Advances the climb state by `dt` seconds given input.

game_player/src/ladders/end.rs
pub struct LadderEnd { position: Vec3, is_top: bool, rail: LadderRail } // The interactable target at one end of a ladder.
LadderEnd::new(rail: LadderRail, is_top: bool) -> Self
LadderEnd::prompt(&self) -> &'static str // Interaction prompt: "[E] Climb down" or "[E] Climb ladder".
LadderEnd::can_interact(&self, already_climbing: bool) -> bool // Whether player can start a climb here (not already climbing).
pub fn nearest_ladder_end(player_pos: Vec3, rails: &[LadderRail], already_climbing: bool,) -> Option<(LadderEnd, f32)> // Finds the nearest ladder end within grab range of `player_pos`.

game_player/src/ladders/mod.rs

game_player/src/ladders/rail.rs
pub struct LadderRail { foot: Vec3, deck: Vec3, suffix: String } // One ladder: its foot and deck positions (from `ladder_bottom*` / `ladder_top*` model markers).
LadderRail::new(foot: Vec3, deck: Vec3, suffix: impl Into<String>) -> Self
LadderRail::facing(&self) -> Vec3 // Flat direction from foot toward deck: the way the climber faces the ladder.
LadderRail::foot_interaction_point(&self) -> Vec3 // Interaction target position at the foot.
LadderRail::deck_interaction_point(&self) -> Vec3 // Interaction target position at the deck.

game_player/src/ladders/tick.rs
pub fn climb_tick(climb: &mut LadderClimb, player: &mut Player, input: &ClimbInput, rails: &[LadderRail], dt: f32,) -> bool // Updates ladder interaction and climbing each frame before normal player move.

game_player/src/lib.rs
pub mod death_anim
pub mod downed
pub mod fishing
pub mod fatigue
pub mod fp_motion
pub mod gun_feel
pub mod gun_spring
pub mod guns
pub mod heavy_carry
pub mod hygiene
pub mod hit_feel
pub mod hit_react
pub mod boats
pub mod rafts
pub mod carts
pub mod clothing
pub mod ladders
pub mod mantle
pub mod medical
pub mod melee_combo
pub mod mining
pub mod night_vision
pub mod nutrition
pub mod player
pub mod professions
pub mod riding
pub mod riding_weapon
pub mod riding_water
pub mod stealth
pub mod storage
pub mod survival
pub mod swim_hands
pub mod swimming
pub mod trees
pub mod handcar
pub mod horse_gear
pub mod train
pub mod vault
pub mod vehicles
pub mod weight

game_player/src/mantle/config.rs
pub struct MantleConfig { version: u32, probe_distance: f32, min_ledge_height: f32, max_ledge_height: f32, face_ray_height: f32, top_ray_margin: f32, clearance_above: f32, stand_depth: f32, top_tolerance: f32, landing_forward: f32, top_lift: f32, min_forward_input: f32, pull_up_seconds: f32, speed_after: f32, mantle_xp: f32, slide: SlideConfig } // Tuning parameters for mantling onto high ledges.
pub struct SlideConfig { min_speed: f32, seconds: f32, start_speed: f32, end_speed: f32, cooldown_seconds: f32, xp: f32 } // Tuning parameters for the sprint slide.
MantleConfig::from_json(s: &str) -> Result<Self, String> // Parses a mantle configuration from a JSON string.
MantleConfig::from_repo() -> Result<Self, String> // Loads `data/mantle.json` from the repository root.

game_player/src/mantle/mod.rs
pub const MANTLE_CLIP: &str // Full-body clip reused for the mantle pull-up (the ladder climb pose).

game_player/src/mantle/probe.rs
pub struct MantlePlan { start: Vec3, top: Vec3, land: Vec3, ledge_y: f32, seconds: f32 } // Scripted pull-up path computed by [`find_mantle`].
pub fn find_mantle(physics: &PhysicsWorld, feet: Vec3, forward: Vec3, cfg: &MantleConfig,) -> Option<MantlePlan> // Pure probe: returns a plan when a ledge `minLedgeHeight..=maxLedgeHeight`

game_player/src/mantle/slide.rs
pub struct SlideState { active: bool, elapsed: f32, cooldown: f32, last_crouch: bool } // Slide state: active timer, cooldown, and the crouch-key edge.
SlideState::is_active(&self) -> bool // True while the slide is running.
SlideState::cooldown(&self) -> f32 // Seconds left before another slide may start.
SlideState::try_start(&mut self, player: &Player, actions: &Actions, cfg: &SlideConfig) -> bool // Starts a slide on a fresh crouch press while sprinting fast on the ground.
SlideState::step(&mut self, dt: f32, cfg: &SlideConfig) -> Option<f32> // Advances the slide and its cooldown by `dt`. Returns the multiplier to
SlideState::cancel(&mut self) // Ends the slide now (crouch released, death, riding).

game_player/src/mantle/state.rs
pub struct MantleState { plan: Option<MantlePlan>, elapsed: f32, forward: Vec3, speed_after: f32 } // Active mantle movement state for the player.
MantleState::is_active(&self) -> bool // True while a scripted mantle is in progress.
MantleState::try_start(&mut self, player: &mut Player, physics: &PhysicsWorld, forward_input: f32, cfg: &MantleConfig,) -> Option<&'static str> // Starts a mantle if allowed: in the air (after a jump), not crouching,
MantleState::step(&mut self, player: &mut Player, dt: f32) -> bool // Moves the player along the pull-up path. Returns true while still mantling.
MantleState::cancel(&mut self) // Aborts any active mantle immediately.

game_player/src/medical/config.rs
pub struct BleedingConfig { hp_drain_per_sec: f32, bite_chance: f32, bite_severity: f32, severity_per_damage: f32 } // Bleeding: health drains over time until the wound is bandaged.
pub struct FractureConfig { move_speed_multiplier: f32, fall_chance: f32, min_impact_speed: f32, full_impact_speed: f32, severity_floor: f32 } // Fracture: a limp after a hard fall until a splint is used.
pub struct InfectionConfig { growth_per_sec: f32, max_hp_drop_fraction: f32, bite_chance: f32, bite_severity: f32, severity_per_damage: f32 } // Infection: grows over time and lowers the maximum health until treated.
pub struct FoodPoisoningConfig { duration_sec: f32, vomit_interval_sec: f32, vomit_hunger: f32, vomit_thirst: f32, raw_chance: f32, spoiled_chance: f32, raw_items: Vec<String>, spoiled_items: Vec<String> } // Food poisoning: vomits hunger and thirst away for a while after risky food.
FoodPoisoningConfig::is_raw(&self, item_id: &str) -> bool // True when `item_id` is listed as raw food.
FoodPoisoningConfig::is_spoiled(&self, item_id: &str) -> bool // True when `item_id` is listed as spoiled food.
pub struct CureDef { item: String, treats: Vec<ConditionKind>, pain_relief_sec: f32 } // One item that treats medical conditions.
pub struct MedicalConfig { bleeding: BleedingConfig, fracture: FractureConfig, infection: InfectionConfig, food_poisoning: FoodPoisoningConfig, cures: Vec<CureDef> } // Everything from `data/medical.json`.
MedicalConfig::from_repo() -> Result<Self, String> // Loads `data/medical.json` from the repository root.
MedicalConfig::load(path: &Path) -> Result<Self, String> // Reads a medical JSON file at `path`.
MedicalConfig::from_json(raw: &str) -> Result<Self, String> // Parses medical configuration from JSON text.
MedicalConfig::cure_for(&self, item_id: &str) -> Option<&CureDef> // The cure for an item id, if that item treats anything.

game_player/src/medical/mod.rs

game_player/src/medical/state.rs
pub enum ConditionKind { Bleeding, Fracture, Infection, FoodPoisoning } // A medical condition the player can carry.
ConditionKind::label(self) -> &'static str // Full name for toasts and the bag screen.
ConditionKind::short(self) -> &'static str // Short name for the HUD chips.
ConditionKind::color(self) -> [u8 // Chip colour (red, orange, green, purple).
ConditionKind::started_message(self) -> &'static str // First-person line shown when the condition starts.
pub enum MedicalEvent { Started } // Something that happened to the player's medical state.
MedicalEvent::message(&self) -> String // Short line for the HUD toast.
pub struct MedicalTick { hp_drain: f32, vomit: Option<(f32, f32)> } // One frame of medical upkeep.
pub struct ActiveCondition { kind: ConditionKind, severity: f32 } // One condition shown on the HUD.
pub struct CureOutcome { treated: Vec<ConditionKind>, pain_relief: bool } // What one cure item did.
CureOutcome::is_empty(&self) -> bool // True when the item changed nothing.
CureOutcome::label(&self) -> String // Names for the toast, e.g. "Bleeding, Pain".
pub struct MedicalState { bleeding: f32, fracture: f32, infection: f32, food_poisoning_secs: f32, vomit_timer: f32, pain_relief_secs: f32, rng: u64 } // Saved medical conditions and their severity (save key `medical`).
MedicalState::new(seed: u64) -> Self // A healthy state with a deterministic roll seed.
MedicalState::clear(&mut self) // Drops every condition (respawn).
MedicalState::bleeding(&self) -> f32
MedicalState::fracture(&self) -> f32
MedicalState::infection(&self) -> f32
MedicalState::food_poisoning_secs(&self) -> f32
MedicalState::has_condition(&self, kind: ConditionKind) -> bool // True when the condition is present.
MedicalState::severity(&self, kind: ConditionKind) -> f32 // Severity 0..1 of one condition (seconds left for food poisoning).
MedicalState::active(&self, cfg: &MedicalConfig) -> Vec<ActiveCondition> // The conditions to show on the HUD, worst first.
MedicalState::move_speed_multiplier(&self, cfg: &MedicalConfig) -> f32 // Walk speed multiplier from a fracture (1.0 while painkillers last).
MedicalState::max_health_multiplier(&self, cfg: &MedicalConfig) -> f32 // Maximum health multiplier from an infection.
MedicalState::on_zombie_hit(&mut self, damage: f32, cfg: &MedicalConfig) -> Vec<MedicalEvent> // A zombie bite may start bleeding and/or an infection.
MedicalState::on_fall(&mut self, impact_speed: f32, cfg: &MedicalConfig) -> Vec<MedicalEvent> // A hard landing may break a bone.
MedicalState::on_food(&mut self, item_id: &str, cfg: &MedicalConfig) -> Vec<MedicalEvent> // Raw or spoiled food may cause food poisoning.
MedicalState::update(&mut self, dt: f32, cfg: &MedicalConfig) -> MedicalTick // Per-frame upkeep: bleeding drains health, infection grows, poisoning vomits.
MedicalState::cure_would_help(&self, item_id: &str, cfg: &MedicalConfig) -> bool // Whether a cure item would change anything right now.
MedicalState::apply_cure(&mut self, item_id: &str, cfg: &MedicalConfig) -> CureOutcome // Applies a cure item's effect (the caller removes the item).

game_player/src/melee_combo.rs
pub struct MeleeMovesConfig { version: u32, buffer_seconds: f32, min_clip_speed: f32, max_clip_speed: f32, weapons: HashMap<String, String>, classes: HashMap<String, ComboClass> } // Tuning for melee combo classes and weapon-to-class mapping.
pub struct ComboClass { combo_window: f32, miss_recover: f32, steps: Vec<ComboStep> } // One weapon class's combo chain and recovery rules.
pub struct ComboStep { clip: String, impact: f32, windup_scale: f32, cooldown_scale: f32, damage_scale: f32, knockback_scale: f32, arc_scale: f32 } // One step in a melee combo chain.
MeleeMovesConfig::from_json(s: &str) -> Result<Self, String> // Parses melee combo configuration from a JSON string.
MeleeMovesConfig::from_repo() -> Result<Self, String> // Loads `data/melee_moves.json` from the repository root.
MeleeMovesConfig::class_for(&self, weapon_id: &str) -> Option<&ComboClass> // Returns the combo class for `weapon_id`, if mapped and non-empty.
pub struct ComboMove { weapon: WeaponDef, clip: String, clip_speed: f32, step: usize } // The swing to start now: a scaled copy of the weapon, the clip and its play speed.
pub struct MeleeComboState { next_step: usize, window_left: f32, buffer_left: f32, miss_recover_left: f32, last_used_class: bool } // Per-player melee combo chain, input buffer, and miss recovery state.
MeleeComboState::tick(&mut self, dt: f32) // Advances combo window, input buffer, and miss recovery timers.
MeleeComboState::wants_swing(&mut self, pressed: bool, swing_idle: bool, cfg: &MeleeMovesConfig,) -> bool // True when a swing should start this frame: `pressed` now (or a click buffered within
MeleeComboState::next_move(&self, weapon: &WeaponDef, cfg: &MeleeMovesConfig) -> ComboMove // The move for the next step (the chain resets to step 0 if the window ran out).
MeleeComboState::on_started(&mut self, mv: &ComboMove, cfg: &MeleeMovesConfig) // The swing really started (stamina paid): consume the buffer and advance the step
MeleeComboState::on_resolved(&mut self, hit_something: bool, weapon_id: &str, cfg: &MeleeMovesConfig,) // The swing's hit moment passed: open the combo window; if it hit nothing, start missRecover.
MeleeComboState::reset(&mut self) // Clears combo progress, buffered input, and recovery (weapon switch, death).

game_player/src/mining/mod.rs
pub struct OreDef { item: String, hits: u32, yield_range: [u32; 2] } // One ore kind's numbers from data/mine.json `mining.ores`.
pub struct MiningConfig { weapon: String, reach_m: f32, front_cos: f32, respawn_days: u32, ores: BTreeMap<String, OreDef> } // The `mining` block of data/mine.json.
MiningConfig::from_json(text: &str) -> Result<Self, String> // Reads the `mining` block from the JSON text of data/mine.json.
MiningConfig::from_repo() -> Result<Self, String> // Reads the `mining` block from the repo's data/mine.json.
MiningConfig::def(&self, ore: Ore) -> Option<&OreDef> // The numbers of one ore kind, None when data/mine.json has none.
pub fn ore_key(ore: Ore) -> &'static str // The key of an ore in data/mine.json `mining.ores` (same names as `world::mine::Ore` in data).

game_player/src/mining/nodes.rs
pub struct OreNode { id: String, ore: Ore, position: Vec3, hits_left: u32, full_hits: u32, broken_day: Option<u32> } // One ore rock in the world.
pub struct MineHit { node_id: String, ore: Ore, broke: bool, hits_left: u32, yielded: Option<(String, u32)> } // What one pickaxe strike did.
pub struct OreNodes { cfg: MiningConfig, seed: u64, nodes: Vec<OreNode> } // All ore rocks of a mine with the numbers they use.
OreNodes::new(spots: &[(Ore, Vec3)], seed: u64, cfg: MiningConfig) -> Self // One rock per ore spot, in spot order. A spot whose ore has no numbers in the config gets no rock.
OreNodes::nodes(&self) -> &[OreNode] // Every rock, broken or not.
OreNodes::config(&self) -> &MiningConfig // The numbers in use.
OreNodes::is_broken(&self, node: &OreNode, now_day: u32) -> bool // True while a broken rock is still hidden on `now_day`.
OreNodes::refresh(&mut self, now_day: u32) // Makes every rock that has regrown by `now_day` stand again at full hits.
OreNodes::strike(&mut self, swing_pos: Vec3, swing_dir: Vec3, weapon_id: &str, now_day: u32) -> Option<MineHit> // One swing from `swing_pos` along `swing_dir`. Only the mining weapon mines: it hits the nearest
OreNodes::to_save(&self) -> Value // The save value: broken rocks with the day they broke.
OreNodes::from_save(&mut self, data: &Value) // Loads broken rocks from a save value. Rocks not listed stand at full hits.
pub fn roll_yield(seed: u64, id: &str, day: u32, range: [u32 // Items a broken rock yields: a value in [min, max] from a hash of the seed, the rock id and the day,

game_player/src/mining/save.rs
pub const MINE_ORE_SAVE_ID: &str // Save id of the mining state in the save file's extra systems.
pub const MINE_ORE_KEY: &str // Key of the broken rock map inside the mining save value.
pub fn to_save(broken: &[(String, u32)]) -> Value // Serializes broken rocks as `{ "broken_ore": { "<rock id>": <day broken> } }`.
pub fn from_save(data: &Value) -> Vec<(String, u32)> // Reads the broken rock map. Missing or malformed entries are skipped.

game_player/src/night_vision.rs
pub const BATTERY_ITEM: &str // Item ID consumed by night vision goggles (`data/items.json`).
pub struct NightVision { on: bool, charge: f32 } // Night vision goggles state: on/off and remaining battery charge in seconds.
NightVision::new() -> Self
NightVision::toggle(&mut self, inventory: &mut Inventory, cfg: &NightVisionConfig) -> bool // Toggles night vision. Turning on requires existing charge or 1 `battery` in `inventory`.
NightVision::update(&mut self, dt: f32, inventory: &mut Inventory, cfg: &NightVisionConfig) // Drains charge while `on`. At 0 it consumes the next battery or turns off.
NightVision::strength(&self) -> f32 // Visual strength: `1.0` when on, `0.0` when off.

game_player/src/nutrition/config.rs
pub enum MealBuff { MaxHp, StaminaRegen, Warmth, Carry, Xp } // One kind of meal buff. The meaning of a meal's `amount` depends on it:
MealBuff::short(self) -> &'static str // Short label for the HUD pill.
MealBuff::label(self) -> &'static str // Full name for toasts and tooltips.
pub struct MealBuffDef { buff: MealBuff, amount: f32, minutes: f32 } // What one food item gives when eaten as a cooked meal.
pub struct NutritionConfig { slot_count: usize, meals: BTreeMap<String, MealBuffDef> } // `data/nutrition.json`: how many meal slots and which food gives which buff.
NutritionConfig::from_repo() -> Result<Self, String> // Loads `data/nutrition.json` from the repository root.
NutritionConfig::load(path: &Path) -> Result<Self, String> // Reads a nutrition JSON file at `path`.
NutritionConfig::from_json(text: &str) -> Result<Self, String> // Parses `data/nutrition.json` text and checks the numbers.
NutritionConfig::validate(&self) -> Result<(), String> // Rejects a zero slot count and bad meal numbers.
NutritionConfig::meal(&self, item_id: &str) -> Option<&MealBuffDef> // The buff one item gives as a meal, if it is one.

game_player/src/nutrition/mod.rs

game_player/src/nutrition/spoil.rs
pub fn freshness(stack: &ItemStack) -> f32 // 1.0 = fresh, 0.0 = spoiled.
pub fn after_hours(def: &ItemDef, fresh: f32, hours: f32) -> f32 // Freshness after `hours` more in-game hours in the bag (linear over `spoilDays`).
pub fn tick_inventory(inv: &mut Inventory, items: &ItemRegistry, hours: f32) // Decays every perishable stack by `hours` of in-game time. Preserved food
pub fn worst_freshness(inv: &Inventory, item_id: &str) -> Option<f32> // Least fresh stack of an item, or None when the bag has none.
pub fn take_one(inv: &mut Inventory, item_id: &str) -> Option<f32> // Takes one unit of `item_id` from the least fresh stack (old food is eaten first).

game_player/src/nutrition/state.rs
pub const NUTRITION_SAVE_ID: &str // Save id of the nutrition state in the save file's extra systems.
pub struct MealSlot { item_id: String, buff: MealBuff, amount: f32, seconds_left: f32, total_seconds: f32 } // One active meal buff. The oldest slot is the first of `NutritionState::meals`.
pub struct NutritionState { meals: Vec<MealSlot> } // The active meal buffs, oldest first. A 4th meal drops the oldest.
NutritionState::new() -> Self
NutritionState::meals(&self) -> &[MealSlot]
NutritionState::eat(&mut self, item_id: &str, cfg: &NutritionConfig) -> Option<MealBuff> // Eats one item: if it is a meal, refreshes its slot (or adds one, dropping the oldest
NutritionState::tick(&mut self, dt: f32) // Counts the buffs down; expired slots are dropped.
NutritionState::clear(&mut self) // Drops every buff (respawn).
NutritionState::bonus(&self, buff: MealBuff) -> f32 // Total amount of one buff kind from all active slots.
NutritionState::max_health_multiplier(&self) -> f32 // Multiplier for the player's maximum health.
NutritionState::stamina_multiplier(&self) -> f32 // Multiplier for stamina regeneration.
NutritionState::warmth_bonus(&self) -> f32 // Extra warmth insulation.
NutritionState::carry_bonus_kg(&self) -> f32 // Extra carry capacity in kg.
NutritionState::xp_multiplier(&self) -> f32 // Multiplier for skill XP gain.
NutritionState::to_save(&self) -> serde_json::Value // Save value for the `nutrition` key.
NutritionState::from_save(&mut self, data: &serde_json::Value) // Restores from a save value; broken data keeps the current state.

game_player/src/player.rs
pub const WALK_SPEED: f32
pub const SPRINT_SPEED: f32
pub const CROUCH_SPEED: f32
pub const JUMP_VELOCITY: f32
pub const ACCELERATION: f32
pub const DECELERATION: f32
pub const AIR_CONTROL: f32
pub const TURN_SPEED: f32
pub const COYOTE_TIME: f32
pub const JUMP_BUFFER_TIME: f32
pub const SPRINT_FORWARD_THRESHOLD: f32
pub const STAND_HEIGHT: f32
pub const CROUCH_HEIGHT: f32
pub const MAX_STEP_HEIGHT: f32
pub const DEFAULT_GRAVITY: f32
pub struct Stamina { current: f32, max: f32, regen_per_second: f32, regen_delay: f32, regen_multiplier: f32, warmth_regen_multiplier: f32, comfort_regen_multiplier: f32, time_since_use: f32, sprint_cost_per_sec: f32, min_to_start_sprint: f32, jump_cost: f32 } // Stamina pool for sprinting and jumping (from Stamina.cs and PlayerStaminaUse.cs).
Stamina::update(&mut self, dt: f32) // Advances stamina regeneration when outside the regen delay pause.
Stamina::try_sprint(&mut self, was_sprinting: bool, dt: f32) -> bool // Checks if sprint is allowed and drains sprint stamina for this frame.
Stamina::try_jump(&mut self) -> bool // Spends jump cost if enough stamina exists.
pub struct Player { position: Vec3, velocity: Vec3, knock: Vec3, yaw: f32, on_floor: bool, crouching: bool, is_sprinting: bool, first_person: bool, stamina: Stamina, coyote_timer: f32, jump_buffer_timer: f32, speed_multiplier: f32, can_sprint: bool, can_jump: bool, water_float_y: Option<f32>, in_deep_water: bool, water_depth: f32, dirty_water_cooldown: f32, gravity: f32 } // Player character state and kinematics, ported from Godot's PlayerController.cs.
Player::push(&mut self, horizontal: Vec3) // Adds a horizontal push (the y part is ignored), e.g. from a brute's hit.
Player::new(position: Vec3) -> Self // Spawns a player at the given world position.
Player::apply_water_movement(&mut self, res: &crate::swimming::WaterMovementResult) // Applies water movement effects (speed multiplier, jump/sprint restrictions, floating, stamina drain).
Player::horizontal_speed(&self) -> f32 // Horizontal speed in m/s, matching Godot's PlayerController.HorizontalSpeed.
Player::update(&mut self, actions: &Actions, camera_yaw: f32, physics: &PhysicsWorld, mover: &CharacterMover, dt: f32,) // Updates kinematic movement, jumping, sprinting, crouching and body rotation.

game_player/src/professions/config.rs
pub struct KitEntry { id: String, count: u32 } // One item in a profession's starting kit.
pub struct ProfessionDef { id: String, name: String, blurb: String, skill_xp: BTreeMap<String, f32>, kit: Vec<KitEntry>, dollars: i32 } // One profession: its name, starting kit, starting cash and skill boost (XP).
pub struct ProfessionsData { starting_points: i32, max_traits: usize, professions: Vec<ProfessionDef> } // The whole of `data/professions.json`.
ProfessionsData::from_repo() -> Result<Self, String> // Loads `data/professions.json` from the repository.
ProfessionsData::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a professions JSON file at `path`.
ProfessionsData::from_json(raw: &str) -> Result<Self, String> // Parses professions JSON text.
ProfessionsData::validate(&self) -> Result<(), String> // Rejects a file the game could not use (no professions, a bad points rule).
ProfessionsData::profession(&self, id: &str) -> Option<&ProfessionDef> // Finds a profession by id.
ProfessionsData::first_profession(&self) -> Option<&ProfessionDef> // The first profession (the screen starts on it).
pub struct TraitEffects { move_speed_mul: f32, xp_mul: f32, max_health_mul: f32, loot_mul: f32, night_sight: f32, carry_bonus_kg: f32, stamina_mul: f32, noise_mul: f32 } // What one trait changes. Multipliers default to 1.0 (no change) and bonuses to 0.
TraitEffects::combined(list: &[TraitEffects]) -> Self // All the chosen traits together: multipliers multiply, bonuses add.
pub struct TraitDef { id: String, name: String, desc: String, cost: i32, effects: TraitEffects } // One trait: a good one costs points, a bad one gives points back (negative cost).
pub struct TraitsData { traits: Vec<TraitDef> } // The whole of `data/traits.json`.
TraitsData::from_repo() -> Result<Self, String> // Loads `data/traits.json` from the repository.
TraitsData::load(path: impl AsRef<Path>) -> Result<Self, String> // Reads a traits JSON file at `path`.
TraitsData::from_json(raw: &str) -> Result<Self, String> // Parses traits JSON text.
TraitsData::trait_by_id(&self, id: &str) -> Option<&TraitDef> // Finds a trait by id.

game_player/src/professions/mod.rs

game_player/src/professions/mods.rs
pub struct TraitMods { effects: TraitEffects } // All the picked traits' effects together.
TraitMods::from_setup(setup: Option<&NewGameSetup>, traits: &TraitsData) -> Self // The mods of a saved setup (no setup means no traits).
TraitMods::move_speed_mul(&self) -> f32 // Walk and run speed factor.
TraitMods::xp_mul(&self) -> f32 // Skill XP factor.
TraitMods::max_health_mul(&self) -> f32 // Maximum health factor.
TraitMods::loot_mul(&self) -> f32 // Loot found factor.
TraitMods::stamina_mul(&self) -> f32 // Stamina regen factor.
TraitMods::noise_mul(&self) -> f32 // Noise factor (how far zombies notice the player).
TraitMods::night_sight(&self) -> f32 // Extra sight in the dark, 0..1 (adds up).
TraitMods::carry_bonus_kg(&self) -> f32 // Extra carry weight in kg (adds up).

game_player/src/professions/setup.rs
pub struct Sandbox { zombie_amount: f32, loot_amount: f32, day_length_min: f32, season: String, difficulty: String } // The sandbox sliders, on top of a difficulty preset.
Sandbox::clamped(&self) -> Self // Clamps every slider to what the game supports.
pub struct NewGameSetup { profession: String, traits: Vec<String>, sandbox: Sandbox } // The profession, the traits (up to `maxTraits`) and the sandbox options.
NewGameSetup::fresh(data: &ProfessionsData) -> Self // A fresh setup on the first profession.
NewGameSetup::has_trait(&self, id: &str) -> bool // True when the trait is picked.
NewGameSetup::trait_cost(&self, traits: &TraitsData) -> i32 // Points spent by the picked traits (bad traits are negative, so they give points).
NewGameSetup::points_left(&self, data: &ProfessionsData, traits: &TraitsData) -> i32 // Points still free to spend (may be negative if a bad save was edited).
NewGameSetup::can_toggle(&self, id: &str, data: &ProfessionsData, traits: &TraitsData) -> bool // True when the player may pick this trait now (or drop it if it is already picked).
NewGameSetup::toggle_trait(&mut self, id: &str, data: &ProfessionsData, traits: &TraitsData) -> bool // Picks or drops a trait. Returns true when it changed.
NewGameSetup::validate(&self, data: &ProfessionsData, traits: &TraitsData) -> Result<(), String> // Checks the setup before a world starts.
NewGameSetup::to_save(&self) -> serde_json::Value // Save value for the `profession` key.
NewGameSetup::from_save(value: &serde_json::Value) -> Self // Reads a saved setup; broken data gives the default.
pub struct StartPlan { kit: Vec<(String, u32)>, dollars: i32, skill_xp: Vec<(String, f32)>, effects: TraitEffects } // Everything a new world needs from the setup screen.
pub fn start_plan(data: &ProfessionsData, traits: &TraitsData, setup: &NewGameSetup,) -> Result<StartPlan, String> // Works out the kit, cash, skill boost and trait effects of a setup.

game_player/src/professions/state.rs
pub const SAVE_ID: &str // The save key in `systems.extra`.
pub struct ProfessionState { setup: NewGameSetup } // The profession, traits and sandbox options of this world. Saved so the
ProfessionState::new() -> Self // An empty choice (old saves and worlds started before the setup screen).
ProfessionState::from_setup(setup: NewGameSetup) -> Self // The choice made on the new game screen.
ProfessionState::setup(&self) -> Option<&NewGameSetup> // The saved choice, if there is one.
ProfessionState::to_save(&self) -> serde_json::Value // Save value for the `profession` key.
ProfessionState::from_save(&mut self, value: &serde_json::Value) // Reads a saved value; broken data keeps the current choice.

game_player/src/rafts/config.rs
pub struct RaftTuning { top_speed_mps: f32, accel_mps2: f32, brake_mps2: f32, reverse_speed_mps: f32, turn_rate_deg_per_sec: f32, hull_half_width_m: f32, hull_half_length_m: f32, hold_slots: usize, hold_max_weight: f32, get_in_range_m: f32, craft_scrap: u32, craft_planks: u32, bob_amplitude_m: f32, bob_speed: f32, deck_height_m: f32 } // Tuning for one floating vehicle (the cargo raft or the skiff).
pub struct DockTuning { half_width_m: f32, half_length_m: f32, park_reach_m: f32, craft_planks: u32, craft_scrap: u32 } // Dock size and how close a raft must be to count as parked.
pub struct RaftsConfig { cargo: RaftTuning, skiff: RaftTuning, dock: DockTuning } // All raft tuning: the cargo raft, the skiff and the dock.
RaftsConfig::from_json(text: &str) -> Result<Self, String> // Reads the raft tuning from the text of `data/rafts.json`. Unknown keys (like `_why`) are ignored.
RaftsConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>> // Reads `data/rafts.json` from the repo.
RaftsConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>

game_player/src/rafts/dock.rs
pub struct Dock { id: String, pos: Vec2, yaw: f32 } // One placed dock. `pos` is the centre on XZ; `yaw` turns it the same way as a raft.
pub fn is_parked(point: Vec2, dock: &Dock, cfg: &DockTuning) -> bool // True when a point is within `park_reach_m` of the dock's deck, measured in the dock's frame.

game_player/src/rafts/hold.rs
pub fn fits(cfg: &RaftTuning, used_slots: usize, used_weight: f32, add_slots: usize, add_weight: f32) -> bool // True when `add_slots` more stacks weighing `add_weight` more fit in the hold on top of what is

game_player/src/rafts/mod.rs
pub mod config
pub mod dock
pub mod hold
pub mod motion
pub mod save

game_player/src/rafts/motion.rs
pub enum RaftKind { Cargo, Skiff } // Which floating vehicle this is.
RaftKind::model_stem(self) -> &'static str // The model file name stem (`assets/models/vehicles/<stem>.glb`).
RaftKind::id_prefix(self) -> &'static str // The short name used in raft ids (`raft_cargo_0`, `raft_skiff_0`).
RaftKind::tuning(self, cfg: &super::config::RaftsConfig) -> &RaftTuning // The tuning block for this kind in `RaftsConfig`.
pub struct Raft { id: String, kind: RaftKind, pos: Vec2, yaw: f32, speed: f32 } // One raft or skiff. `pos` is on the XZ plane.
Raft::forward(&self) -> Vec2 // Forward direction on XZ (AGENTS rule 5: forward = (-sin yaw, -cos yaw)).
pub struct RaftControls { throttle: f32, turn: f32 } // Player input, each -1..1. `throttle` +1 goes forward, -1 reverses. `turn` +1 turns left.
pub enum RaftStep { Moved, BlockedShore } // What one step did.
pub fn step(raft: &mut Raft, controls: RaftControls, dt: f32, cfg: &RaftTuning, is_water: &dyn Fn(Vec2) -> bool,) -> RaftStep // Advances the raft by `dt` seconds. A step that would leave the water (`is_water` false) stops the

game_player/src/rafts/save.rs
pub struct RaftRecord { id: String, kind: String, x: f32, z: f32, yaw: f32 } // One saved raft.
pub struct DockRecord { id: String, x: f32, z: f32, yaw: f32 } // One saved dock.
pub struct RaftSave { rafts: Vec<RaftRecord>, docks: Vec<DockRecord> } // The save key is `rafts`. Each part is read on its own, so one bad part keeps the rest.
pub fn to_value(rafts: &[Raft], docks: &[Dock]) -> Value // Builds the save value for the given rafts and docks.
pub fn from_value(value: &Value) -> (Vec<Raft>, Vec<Dock>) // Reads the rafts and docks back. A record with an unknown kind or bad numbers is skipped.

game_player/src/riding.rs
pub enum Riding { None, Car, Boat, Horse, Train, Bike, Raft } // The one answer to what the player rides (a car, a motorbike, a boat, the owner's horse or the train).
Riding::car_id(&self) -> Option<&str> // The car id when the player drives a car.
Riding::boat_id(&self) -> Option<&str> // The boat id when the player rows a boat.
Riding::horse_id(&self) -> Option<&str> // The tamed horse's id when the player rides a horse (R52-07a).
Riding::train_id(&self) -> Option<&str> // The train id when the player rides the passenger train (R101).
Riding::bike_id(&self) -> Option<&str> // The motorbike id when the player rides a motorbike (V1).
Riding::raft_id(&self) -> Option<&str> // The raft id when the player rides a raft or skiff (V6).
Riding::is_none(&self) -> bool // True when the player rides nothing.

game_player/src/riding_water.rs
pub fn seated_water_result(zone: LakeZone, seated: bool, base: WaterMovementResult,) -> WaterMovementResult // Water result for the player. When seated in a boat, this is the dry-land result.
pub fn swim_zone_for_seated(zone: LakeZone, seated: bool) -> LakeZone // Zone the fishing and in-deep checks should use. Seated (in a boat or on a mounted horse): always dry land.

game_player/src/riding_weapon.rs
pub fn weapon_allowed_on_horse(kind: &str, two_handed: bool) -> bool // True when a weapon of this kind may be used from the saddle.
pub struct RidingWeaponText { blocked_notice: String, must_be_on_foot_notice: String } // Notice texts for the saddle rule, loaded from `data/riding_weapons.json`.
RidingWeaponText::from_json(text: &str) -> Result<Self, String> // Parses the JSON text of `data/riding_weapons.json`.
RidingWeaponText::from_repo() -> Result<Self, String> // Loads `data/riding_weapons.json` via `paths::repo_path`.
pub fn saddle_refusal<'a>(kind: &str, two_handed: bool, text: &'a RidingWeaponText) -> Option<&'a str> // None when the weapon may be used from the saddle, else the notice to show.

game_player/src/stealth/config.rs
pub struct StealthConfig { day_light_mult: f32, night_light_mult: f32, crouch_mult: f32, still_speed_mps: f32, full_speed_mps: f32, still_speed_mult: f32, flashlight_min: f32, min_visibility: f32, walk_noise_radius_m: f32, sprint_noise_radius_m: f32, sprint_speed_mps: f32, crouch_noise_mult: f32 } // Stealth tuning. Every number lives in `data/stealth.json`.
StealthConfig::from_repo() -> Result<Self, String> // Reads `data/stealth.json`.
StealthConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks the JSON text.
StealthConfig::validate(&self) -> Result<(), String> // Every number must be finite and sane; the speed range must not be empty.

game_player/src/stealth/mod.rs

game_player/src/stealth/noise.rs
pub fn noise_radius(cfg: &StealthConfig, speed_mps: f32, crouching: bool) -> f32 // Noise radius from the player's speed. Still feet make no noise; walking is quiet;

game_player/src/stealth/visibility.rs
pub struct VisibilityInput { hour: f32, underground: bool, crouching: bool, speed_mps: f32, flashlight: bool } // What the visibility rule reads this frame.
pub fn daylight(hour: f32, underground: bool) -> f32 // 0 at night, 1 in full daylight (`world::daynight::day_factor`). Underground is always 0.
pub fn visibility(cfg: &StealthConfig, input: &VisibilityInput) -> f32 // The notice-range multiplier for this frame, clamped to `min_visibility..=1`.

game_player/src/storage.rs
pub enum StorageTarget { Car, Horse, Boat, Cart, Raft } // The storage a hub trunk screen is showing.
StorageTarget::key(&self) -> String // The text key for this target (see the module docs).
StorageTarget::from_key(key: &str) -> Option<StorageTarget> // Reads a key back into a target. Empty text and `"boat:"` (no boat id) give `None`.
StorageTarget::title(&self) -> &'static str // The heading the owner sees on the screen.

game_player/src/survival/boosts.rs
pub struct AntibioticsConfig { heal_total: f32, seconds: f32 } // Antibiotics heal-over-time config from `data/boosts.json`.
pub struct AdrenalineConfig { free_sprint_seconds: f32 } // Adrenaline shot config from `data/boosts.json`.
pub struct SurgeryKitConfig { use_seconds: f32 } // Surgery kit config from `data/boosts.json`.
pub struct NightVisionConfig { seconds_per_battery: f32, max_charge: f32, gain: f32, tint: [f32; 3], noise: f32 } // Night vision goggles config from `data/boosts.json`.
pub struct BoostsConfig { antibiotics: AntibioticsConfig, adrenaline_shot: AdrenalineConfig, surgery_kit: SurgeryKitConfig, night_vision: NightVisionConfig } // Combined boosts & night-vision tuning loaded from `data/boosts.json`.
BoostsConfig::from_repo() -> Result<Self, String> // Loads `data/boosts.json` from the repository root.
BoostsConfig::load(path: &Path) -> Result<Self, String> // Reads a boosts JSON file at `path`.
BoostsConfig::from_json(raw: &str) -> Result<Self, String> // Parses boosts configuration from JSON text.
pub struct Boosts { heal_remaining_secs: f32, heal_rate_per_sec: f32, free_sprint_remaining_secs: f32 } // Active player medical/stimulant timers (antibiotics heal-over-time + adrenaline free sprint).
Boosts::new() -> Self
Boosts::start_antibiotics(&mut self, cfg: &AntibioticsConfig) // Starts or extends heal-over-time (stacking in time, not rate).
Boosts::start_adrenaline(&mut self, cfg: &AdrenalineConfig) // Starts or refreshes the free-sprint timer.
Boosts::update(&mut self, dt: f32) -> f32 // Advances active boost timers by `dt` seconds and returns health to add this frame.
Boosts::free_sprint(&self) -> bool // True while adrenaline free-sprint is active.
Boosts::heal_seconds_remaining(&self) -> f32 // Remaining seconds of antibiotics heal-over-time.
Boosts::free_sprint_seconds_remaining(&self) -> f32 // Remaining seconds of adrenaline free-sprint.
pub fn adrenaline_revive(downed: &mut Downed) -> bool // Revives a downed player immediately using the existing downed revive path.

game_player/src/survival/config.rs
pub struct NeedDef { max: f32, start: f32, drain_per_sec: f32, sprint_drain_multiplier: f32, empty_damage_per_sec: f32, low_threshold: f32 } // Rates and thresholds for one survival need (port of scripts/Survival/NeedDef.cs).
pub struct StaminaDef { sprint_cost_per_sec: f32, min_to_start_sprint: f32, jump_cost: f32, low_needs_regen_multiplier: f32 } // Stamina costs and low-needs scaling from data/survival.json (port of scripts/Survival/StaminaDef.cs).
pub struct WellFedDef { threshold: f32, heal_per_sec: f32 } // Healing when well-fed from data/survival.json (port of scripts/Survival/WellFedDef.cs).
pub struct SurvivalData { hunger: NeedDef, thirst: NeedDef, stamina: StaminaDef, well_fed: WellFedDef, respawn_needs_value: f32 } // Entire structure of data/survival.json (port of scripts/Survival/SurvivalData.cs and SurvivalConfig.cs).
SurvivalData::from_repo() -> Result<Self, Box<dyn std::error::Error>>
SurvivalData::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
SurvivalData::from_json(text: &str) -> Result<Self, serde_json::Error>
SurvivalData::need(&self, need_id: &str) -> Option<&NeedDef> // Looks up need definitions for "hunger" or "thirst".

game_player/src/survival/mod.rs
pub mod boosts
pub mod temperature

game_player/src/survival/need.rs
pub struct NeedStat { need_id: String, def: NeedDef, current: f32, rate_multiplier: f32 } // One survival need (hunger or thirst), ported from scripts/Survival/NeedStat.cs.
NeedStat::new(need_id: impl Into<String>, def: NeedDef) -> Self
NeedStat::from_config(need_id: &str, config: &SurvivalData) -> Option<Self> // Initializes a need from SurvivalData.
NeedStat::need_id(&self) -> &str
NeedStat::current(&self) -> f32
NeedStat::max(&self) -> f32
NeedStat::is_empty(&self) -> bool
NeedStat::is_low(&self) -> bool
NeedStat::set(&mut self, value: f32) // Sets the current value clamped between 0 and maximum.
NeedStat::restore(&mut self, amount: f32) // Adds to the need (eating or drinking), clamped to maximum.
NeedStat::update(&mut self, dt: f32, is_sprinting: bool, is_dead: bool) -> f32 // Advances need decay over time. Returns damage to apply to health when empty.
NeedStat::save_id(&self) -> String // Godot save id ("need_hunger" or "need_thirst").
NeedStat::to_save(&self) -> serde_json::Value // Saves the current need value matching Godot dictionary format.
NeedStat::from_save(&mut self, data: &serde_json::Value) // Loads the saved value, clamping to [0, max].

game_player/src/survival/temperature.rs
pub enum TempState { Freezing, Cold, Comfy, Hot, Overheated } // Discrete thermal comfort state derived from `BodyTemp::value()`.
pub struct WarmthSources { near_fire: bool, in_camp: bool, indoors: bool, insulation: f32, sun_protection: f32 } // Active warmth and shade sources affecting the player on a tick.
pub struct WarmthSourceConfig { near_fire_bonus: f32, near_fire_cap: f32, in_camp_bonus: f32, indoors_bonus: f32, insulation_bonus: f32, sun_protection_bonus: f32 } // Target pull bonuses for shelter, fire, and clothing loaded from `data/temperature.json`.
pub struct TempThresholds { freezing_max: f32, cold_max: f32, comfy_max: f32, hot_max: f32 } // Threshold boundaries between `TempState` bands loaded from `data/temperature.json`.
pub struct TempEffects { cold_stamina_regen_mult: f32, freezing_stamina_regen_mult: f32, freezing_health_drain_per_sec: f32, freezing_min_health: f32, hot_thirst_mult: f32, overheated_thirst_mult: f32, overheated_stamina_regen_mult: f32 } // Gameplay multipliers and cold drain limits loaded from `data/temperature.json`.
pub struct WeatherTempOffsets { clear: f32, rain: f32, snow: f32, sandstorm: f32, fog: f32 } // Weather ambient offsets stored alongside body warmth config in `data/temperature.json`.
pub struct TemperatureData { comfy_value: f32, neutral_ambient_c: f32, degree_to_points: f32, follow_rate: f32, sun_peak_hour: f32, sun_low_hour: f32, sources: WarmthSourceConfig, thresholds: TempThresholds, effects: TempEffects, weather_offset_c: WeatherTempOffsets } // Complete data-driven configuration loaded from `data/temperature.json`.
TemperatureData::from_repo() -> Result<Self, Box<dyn std::error::Error>>
TemperatureData::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
TemperatureData::from_json(text: &str) -> Result<Self, serde_json::Error>
pub struct BodyTemp { value: f32, data: TemperatureData } // Player body warmth tracker (`0.0` freezing .. `50.0` comfy .. `100.0` overheated).
BodyTemp::new(data: &TemperatureData) -> Self // Initializes body warmth at `data.comfy_value` (50.0).
BodyTemp::from_config(data: &TemperatureData) -> Self // Initializes body warmth from `TemperatureData` (mirrors `NeedStat::from_config`).
BodyTemp::target_value(ambient_c: f32, sources: &WarmthSources, data: &TemperatureData) -> f32 // Computes the equilibrium body warmth target (`0..=100`) for `ambient_c` and `sources`.
BodyTemp::update(&mut self, dt: f32, ambient_c: f32, sources: &WarmthSources, data: &TemperatureData,) // Smoothly drifts body warmth toward the ambient + warmth-sources target.
BodyTemp::value(&self) -> f32 // Current warmth value (`0` = freezing, `50` = comfy, `100` = overheated).
BodyTemp::set(&mut self, value: f32) // Sets body warmth directly, clamped to `0..=100`.
BodyTemp::chill(&mut self, amount: f32) // Drops body warmth immediately by `amount` (used by frozen zombie bites).
BodyTemp::state(&self) -> TempState // Discrete state band: `Freezing < 15 <= Cold < 35 <= Comfy <= 65 < Hot <= 85 < Overheated`.
BodyTemp::thirst_mult(&self) -> f32 // Thirst drain multiplier caused by current body warmth.
BodyTemp::stamina_regen_mult(&self) -> f32 // Stamina regeneration multiplier caused by current body warmth.
BodyTemp::health_drain_per_sec(&self) -> f32 // Health drain per second when freezing (`0.0` in all other states).
BodyTemp::min_health_floor(&self) -> f32 // Minimum health floor that freezing damage will never drain below.
BodyTemp::health_drain_for(&self, current_health: f32, dt: f32) -> f32 // Returns the health damage to apply over `dt` seconds without dropping below `min_health_floor()`.
BodyTemp::save_id(&self) -> &'static str // Save identifier matching survival stat conventions.
BodyTemp::to_save(&self) -> serde_json::Value // Serializes body warmth to JSON.
BodyTemp::from_save(&mut self, data: &serde_json::Value) // Restores body warmth from JSON, clamping to `0..=100`.

game_player/src/survival/well_fed.rs
pub struct WellFedRegen // Well-fed regeneration logic (port of scripts/Survival/WellFedRegen.cs).
WellFedRegen::can_heal(hunger: &NeedStat, thirst: &NeedStat, health_current: f32, health_max: f32, is_dead: bool, threshold: f32,) -> bool // Checks whether well-fed health regeneration conditions are met.
WellFedRegen::update(hunger: &NeedStat, thirst: &NeedStat, health_current: f32, health_max: f32, is_dead: bool, def: &WellFedDef, dt: f32,) -> f32 // Calculates health points regenerated this frame.
pub fn apply_item_effects(effects: &ItemEffects, hunger: &mut NeedStat, thirst: &mut NeedStat, food_multiplier: f32,) -> f32 // Applies food/drink item effects to hunger and thirst stats, scaling positive restoration
pub fn update_stamina_regen_multiplier(stamina: &mut Stamina, hunger: &NeedStat, thirst: &NeedStat, low_needs_regen_multiplier: f32,) // Slows stamina regen while hunger or thirst is low (port of scripts/Player/PlayerStaminaUse.cs).

game_player/src/swim_hands.rs
pub enum SwimHandsChange { Stow, Restore } // Action the caller should apply to the player's equipped hand item.
pub struct SwimHands { was_in_deep: bool, stowed_item: Option<String> } // Tracks a stowed hand item across entering and leaving deep water.
SwimHands::new() -> Self
SwimHands::update(&mut self, in_deep: bool, held_item: Option<&str>) -> Option<SwimHandsChange> // Updates hand stow state for the current frame.
SwimHands::clear(&mut self) // Clears any remembered item and deep-water state (e.g., when the player dies).
SwimHands::stowed_item(&self) -> Option<&str> // Returns the item currently stowed while swimming, if any.

game_player/src/swimming.rs
pub struct SwimmingConfig { shallow_speed_multiplier: f32, deep_speed_multiplier: f32, swim_stamina_drain_per_sec: f32, drowning_damage_per_sec: f32, chest_height: f32, dirty_water_cooldown_sec: f32, tired_stamina_fraction: f32 } // Configuration for swimming and water movement.
SwimmingConfig::from_repo() -> Result<Self, Box<dyn std::error::Error>>
SwimmingConfig::load(path: &Path) -> Result<Self, Box<dyn std::error::Error>>
SwimmingConfig::from_json(text: &str) -> Result<Self, serde_json::Error>
pub enum WaterWarning { None, Tired, Drowning } // Warning state shown when swimming in deep water with low or depleted stamina.
pub fn water_warning(stamina_current: f32, stamina_max: f32, deep: bool, cfg: &SwimmingConfig,) -> WaterWarning // Evaluates the swimming stamina warning for the current frame.
pub struct WaterMovementResult { zone: LakeZone, speed_multiplier: f32, can_sprint: bool, can_jump: bool, stamina_drain: f32, drowning_damage: f32, float_y: Option<f32>, disarm_weapons: bool } // Result of evaluating water physics on the player.
pub fn is_on_dock(lake: &LakeLayout, p: Vec2) -> bool // Checks if a 2D position is on any dock in the lake.
pub fn speed_multiplier_for_zone(zone: LakeZone, cfg: &SwimmingConfig) -> f32 // Pure speed multiplier for a lake zone.
pub fn evaluate_water(_pos: Vec3, zone: LakeZone, water_level: f32, stamina_current: f32, is_on_dock: bool, cfg: &SwimmingConfig, dt: f32,) -> WaterMovementResult // Evaluates water movement rules for the player.
pub fn river_zone_at(player_y: f32, ground_y: f32, river_water_level: Option<f32>, cfg: &SwimmingConfig,) -> LakeZone // Classifies a river point as `Land`, `Shallow`, or `Deep` from water level, riverbed height, and player Y.
pub fn try_gather_dirty_water(zone: LakeZone, cooldown_timer: &mut f32, cooldown_sec: f32,) -> bool // Checks if a player can gather dirty water while standing in shallow water.
pub fn dirty_water_source_here(zone: LakeZone, lake_ok: bool) -> bool // Whether E may fill dirty water here: standing in shallow water, or with lake water in reach (`lake_ok`).

game_player/src/train/config.rs
pub struct TrainConfig { speed_mps: f32, stop_seconds: f32, board_radius_m: f32, car_spacing_m: f32, car_seat_along_m: f32, car_seat_up_m: f32, ride_camera_back_m: f32, ride_camera_up_m: f32, block_chance: f32, wreck_share: f32, block_zombies: usize, block_clear_radius_m: f32, climb_chance: f32, climb_zombies: usize } // Speed, timetable, boarding reach, ride seat, danger chances and zombie counts.
TrainConfig::load() -> Result<Self, String> // Loads `data/train.json` from the repo.
TrainConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads from an explicit file.
TrainConfig::from_json(json: &str) -> Result<Self, String> // Parses from JSON text.
TrainConfig::embedded() -> Self // The train JSON shipped with the game.

game_player/src/train/mod.rs

game_player/src/train/save.rs
pub const KEY: &str // The key in `systems.extra`.
pub struct TrainSave { distance: f32, next_station: usize, dwell_remaining: Option<f32>, destination: Option<usize>, rng: u64 } // The saved shape (kept short; a block in progress is cleared on load).
TrainSave::from_value(v: Option<&Value>) -> Option<Self> // Reads the save value, or None for an old save with no train key.
TrainSave::to_value(&self) -> Value // The JSON written into the save.
pub fn to_extra(state: &TrainState) -> Value // The current train as a save value.
pub fn restore(v: Option<&Value>, line: &RailLine, cfg: &TrainConfig, seed: u64) -> TrainState // Restores the train. A missing or broken value gives a fresh train at station 0.

game_player/src/train/state.rs
pub enum BlockKind { Zombies, Wreck } // What stops the train.
pub struct PendingBlock { ahead_m: f32, kind: BlockKind } // A block waiting ahead on this leg, `ahead_m` metres in front of the train.
pub enum TrainPhase { Moving, Dwell, Blocked } // Where the train is in its timetable.
pub struct Ride { destination: usize, boarded_at: usize } // The player's ride: the stop they picked and where they got on.
pub enum TrainEvent { Arrived, Departed, Blocked, Climb, RideEnded } // Something the frame wiring must act on.
pub struct TrainState { distance: f32, next_station: usize, phase: TrainPhase, pending_block: Option<PendingBlock>, ride: Option<Ride>, rng: u64 } // The whole running train, saved between sessions.
TrainState::new(seed: u64, cfg: &TrainConfig) -> Self // A train waiting at station 0.
TrainState::step(&mut self, dt: f32, line: &RailLine, cfg: &TrainConfig) -> Vec<TrainEvent> // Advances the timetable. Returns what happened so the wiring can spawn zombies, etc.
TrainState::clear_block(&mut self) // The block is cleared: the train may move on.
TrainState::board(&mut self, station: usize, destination: usize, line: &RailLine) -> bool // Boards at `station` toward `destination`. False when not stopped there or the stop is invalid.
TrainState::disembark(&mut self) // Leaves the train (any reason).
TrainState::is_riding(&self) -> bool // True while the player rides.
TrainState::position(&self, line: &RailLine) -> TrackPoint // Where the train head is on the track.
TrainState::next_stop_name<'a>(&self, line: &'a RailLine) -> Option<&'a str> // Where the train will stop next (for the HUD).

game_player/src/trees/falling.rs
pub const TREE_FALL_DURATION: f32 // Default duration for a felled tree to fall flat on the ground.
pub struct FallingTree { id: String, position: Vec3, fall_dir: Vec3, tilt_angle: f32, progress: f32, elapsed: f32, duration: f32, finished: bool } // A tree currently in the process of falling down.
FallingTree::new(id: impl Into<String>, position: Vec3, fall_dir: Vec3, duration: f32) -> Self
FallingTree::update(&mut self, dt: f32) // Advances the fall animation by dt seconds.
FallingTree::tilt_degrees(&self) -> f32 // Tilt angle in degrees (0.0 to 90.0).

game_player/src/trees/felling.rs
pub const TREE_FELL_HITS: u32 // Number of axe hits required to fell a tree.
pub const TREE_WOOD_MIN: u32 // Minimum wood dropped when a tree is felled.
pub const TREE_WOOD_MAX: u32 // Maximum wood dropped when a tree is felled.
pub const TREE_DROP_OFFSET: f32 // How far from the trunk wood lands on the +X side.
pub const TREE_ITEM_HALF_HEIGHT: f32 // Half the height of a world item box, so the wood sits on the ground.
pub const WOOD_ITEM_ID: &str // Item id for wood in `data/items.json`.
pub const HIT_WOOD_SOUND: &str // Sound event played when chopping wood.
pub struct TreeStrikeResult { hits_left: u32, wood_given: u32, felled: bool, sound_event: Option<&'static str> } // Result of striking a tree.
TreeStrikeResult::add_to_inventory(&self, inventory: &mut Inventory) -> u32 // Adds any granted wood directly into the player's inventory.
pub struct TreeFelling { fallen: HashSet<String>, hits: HashMap<String, u32>, falling: Vec<FallingTree>, weapons: Option<Arc<WeaponRegistry>>, rng_state: u64, fixed_wood: Option<u32>, fall_duration: f32 } // Tracks tree hits, felled trees, and active falling animations.
TreeFelling::new() -> Self // Creates a TreeFelling manager, loading `data/weapons.json` from the repo if available.
TreeFelling::with_weapons(weapons: Option<Arc<WeaponRegistry>>) -> Self // Creates a TreeFelling manager with an explicit weapon registry.
TreeFelling::with_seed(seed: u64) -> Self // Creates a TreeFelling manager with a specific random seed.
TreeFelling::set_seed(&mut self, seed: u64) // Sets the PRNG seed for wood drops.
TreeFelling::set_fixed_wood(&mut self, count: Option<u32>) // Overrides random wood roll with a fixed count (useful for tests).
TreeFelling::can_chop(&self, weapon_id: &str) -> bool // True if the weapon has tag "chop" (or fallback to id "axe").
TreeFelling::is_felled(&self, tree_id: &str) -> bool // True if the tree with the given stable id has been felled.
TreeFelling::is_prop_felled(&self, chunk: IVec2, prop_index: usize) -> bool // True if the tree at the given chunk coordinate and prop index has been felled.
TreeFelling::strike(&mut self, tree_id: &str, tree_pos: Vec3, tree_kind: &str, weapon_id: Option<&str>, _skills: Option<&SkillSystem>, player_pos: Vec3,) -> TreeStrikeResult // Counts one strike against a tree.
TreeFelling::strike_weapon(&mut self, tree_id: &str, tree_pos: Vec3, tree_kind: &str, weapon_id: &str, skills: Option<&SkillSystem>, player_pos: Vec3,) -> TreeStrikeResult // Convenience wrapper taking a string weapon id directly.
TreeFelling::update(&mut self, dt: f32) -> Vec<FallingTree> // Advances active falling animations and returns the current state of all falling trees.
TreeFelling::apply_fallen<'a>(&self, chunk: IVec2, props: impl IntoIterator<Item = (usize, &'a str)>,) -> Vec<usize> // Hides props of newly loaded chunk that are in the fallen set.
TreeFelling::to_save(&self) -> Value // Serializes fallen trees to Godot-compatible WorldState JSON value.
TreeFelling::from_save(&mut self, data: &Value) // Loads fallen trees from Godot WorldState save value.

game_player/src/trees/mod.rs

game_player/src/trees/save.rs
pub const TREE_WORLDSTATE_SAVE_ID: &str // Godot system id for WorldState, which owns fallen trees.
pub const TREE_FALLEN_KEY: &str // Exact Godot key within WorldState save data for fallen tree ids.
pub fn to_save_fallen_trees(fallen: &HashSet<String>) -> Value // Serializes a set of fallen tree ids into the Godot-compatible WorldState JSON structure.
pub fn from_save_fallen_trees(data: &Value) -> HashSet<String> // Loads fallen tree ids from a Godot save value.

game_player/src/trees/strike.rs
pub struct TreeHit { chunk: IVec2, index: usize, point: Vec3 } // Information about a tree hit by a swing.
TreeHit::new(chunk: IVec2, index: usize, point: Vec3) -> Self
TreeHit::tree_id(&self) -> String // Stable tree identifier matching `TreeFelling.IdOf` in Godot.
pub struct TreeCandidate<'a> { chunk: IVec2, index: usize, position: Vec3, model: &'a str } // A candidate prop in the world for tree strike queries.
TreeCandidate<'a>::new(chunk: IVec2, index: usize, position: Vec3, model: &'a str) -> Self
TreeCandidate<'a>::tree_id(&self) -> String // Stable tree identifier matching `TreeFelling.IdOf` in Godot.
pub fn is_tree_kind(kind: &str) -> bool // True for tree props (model names start with "tree" or "pine_").
pub fn tree_id(chunk: IVec2, index: usize) -> String // Generates a stable tree identifier from chunk coordinate and prop index.
pub fn parse_tree_id(id: &str) -> Option<(IVec2, usize)> // Parses a stable tree identifier back into chunk coordinates and prop index.
pub fn find_tree_strike<'a>(origin: Vec3, forward: Vec3, range: f32, arc_deg: f32, candidates: impl IntoIterator<Item = TreeCandidate<'a>>,) -> Option<TreeHit> // Finds the nearest tree within the swing arc and range.

game_player/src/vault.rs
pub struct VaultConfig { version: u32, probe_distance: f32, min_height: f32, max_height: f32, step_over_max_height: f32, max_thickness: f32, landing_distance: f32, max_landing_drop: f32, clearance_above: f32, top_lift: f32, min_forward_input: f32, vault_seconds: f32, step_over_seconds: f32, speed_after: f32 } // Tuning parameters for vaulting over low walls and fences.
VaultConfig::from_json(s: &str) -> Result<Self, String> // Parses a vault configuration from a JSON string.
VaultConfig::from_repo() -> Result<Self, String> // Loads `data/vault.json` from the repository root.
pub enum VaultKind { StepOver, Vault } // Which animation and duration to use for a vault.
VaultKind::clip(self) -> &'static str // Full-body animation clip name for this vault kind.
pub struct VaultPlan { kind: VaultKind, start: Vec3, top: Vec3, land: Vec3, seconds: f32 } // Scripted vault trajectory computed by `find_vault`.
pub fn find_vault(physics: &PhysicsWorld, feet: Vec3, forward: Vec3, cfg: &VaultConfig,) -> Option<VaultPlan> // Pure probe: returns a plan if a vaultable obstacle is straight ahead of `feet` along `forward` (unit, flat).
pub struct VaultState { plan: Option<VaultPlan>, elapsed: f32, forward: Vec3, speed_after: f32 } // Active vault movement state for the player.
VaultState::is_active(&self) -> bool // True while a scripted vault is in progress.
VaultState::try_start(&mut self, player: &mut Player, physics: &PhysicsWorld, forward_input: f32, cfg: &VaultConfig,) -> Option<&'static str> // Starts a vault if allowed: on_floor, not crouching, not in deep water,
VaultState::step(&mut self, player: &mut Player, dt: f32) -> bool // Moves the player along the path. Returns true while still vaulting.
VaultState::cancel(&mut self) // Aborts any active vault immediately.

game_player/src/vault/probes.rs

game_player/src/vehicles/armor/config.rs
pub struct ArmorUpgradeDef { name: String, item: String, model: String, offset: [f32; 3], ram_damage_mul: f32, ram_car_damage_mul: f32, zombie_grab_mul: f32, trunk_slots: usize, trunk_weight_kg: f32, fuel_litres: f32, max_hp_mul: f32, top_speed_mul: f32, accel_mul: f32, description: String } // One bolt-on upgrade: the item that fits it, where its model sits, and what it changes.
pub struct VehicleArmorConfig { fit_reach_m: f32, upgrades: BTreeMap<String, ArmorUpgradeDef> } // Everything in `data/vehicle_armor.json`.
VehicleArmorConfig::from_json(text: &str) -> Result<Self, String>
VehicleArmorConfig::load(path: &Path) -> Result<Self, String>
VehicleArmorConfig::from_repo() -> Result<Self, String>
VehicleArmorConfig::shared() -> &'static Self // The shared config, read from the repo once (defaults when the file is missing).
VehicleArmorConfig::upgrade(&self, kind: ArmorKind) -> ArmorUpgradeDef // One upgrade's numbers (the code default when the data file misses it).
VehicleArmorConfig::item(&self, kind: ArmorKind) -> String // The item that fits one upgrade.

game_player/src/vehicles/armor/effects.rs
pub struct ArmorEffects { ram_damage_mul: f32, ram_car_damage_mul: f32, zombie_grab_mul: f32, trunk_slots: usize, trunk_weight_kg: f32, fuel_litres: f32, max_hp_mul: f32, top_speed_mul: f32, accel_mul: f32 } // The combined effects of every fitted armor piece.
ArmorEffects::is_armored(&self) -> bool // True when any piece changes a number (a bare car skips the extra work).
ArmorEffects::max_hp(&self, base: f32) -> f32 // The maximum HP for a base value with this armor.
ArmorEffects::fuel_capacity(&self, base: f32) -> f32 // The fuel capacity for a base value with this armor.
pub fn armor_effects(armor: &VehicleArmor) -> ArmorEffects // The effects using the shared config from `data/vehicle_armor.json`.
pub fn armor_effects_with(armor: &VehicleArmor, cfg: &VehicleArmorConfig) -> ArmorEffects // The effects using an explicit config (tests, tools).

game_player/src/vehicles/armor/mod.rs

game_player/src/vehicles/armor/state.rs
pub const ARMOR_COUNT: usize // How many bolt-on armor pieces a car can have.
pub enum ArmorKind { Bullbar, WindowCages, RoofRack, FuelTank, Plates } // One bolt-on car armor piece.
ArmorKind::index(self) -> usize
ArmorKind::id(self) -> &'static str // The data and save id, such as `"window_cages"`.
ArmorKind::name(self) -> &'static str // The short label the vehicle bay shows.
ArmorKind::from_id(id: &str) -> Option<Self>
pub struct VehicleArmor { fitted: [bool; ARMOR_COUNT] } // Which armor pieces one car has fitted.
VehicleArmor::new() -> Self // No armor fitted.
VehicleArmor::is_fitted(&self, kind: ArmorKind) -> bool
VehicleArmor::set(&mut self, kind: ArmorKind, on: bool) -> bool // Turns one piece on or off. Returns false when it was already in that state.
VehicleArmor::fit(&mut self, kind: ArmorKind) -> bool // Fits one piece. Returns false when it was already fitted.
VehicleArmor::remove(&mut self, kind: ArmorKind) -> bool // Takes one piece off. Returns false when it was not fitted.
VehicleArmor::fit_item(&mut self, kind: ArmorKind, inventory: &mut Inventory, cfg: &VehicleArmorConfig,) -> bool // Uses the upgrade's item from the bag to fit it. Returns false when already fitted
VehicleArmor::fitted_count(&self) -> usize
VehicleArmor::fitted(&self) -> impl Iterator<Item = ArmorKind> + '_ // Every fitted piece, in [`ArmorKind::ALL`] order.
VehicleArmor::effects(&self) -> ArmorEffects // What the fitted pieces do to the car, using the shared config.
VehicleArmor::to_save(&self) -> Value // The save value: the ids of the fitted pieces (an old save has no key at all).
VehicleArmor::from_save(&mut self, value: &Value) // Restores from a save value. An empty or unknown value leaves the car bare.

game_player/src/vehicles/bike.rs
pub struct PaintJob { id: String, name: String, model: String, bike_modding_level: u32 } // One paint job from `data/motorbike.json` `paintJobs`.
pub struct BikeModels { wheel_front: String, wheel_rear: String, wreck: String } // The wheel and wreck models of `data/motorbike.json` `models`.
pub struct BikeSpawn { count: usize, offset: [f32; 2], spacing_m: f32, fuel_fraction: f32, paints: Vec<String> } // Where the starter bikes appear (`data/motorbike.json` `spawn`, V1).
pub struct BikeMotionData { reverse_speed_kmh: f32, coast_mps2: f32, steer_rate: f32, wheel_radius_m: f32 } // Extra motion numbers (`data/motorbike.json` `motion`, V1).
pub struct BikeConfig { mass: f32, top_speed_kmh: f32, acceleration_mps2: f32, brake_mps2: f32, lean_max_deg: f32, lean_rate_deg_per_sec: f32, turn_rate_deg_per_sec: f32, wheelie_torque: f32, crash_speed_kmh: f32, health: f32, fuel_litres: f32, fuel_per_km: f32, rider_seat_height: f32, models: BikeModels, paint_jobs: Vec<PaintJob>, spawn: BikeSpawn, motion: BikeMotionData, mount_sec: f32, mount_arc_m: f32 } // Everything in `data/motorbike.json` the game reads.
BikeConfig::from_json(text: &str) -> Result<Self, String>
BikeConfig::from_repo() -> Result<Self, String>
BikeConfig::motion_config(&self) -> BikeMotionConfig // The motion numbers, converted to metres and radians.
BikeConfig::paint_model(&self, paint: &str) -> &str // The pack model of a paint job id (the default livery when unknown).
BikeConfig::spawn_paint(&self, i: usize) -> &str // The paint job for bike number `i` of the spawn list.
pub struct BikeStepEvents { engine_on: bool, out_of_fuel: bool, moved_m: f32, speed_kmh: f32 } // What one bike step produced.
pub struct BikeDrawState { id: String, model_name: String, world_matrix: Mat4, wheel_front: Mat4, wheel_rear: Mat4, driven: bool, is_wrecked: bool } // The visual draw state of one motorbike for the renderer.
pub struct Bike { id: String, paint: String, motion: BikeMotion, tank: CarFuel, condition: CarHealth, driven: bool, crashed: bool } // One motorbike in the world.
Bike::new(id: impl Into<String>, paint: impl Into<String>, cfg: &BikeConfig) -> Self
Bike::position(&self) -> Vec3
Bike::yaw(&self) -> f32
Bike::forward(&self) -> Vec3
Bike::speed(&self) -> f32
Bike::speed_kmh(&self) -> f32
Bike::is_driven(&self) -> bool
Bike::set_driven(&mut self, driven: bool)
Bike::step(&mut self, dt: f32, input: Option<&BikeInput>, ground_y: f32, cfg: &BikeConfig,) -> BikeStepEvents // One step: the motion math, then fuel burned in litres per metre.
Bike::bump(&mut self) // A soft hit: the bike loses most of its speed but stays up.
Bike::crash(&mut self, cfg: &BikeConfig) -> f32 // A hard hit: damage, the bike stops and the rider is off (V1 crash = fall off).
Bike::exit_spot(&self, ground: impl Fn(f32, f32) -> f32) -> Vec3 // Where the rider stands after getting off: the left side, on the ground.
Bike::part_statuses(&self) -> Vec<PartStatus> // One row per part for the inspect panel.
Bike::use_part_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> // Uses a part item from the bag on one part.
Bike::draw_state(&self, cfg: &BikeConfig) -> BikeDrawState
Bike::rider_world(&self) -> Mat4 // The rider's world matrix on the bike (root at the footpegs, like the car's seat).
Bike::to_record(&self) -> serde_json::Value
Bike::apply_record(&mut self, record: &serde_json::Value)

game_player/src/vehicles/bike/motion.rs
pub struct BikeInput { throttle: f32, brake: f32, steer: f32 } // One frame of rider input. Same shape as the car's, so the car keys drive the bike too.
pub struct BikeMotion { position: Vec3, yaw: f32, speed: f32, steer: f32, lean: f32, wheel_spin: f32 } // The moving part of a motorbike: where it is, which way it faces, how fast and how far it leans.
BikeMotion::forward(&self) -> Vec3 // Flat unit heading on XZ.
BikeMotion::speed_kmh(&self) -> f32 // How fast it is going, always positive (km/h).
pub struct BikeMotionConfig { top_speed_mps: f32, reverse_speed_mps: f32, accel_mps2: f32, brake_mps2: f32, coast_mps2: f32, turn_rate_rad: f32, steer_rate: f32, lean_max_rad: f32, lean_rate: f32, lean_speed_ref: f32, wheel_radius: f32, crash_speed_kmh: f32 } // The numbers of `data/motorbike.json` the motion math needs, in metres and radians.
pub struct BikeMotionStep { moved_m: f32, speed_kmh: f32 } // What one motion step did.
pub fn step_motion(motion: &mut BikeMotion, input: &BikeInput, cfg: &BikeMotionConfig, ground_y: f32, dt: f32,) -> BikeMotionStep // Advances the bike by `dt` seconds and puts it on the ground at `ground_y`.
pub fn crash_hard(speed_kmh: f32, cfg: &BikeMotionConfig) -> bool // True when a hit at this speed throws the rider off (`crashSpeedKmh` in `data/motorbike.json`).
pub fn fall_off_damage(speed_kmh: f32, cfg: &BikeMotionConfig) -> f32 // Damage the rider takes when thrown off at `speed_kmh`: none below the crash speed, then more.

game_player/src/vehicles/bike/mount.rs
pub const SEAT_LIFT_M: f32 // The seat sits this much above the bike's root (the player's feet).
pub struct BikeMount { elapsed: f32, total: f32, from: Vec3, from_yaw: f32 } // One getting-on in progress: where the rider started and how long it takes.
BikeMount::new(from: Vec3, from_yaw: f32, total: f32) -> Self
BikeMount::tick(&mut self, dt: f32) -> bool // Moves the timer on by `dt`. Returns true once the mount is finished.
BikeMount::progress(&self) -> f32 // 0 at the start, 1 when the rider is on the seat.
pub fn mount_progress(elapsed: f32, total: f32) -> f32 // Share of a mount done, clamped to 0..1. A zero-length mount is already done.
pub fn mount_position(from: Vec3, to: Vec3, s: f32, arc_m: f32) -> Vec3 // The rider's foot position on the way up: eased from `from` to `to`, with an arc of `arc_m`.
pub fn mount_yaw(from: f32, to: f32, s: f32) -> f32 // Turns from `from` to `to` by the short way round (radians).
pub fn mount_rider_world(m: &BikeMount, bike_pos: Vec3, bike_yaw: f32, arc_m: f32) -> Mat4 // The rider's root matrix during the mount, same layout as the seated `rider_world`.

game_player/src/vehicles/bikes.rs
pub const ENTER_REACH_M: f32 // How far the player can be from a bike and still get on.
pub struct BikeFrame { ridden_bike_id: Option<String>, speed_kmh: f32 } // What one update produced for the ridden bike (HUD and camera).
pub struct Bikes { config: BikeConfig, seed: i32, live: HashMap<String, Bike>, ridden_bike_id: Option<String>, mount: Option<BikeMount> } // Owns every motorbike.
Bikes::new(config: BikeConfig) -> Self
Bikes::from_repo() -> Result<Self, String>
Bikes::has_bike(&self, id: &str) -> bool
Bikes::count(&self) -> usize
Bikes::get(&self, id: &str) -> Option<&Bike>
Bikes::get_mut(&mut self, id: &str) -> Option<&mut Bike>
Bikes::live(&self) -> impl Iterator<Item = &Bike>
Bikes::spawn_bike(&mut self, id: &str, paint: &str, at: Vec3, yaw: f32, fuel: f32, health: f32,) -> &mut Bike // Adds a bike (or replaces the one with this id) and returns it.
Bikes::nearest_in_reach(&self, player_pos: Vec3, facing: Vec3, reach: f32) -> Option<&Bike> // The nearest bike in reach the player faces, if any.
Bikes::try_enter(&mut self, player_pos: Vec3, facing: Vec3) -> Option<String> // Gets on the nearest bike in reach. Returns its id.
Bikes::start_mount(&mut self, from: Vec3, from_yaw: f32) // Starts the getting-on timer from where the player stands (`from`, facing `from_yaw`).
Bikes::dismount(&mut self, ground: impl Fn(f32, f32) -> f32) -> Option<(String, Vec3)> // Gets off the ridden bike; returns the id and where the rider stands.
Bikes::update(&mut self, dt: f32, input: &CarInput, ground: impl Fn(f32, f32) -> f32,) -> BikeFrame // Advances every bike by one frame; only the ridden one takes the input.
Bikes::crash_ridden(&mut self, ground: impl Fn(f32, f32) -> f32) -> Option<(Vec3, f32)> // Throws the rider off the ridden bike after a hard hit; returns the standing spot and
Bikes::refuel(&mut self, id: &str, inventory: &mut Inventory) -> bool // Pours a fuel can into the bike.
Bikes::repair(&mut self, id: &str, inventory: &mut Inventory) -> bool // Repairs a bike with one scrap metal from the bag (+50 HP); revives wrecks.
Bikes::draw_states(&self) -> Vec<BikeDrawState>
Bikes::camera_target(&self) -> Option<(Vec3, Quat, f32, u128)> // The ridden bike's camera target: position, rotation, speed (km/h) and physics tag.
Bikes::to_save(&self) -> serde_json::Value
Bikes::from_save(&mut self, data: &serde_json::Value)

game_player/src/vehicles/body.rs
pub const HUB_REST: [Vec3 // Hub rest positions in car local space (FL, FR, RL, RR), matching VEHICLE_CONTRACT.md and CarModel.cs.
pub struct CarBody { position: Vec3, rotation: Quat, linear_velocity: Vec3, angular_velocity: Vec3, compression: [f32; 4], steer_angle: f32, grounded: bool, self_tag: u128, last_impact_speed: f32 } // Rigid body physics simulation for the car (port of CarDrive.cs and RigidBody3D setup).
CarBody::new(position: Vec3, rotation: Quat) -> Self
CarBody::forward_speed(&self) -> f32
CarBody::speed_kmh(&self) -> f32
CarBody::is_flipped(&self) -> bool // True when the vehicle is rolled past ~75 degrees or upside-down.
CarBody::recover_flip(&mut self) // Rights an overturned vehicle in place while preserving its forward heading.
CarBody::update(&mut self, dt: f32, controls: &CarControls, engine_on: bool, cfg: &VehicleConfigData, physics: &PhysicsWorld,) // Advances the body physics by dt, breaking into 1/60s sub-steps.

game_player/src/vehicles/body/obstacles.rs

game_player/src/vehicles/body/substep.rs

game_player/src/vehicles/body/substep/drive.rs

game_player/src/vehicles/body/substep/motion.rs

game_player/src/vehicles/body/substep/wheel.rs

game_player/src/vehicles/camera.rs
pub const MIN_DISTANCE: f32
pub const ORBIT_MOUSE_RAD_PER_PIXEL: f32
pub enum CarCameraMode { Chase, Close, Hood } // Camera mode while driving: chase camera, tight trail view, or hood-mounted view.
CarCameraMode::next(self) -> Self
CarCameraMode::label(self) -> &'static str
pub struct CarCameraOutput { eye: Vec3, target: Vec3, fov_y_deg: f32 } // Solved camera pose produced by `CarCamera::step_drive`.
pub struct CarCamera { mode: CarCameraMode, active: bool, snap: bool, yaw_offset: f32, pitch: f32, idle_orbit_timer: f32, current_eye: Vec3, current_target: Vec3, current_fov: f32, shake: f32, shake_phase: f32, bike: bool } // Driver camera follow math (port of scripts/Vehicles/CarCamera.cs).
CarCamera::new() -> Self
CarCamera::mode(&self) -> CarCameraMode
CarCamera::is_hood(&self) -> bool
CarCamera::is_active(&self) -> bool
CarCamera::activate(&mut self)
CarCamera::deactivate(&mut self)
CarCamera::cycle_mode(&mut self) -> CarCameraMode
CarCamera::orbit(&mut self, relative_pixels: Vec2)
CarCamera::set_orbit_yaw(&mut self, yaw: f32) // Turns the camera around the car by `yaw` radians (test screenshots, `--car-yaw`).
CarCamera::set_bike(&mut self, bike: bool) // Motorbike (closer chase view) or car.
CarCamera::add_shake(&mut self, amount: f32)
CarCamera::step_drive(&mut self, dt: f32, car_pos: Vec3, car_rot: Quat, speed_kmh: f32, car_tag: u128, physics: &PhysicsWorld,) -> CarCameraOutput // Advances the camera position for this frame.

game_player/src/vehicles/camera/view.rs

game_player/src/vehicles/car.rs
pub const VISUAL_WHEEL_RADIUS: f32 // Radius of the wheel `.glb` the renderer draws (the 4x4's chunky off-road tyre).
pub const NOISE_INTERVAL: f32
pub const REAR_HITCH_M: f32 // Distance from the car centre to the rear hitch point where a trailer hooks on.
pub struct CarDrawState { id: String, colour: String, model_name: String, world_matrix: Mat4, wheel_matrices: [Mat4; 4], door_open: f32, trunk_open: f32, lights_on: bool, braking: bool, reversing: bool, engine_on: bool, engine_rpm: f32, health_fraction: f32, is_wrecked: bool, armor_parts: Vec<(String, Mat4)> } // Visual draw state of a car for the engine renderer.
pub struct CarStepEvents { noise_made: Option<(Vec3, f32)>, honk: bool, engine_rpm: f32, crash_intensity: f32, flip_recovered: bool } // Events produced by a car step.
pub struct Car { id: String, colour: String, body: CarBody, tank: CarFuel, condition: CarHealth, trunk: Inventory, controls: CarControls, lights_on: bool, spin: [f32; 4], driven: bool, driver_id: Option<u64>, door_open: f32, door_hold_timer: f32, trunk_open: f32, trunk_target_open: bool, braking: bool, reversing: bool, engine_on: bool, engine_rpm: f32, noise_timer: f32, manual_lights: Option<bool>, salvaged: bool, stall_left: f32, stall_timer: f32, stall_roll: u32, armor: VehicleArmor, base_health: f32, base_tank_litres: f32, base_trunk_slots: usize, base_trunk_weight: f32 } // A drivable car entity (port of scripts/Vehicles/Car.cs).
Car::new(id: impl Into<String>, colour: impl Into<String>, cfg: &VehicleConfigData) -> Self
Car::is_driven(&self) -> bool
Car::flat_forward(&self) -> Vec3 // The car's forward direction flattened onto the ground plane.
Car::flat_yaw(&self) -> f32 // The car's heading on the ground plane (the player's yaw convention: forward is `(-sin, -cos)`).
Car::rear_hitch(&self) -> Vec3 // The rear hitch point a car trailer couples to.
Car::set_driven(&mut self, driven: bool)
Car::is_engine_on(&self) -> bool
Car::speed_kmh(&self) -> f32
Car::forward_speed(&self) -> f32
Car::damage_box(&self, cfg: &VehicleConfigData) -> CarDamageBox
Car::compression(&self, wheel: usize) -> f32
Car::is_grounded(&self) -> bool
Car::exit_left_local(&self) -> Vec3
Car::can_salvage(&self) -> bool // True when this car is a wreck that has not been stripped for parts (V3).
Car::mark_salvaged(&mut self) // Marks a wreck as stripped so it gives no more parts.
Car::part_statuses(&self) -> Vec<PartStatus> // One row per part for the hood inspect panel.
Car::use_part_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> // Uses a part item from the bag on one part.
Car::armor_effects(&self) -> ArmorEffects // The armor's combined effects (ram, grabs, storage, fuel, hull, speed).
Car::fit_armor(&mut self, kind: ArmorKind, inventory: &mut Inventory) -> bool // Fits one armor piece from the bag at the vehicle bay. Returns true when it was fitted.
Car::step(&mut self, dt: f32, input: Option<&CarInput>, is_night: bool, cfg: &VehicleConfigData, physics: &PhysicsWorld,) -> CarStepEvents // Advance car logic and physics for one step.
Car::to_record(&self) -> serde_json::Value
Car::apply_record(&mut self, record: &serde_json::Value)
Car::draw_state(&self) -> CarDrawState
pub fn car_tag(id: &str) -> u128 // The physics tag of a car's parked box: a stable non-zero hash of its id (FNV-1a).

game_player/src/vehicles/car/step.rs

game_player/src/vehicles/config.rs
pub struct VehicleConfigData { mass: f32, engine_force: f32, reverse_force: f32, brake_force: f32, top_speed_kmh: f32, reverse_top_kmh: f32, max_steer_rad: f32, steer_speed_rad: f32, suspension_rest: f32, suspension_travel: f32, spring_stiffness: f32, spring_damping: f32, grip_mu: f32, handbrake_grip: f32, tank_litres: f32, fuel_can_litres: f32, litres_per_metre_cruise: f32, litres_per_metre_full_throttle: f32, health: f32, run_over_min_kmh: f32, run_over_damage_per_kmh: f32, run_over_car_damage: f32, run_over_knockback_mps: f32, run_over_knockback_per_kmh: f32, run_over_knock_up_base: f32, run_over_knock_up_per_kmh: f32, run_over_knock_up_max: f32, hit_half_width: f32, hit_front: f32, hit_back: f32, noise_radius_idle: f32, noise_radius_full: f32, horn_radius: f32, exit_max_kmh: f32, trunk_slots: usize, trunk_max_weight: f32, spawn_chance: f32, spawn_buildings: Vec<String>, spawn_fuel_min_frac: f32, spawn_fuel_max_frac: f32, camp_fuel_frac: f32, camp_colour: String, colours: Vec<String>, zombie_hit_damage: f32, zombie_hit_seconds: f32, zombie_hit_reach: f32, car_half_width: f32, car_half_height: f32, car_half_length: f32, max_ground_spread_m: f32, body: VehicleBodyConfig } // Shape of data/vehicles.json (port of scripts/Vehicles/VehicleConfigData.cs).
pub struct VehicleBodyConfig { anti_roll_stiffness: f32, front_grip: f32, rear_grip: f32, parked_hold_damping: f32, low_speed_lateral_damping: f32, slip_stiffness: f32, slip_min_speed: f32, lateral_no_flip_frac: f32, brake_cap_frac: f32, friction_circle_scale: f32, aero_drag: f32, angular_damping_grounded: f32, angular_damping_airborne: f32, inertia_width: f32, inertia_height: f32, inertia_depth: f32 } // Car rigid-body tuning block loaded from `data/vehicles.json` `"body"`.
VehicleConfigData::from_json(json: &str) -> Result<Self, String>
VehicleConfigData::from_file(path: &Path) -> Result<Self, String>
VehicleConfigData::from_repo() -> Result<Self, String>
VehicleConfigData::car_half_size(&self) -> glam::Vec3
VehicleConfigData::validate(&self) -> Result<(), String>

game_player/src/vehicles/controls.rs
pub struct CarControls { throttle: f32, brake: f32, steer: f32, handbrake: bool } // What the driver asks the car to do this physics step (port of scripts/Vehicles/CarControls.cs).
CarControls::clear(&mut self)
pub struct CarInput { throttle: f32, brake: f32, steer: f32, handbrake: bool, horn: bool, lights_toggle: bool, flip_recover: bool } // Raw player input for driving a car from the game loop.
CarInput::to_controls(&self) -> CarControls

game_player/src/vehicles/fuel.rs
pub struct CarFuel { capacity: f32, litres: f32 } // The petrol tank: litres in, litres out (port of scripts/Vehicles/CarFuel.cs).
CarFuel::new(capacity: f32) -> Self
CarFuel::capacity(&self) -> f32
CarFuel::set_capacity(&mut self, capacity: f32) // Changes the tank size (extra fuel tank armor); the litres inside are kept, capped.
CarFuel::litres(&self) -> f32
CarFuel::is_empty(&self) -> bool
CarFuel::fraction(&self) -> f32
CarFuel::add(&mut self, litres: f32) -> f32
CarFuel::burn(&mut self, litres: f32)
CarFuel::set(&mut self, litres: f32)

game_player/src/vehicles/health.rs
pub struct CarHealth { max: f32, current: f32, parts: VehicleParts } // The car's hit points (port of scripts/Vehicles/CarHealth.cs), plus its wear parts.
CarHealth::new(max: f32) -> Self
CarHealth::max(&self) -> f32
CarHealth::current(&self) -> f32
CarHealth::is_wrecked(&self) -> bool
CarHealth::fraction(&self) -> f32
CarHealth::damage(&mut self, amount: f32)
CarHealth::set(&mut self, value: f32)
CarHealth::set_max(&mut self, max: f32) // Changes the maximum HP (armor plates) keeping the damage taken the same.
CarHealth::repair(&mut self, amount: f32) -> f32
CarHealth::parts(&self) -> &VehicleParts // The five wear parts (engine, battery, tires, fuel tank, chassis).
CarHealth::drive_effects(&self) -> DriveEffects // What the part health does to driving.
CarHealth::can_start(&self) -> bool // False when the battery is dead: the engine will not start.
CarHealth::part_statuses(&self) -> Vec<PartStatus> // One row per part for the inspect panel.
CarHealth::use_part_item(&mut self, kind: PartKind, inventory: &mut Inventory,) -> Option<PartRepair> // Uses a part item from the bag on one part.
CarHealth::parts_to_save(&self) -> Value // The parts as a save value (stored with the vehicle).
CarHealth::parts_from_save(&mut self, value: &Value) // Restores parts from a save value; old saves without parts stay like new.

game_player/src/vehicles/manager.rs
pub struct CarFrame { driven_car_id: Option<String>, speed_kmh: f32, engine_rpm: f32, crash: bool, crash_intensity: f32, flip_recovered: bool, horn: bool, noise_events: Vec<(Vec3, f32)> } // Output frame data from Cars::update for driving audio and game events.
pub struct Cars { config: VehicleConfigData, seed: i32, records: HashMap<String, serde_json::Value>, live: HashMap<String, Car>, run_over_tracker: CarRunOver, driven_car_id: Option<String>, is_night: bool, last_crash_time: f32, checked_poi_chunks: HashSet<IVec2> } // Owns and manages all vehicles in the world (port of scripts/Vehicles/CarManager.cs).
Cars::new(config: VehicleConfigData) -> Self
Cars::from_repo() -> Result<Self, String>
Cars::config(&self) -> &VehicleConfigData
Cars::has_record(&self, id: &str) -> bool
Cars::live_count(&self) -> usize
Cars::live_cars(&self) -> impl Iterator<Item = &Car>
Cars::live_cars_mut(&mut self) -> impl Iterator<Item = &mut Car>
Cars::get(&self, id: &str) -> Option<&Car>
Cars::get_mut(&mut self, id: &str) -> Option<&mut Car>
Cars::driven_car(&self) -> Option<&Car>
Cars::spawn_car(&mut self, id: &str, colour: &str, at: Vec3, yaw: f32, fuel: f32, health: f32,) -> &mut Car
Cars::respawn_chunk(&mut self, coord: IVec2)
Cars::store_chunk(&mut self, coord: IVec2)
Cars::update(&mut self, dt: f32, input: &CarInput, physics: &PhysicsWorld) -> CarFrame // Advances simulation for all live cars and steps the driven car with player input.
Cars::try_enter(&mut self, player_pos: Vec3, facing: Vec3) -> Option<String> // Attempts to enter the nearest available car within 3.5 m.
Cars::exit(&mut self, car_id: &str, physics: &PhysicsWorld) -> Vec3 // Exits the car and calculates the player exit ground spot.
Cars::run_over(&mut self, targets: &[(u64, Vec3)]) -> Vec<(u64, DamageInfo, Vec3)> // Checks moving cars against targets (zombies/animals) for collisions.
Cars::repair(&mut self, car_id: &str, inventory: &mut Inventory) -> bool // Repairs a car with one scrap_metal from the bag (+50 HP); revives wrecked cars.
Cars::repair_with_parts(&mut self, car_id: &str, inventory: &mut Inventory) -> bool // Repairs a car with one `car_parts` from the bag (+150 HP); revives wrecked cars.
Cars::fit_armor(&mut self, car_id: &str, kind: ArmorKind, inventory: &mut Inventory,) -> bool // Fits one bolt-on armor piece on a car from the bag (V2). Returns true when fitted.
Cars::damage_boxes(&self) -> Vec<CarDamageBox> // Returns damage bounding boxes for all live cars.
Cars::apply_zombie_damage(&mut self, zombie_positions: &[Vec3], dt: f32) -> Vec<(String, f32)> // Evaluates damage from attacking/chasing zombies to all live cars.
Cars::refuel(&mut self, car_id: &str, inventory: &mut Inventory) -> bool // Pours a fuel_can item into the car's tank.
Cars::draw_states(&self) -> Vec<CarDrawState>
Cars::to_save(&self) -> serde_json::Value // Serializes cars data matching Godot CarManager.cs Save (system id "cars").
Cars::from_save(&mut self, data: &serde_json::Value) // Deserializes cars data matching Godot CarManager.cs Load.

game_player/src/vehicles/mod.rs
pub mod poi_cars
pub mod spawn_rules

game_player/src/vehicles/parts/config.rs
pub struct EngineTuning { item: String, patch_item: String, patch_amount: f32, low_at: f32, min_speed_mul: f32, stall_below: f32, stall_chance_per_sec: f32 } // Engine wear: power loss, stalls and the items that fix it.
pub struct BatteryTuning { item: String, dead_below: f32 } // Battery: a dead one means the engine will not start.
pub struct TireTuning { item: String, flat_below: f32, min_grip_mul: f32 } // Tires: flat ones lose grip.
pub struct FuelTankTuning { item: String, leak_below: f32, max_leak_litres_per_sec: f32 } // Fuel tank: a damaged one leaks petrol.
pub struct ChassisTuning { item: String, min_speed_mul: f32 } // Chassis: a bent one costs top speed.
pub struct SalvageDropDef { part: String, item: String, chance: f32, min: u32, max: u32 } // One item a wreck can give when salvaged.
pub struct SalvageTuning { base_seconds: f32, mechanics_speedup_per_level: f32, max_speedup: f32, min_seconds: f32, drops: Vec<SalvageDropDef> } // How long a salvage takes and what a wreck gives.
pub struct VehiclePartsConfig { engine: EngineTuning, battery: BatteryTuning, tires: TireTuning, fuel_tank: FuelTankTuning, chassis: ChassisTuning, salvage: SalvageTuning, inspect_reach_m: f32 } // Everything in `data/vehicle_parts.json`.
VehiclePartsConfig::from_json(text: &str) -> Result<Self, String>
VehiclePartsConfig::load(path: &Path) -> Result<Self, String>
VehiclePartsConfig::from_repo() -> Result<Self, String>
VehiclePartsConfig::shared() -> &'static Self // The shared config, read from the repo once (defaults when the file is missing).
VehiclePartsConfig::item(&self, kind: PartKind) -> &str // The item that fully replaces one part.
VehiclePartsConfig::patch_item(&self, kind: PartKind) -> Option<&str> // The cheaper patch item of one part, when it has one.

game_player/src/vehicles/parts/effects.rs
pub struct DriveEffects { top_speed_mul: f32, accel_mul: f32, can_start: bool, grip_mul: f32, fuel_leak_lps: f32, stall_chance_per_sec: f32 } // The driving effects of the current part health.
DriveEffects::is_impaired(&self) -> bool // True when any part changes the drive (so callers can skip the extra work).
pub fn drive_effects(parts: &VehicleParts) -> DriveEffects // The effects using the shared config from `data/vehicle_parts.json`.
pub fn drive_effects_with(parts: &VehicleParts, cfg: &VehiclePartsConfig) -> DriveEffects // The effects using an explicit config (tests, tools).

game_player/src/vehicles/parts/mod.rs

game_player/src/vehicles/parts/salvage.rs
pub struct SalvagedItem { item: String, count: u32 } // One item a salvage gives.
pub struct SalvagePlan { seconds: f32, items: Vec<SalvagedItem> } // What stripping one wreck gives and how long it takes.
pub fn salvage_seconds(cfg: &VehiclePartsConfig, mechanics_level: u32) -> f32 // Seconds to strip a wreck. The Mechanics skill speeds it up, down to a floor.
pub fn salvage_loot(seed: i32, car_id: &str, cfg: &VehiclePartsConfig) -> Vec<SalvagedItem> // The items a wreck gives: one deterministic roll per drop, so the same wreck always
pub fn salvage_plan(seed: i32, car_id: &str, mechanics_level: u32, cfg: &VehiclePartsConfig,) -> SalvagePlan // The full salvage plan for one wreck.
pub enum SalvageTick { Idle, Held, Completed, Cancelled } // What one tick of a held salvage did.
pub struct SalvageHold { car_id: String, elapsed: f32 } // A held-E salvage timer. The game creates one when the player starts stripping a wreck
SalvageHold::new(car_id: impl Into<String>) -> Self
SalvageHold::car_id(&self) -> &str
SalvageHold::elapsed(&self) -> f32
SalvageHold::progress(&self, needed: f32) -> f32 // Progress 0..1 for the given needed time.
SalvageHold::tick(&mut self, dt: f32, held: bool, needed: f32) -> SalvageTick // Advances by `dt` while `held`. Releases reset the timer.

game_player/src/vehicles/parts/state.rs
pub const PART_COUNT: usize // How many wear parts a vehicle has.
pub enum PartKind { Engine, Battery, Tires, FuelTank, Chassis } // One wear part of a car or bike.
PartKind::index(self) -> usize
PartKind::id(self) -> &'static str // The data and save id, such as `"fuel_tank"`.
PartKind::name(self) -> &'static str // The short label the inspect panel shows.
PartKind::from_id(id: &str) -> Option<Self>
pub struct VehicleParts { health: [f32; PART_COUNT] } // Health of every wear part, as fractions 0..1.
VehicleParts::new() -> Self // Every part new.
VehicleParts::from_values(values: [f32 // Parts with explicit health fractions (clamped to 0..1).
VehicleParts::get(&self, kind: PartKind) -> f32
VehicleParts::set(&mut self, kind: PartKind, value: f32)
VehicleParts::all(&self) -> [f32 // Every part's health, in [`PartKind::ALL`] order.
VehicleParts::average(&self) -> f32
VehicleParts::is_broken(&self, kind: PartKind) -> bool
VehicleParts::damage(&mut self, kind: PartKind, amount: f32) // Takes `amount` (a fraction) off one part.
VehicleParts::damage_spread(&mut self, amount: f32) // Spreads a hit over the chassis and one other part, so all parts wear over time.
VehicleParts::repair_worst(&mut self, amount: f32) -> f32 // Puts `amount` back into the worst part. Returns how much was restored.
VehicleParts::worst_kind(&self) -> Option<PartKind> // The part with the least health (ties go to the earlier part).
VehicleParts::worst(&self) -> f32 // The worst part's health.
VehicleParts::replace(&mut self, kind: PartKind) -> bool // Puts a part back to new. Returns false when it was already full.
VehicleParts::use_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> // Uses a part item from the bag on `kind`: the full part item first, then a patch item.
VehicleParts::to_save(&self) -> Value // The save value: one health number per part id.
VehicleParts::from_save(&mut self, value: &Value) // Restores from a save value. Missing parts stay as they are (old saves stay full).
VehicleParts::statuses(&self) -> Vec<PartStatus> // One row per part for the inspect panel.
pub struct PartStatus { kind: PartKind, name: &'static str, fraction: f32, item: String, patch_item: Option<String>, label: &'static str } // One part row for the inspect panel.
PartStatus::needs_work(&self) -> bool // True when the part is worn enough to be worth replacing.
pub struct PartRepair { part: PartKind, item: String, restored: f32 } // What one part item did.

game_player/src/vehicles/poi_cars.rs
pub const FOOTPRINT_PAD_M: f32 // Extra room kept around a parked car when checking its spot (metres).
pub const DROP_HEIGHT_M: f32 // Drop height above the ground when a car is placed (metres).
pub struct SpotSamples { water_in_footprint: bool, in_poi_lot: bool, tree_in_footprint: bool, ground_spread_m: f32 } // What the world says about one candidate spot. All answers are plain values so the rule is testable.
pub fn candidate_parking_spots(poi_xz: Vec2, poi_yaw: f32, half_width: f32, half_depth: f32, gap: f32,) -> [Vec2 // The four parking spots around a building: east (local +x), then west, then local +z, then local -z.
pub fn parked_car_yaw(poi_yaw: f32) -> f32 // Yaw of a car parked beside a building (faces along the wall).
pub fn footprint_samples(spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> [Vec2 // Sample points across a padded car footprint centred on `spot`, facing `car_yaw`:
pub fn car_footprint_corners(spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> [Vec2 // The four padded corners of a car footprint centred on `spot` (same order as `footprint_samples`).
pub fn lot_corners(centre: Vec2, yaw: f32, half_width: f32, half_depth: f32) -> [Vec2 // The four corners of an axis-aligned building lot (no margin) at `centre`, turned by `yaw`.
pub fn convex_overlap(a: &[Vec2], b: &[Vec2]) -> bool // Separating-axis test for two convex quads given as corner lists (any winding).
pub fn point_in_footprint(p: Vec2, spot: Vec2, car_yaw: f32, half_width: f32, half_length: f32) -> bool // True when `p` lies inside the padded car footprint centred on `spot`.
pub fn spot_is_clear(samples: &SpotSamples, max_ground_spread_m: f32) -> bool // A spot is clear when no water, POI lot or tree is in the footprint and the ground is flat enough.
pub fn first_clear_spot(spots: &[Vec2], max_ground_spread_m: f32, check: impl Fn(Vec2) -> SpotSamples,) -> Option<Vec2> // The first of `spots` (in order: east, west, +z, -z) whose samples are clear.
pub fn drop_position(spot: Vec2, ground_y: f32) -> Vec3 // Car drop position: spot on the ground plus the drop height.
super::manager::Cars::ensure_poi_car(&mut self, poi_id: &str, building_id: &str, spot: Vec2, ground_y: f32, poi_yaw: f32, seed: i32,) -> bool // Parks the POI's car at `spot` if the existing spawn roll wants one and none exists yet.
super::manager::Cars::can_salvage(&self, car_id: &str) -> bool // True when this car is a wreck that has not been stripped for parts yet (V3).
super::manager::Cars::salvage_plan(&self, car_id: &str, mechanics_level: u32) -> Option<SalvagePlan> // The parts and time a salvage of `car_id` would give, or `None` when it cannot be salvaged.
super::manager::Cars::salvage_wreck(&mut self, car_id: &str, inventory: &mut Inventory, mechanics_level: u32,) -> Option<SalvagePlan> // Strips a wreck after the hold finished: the parts go into `inventory` and the wreck

game_player/src/vehicles/point.rs
pub enum CarPointKind { Door, Trunk, Fuel } // What an interaction point on a car does (port of scripts/Vehicles/CarPointKind.cs).
pub struct CarPoint { kind: CarPointKind, position: Vec3 } // An interactable spot on a car in local or world space (port of scripts/Vehicles/CarPoint.cs).
CarPoint::new(kind: CarPointKind, position: Vec3) -> Self

game_player/src/vehicles/run_over.rs
pub struct CarRunOver { hits: u32, frame: u64, last_hit_frame: HashMap<u64, u64> } // Hits targets in the car's path (port of scripts/Vehicles/CarRunOver.cs).
CarRunOver::new() -> Self
CarRunOver::hits(&self) -> u32
CarRunOver::step(&mut self, car_pos: Vec3, car_rot: Quat, speed_kmh: f32, is_active: bool, is_wrecked: bool, cfg: &VehicleConfigData, targets: &[(u64, Vec3)],) -> Vec<(u64, DamageInfo, Vec3)> // Checks targets against the car's path, returning hits (entity_id, damage_info, knockback).

game_player/src/vehicles/save.rs
pub const CAR_SYSTEM_ID: &str
pub fn to_save(records: &HashMap<String, serde_json::Value>, live: &HashMap<String, Car>) -> serde_json::Value // Serializes cars data matching Godot CarManager.cs Save (system id "cars").
pub fn from_save(records: &mut HashMap<String, serde_json::Value>, live: &mut HashMap<String, Car>, data: &serde_json::Value,) // Deserializes cars data matching Godot CarManager.cs Load.

game_player/src/vehicles/spawn_rules.rs
pub const CAMP_CAR_ID: &str
pub const SPAWN_SALT: i32
pub const COLOUR_SALT: i32
pub const FUEL_SALT: i32
pub const PARKING_GAP: f32
pub fn stable_hash(text: &str) -> u32 // Stable FNV-1a hash over text, matching Godot C# CarSpawnRules.cs.
pub fn poi_car_id(poi_id: &str) -> String
pub fn car_roll(seed: i32, id: &str, salt: i32) -> f64 // A deterministic number from 0 to 1 for this seed, id and salt.
pub fn wants_car(seed: i32, poi_id: &str, building_id: &str, cfg: &VehicleConfigData) -> bool
pub fn colour_for(seed: i32, id: &str, cfg: &VehicleConfigData) -> String
pub fn fuel_for(seed: i32, id: &str, cfg: &VehicleConfigData) -> f32
pub fn poi_parking_xz(poi_pos: Vec3, poi_yaw: f32, def_half_width: f32) -> Vec2 // Where a car parks beside a building: outside its east wall, facing along the wall.
pub fn chunk_of(at: Vec3, chunk_size: f32) -> IVec2
pub fn new_record(id: &str, colour: &str, at: Vec3, yaw: f32, fuel: f32, health: f32,) -> serde_json::Value
pub struct CarSpawnRules // Namespace struct mirroring CarSpawnRules.cs.
CarSpawnRules::stable_hash(text: &str) -> u32
CarSpawnRules::poi_car_id(poi_id: &str) -> String
CarSpawnRules::car_roll(seed: i32, id: &str, salt: i32) -> f64
CarSpawnRules::wants_car(seed: i32, poi_id: &str, building_id: &str, cfg: &VehicleConfigData) -> bool
CarSpawnRules::colour_for(seed: i32, id: &str, cfg: &VehicleConfigData) -> String
CarSpawnRules::fuel_for(seed: i32, id: &str, cfg: &VehicleConfigData) -> f32
CarSpawnRules::poi_parking_xz(poi_pos: Vec3, poi_yaw: f32, def_half_width: f32) -> Vec2
CarSpawnRules::chunk_of(at: Vec3, chunk_size: f32) -> IVec2
CarSpawnRules::new_record(id: &str, colour: &str, at: Vec3, yaw: f32, fuel: f32, health: f32,) -> serde_json::Value

game_player/src/vehicles/zombie_damage.rs
pub struct CarDamageBox { id: String, position: Vec3, rotation: Quat, half_size: Vec3, is_wrecked: bool } // A car target bounding box for zombie reach and damage calculation.
CarDamageBox::new(id: impl Into<String>, position: Vec3, rotation: Quat, half_size: Vec3, is_wrecked: bool,) -> Self
pub fn is_zombie_in_reach(car_pos: Vec3, car_rot: Quat, half_size: Vec3, reach: f32, zombie_pos: Vec3,) -> bool // Checks if a zombie position is within attack reach of a car.
pub fn count_zombies_in_reach(car_pos: Vec3, car_rot: Quat, half_size: Vec3, reach: f32, zombies: &[Vec3],) -> usize // Counts how many attacking/chasing zombies are within reach of a car.
pub fn calculate_zombie_damage(cars: &[CarDamageBox], zombies: &[Vec3], hit_damage: f32, hit_seconds: f32, reach: f32, dt: f32,) -> Vec<(String, f32)> // Pure function calculating zombie damage per car.

game_player/src/weight/carried.rs
pub fn item_weight(def: &ItemDef, cfg: &WeightConfig) -> f32 // Weight of one unit of an item in kg: its own weight, or the category default
pub fn carried_weight(inventory: &Inventory, registry: &ItemRegistry, cfg: &WeightConfig) -> f32 // Total weight of the bag in kg. Every unit of a stack counts.

game_player/src/weight/config.rs
pub struct WeightSteps { slow_at_ratio: f32, slow_speed_mul: f32, crawl_at_ratio: f32, crawl_speed_mul: f32, hard_cap_mul: f32 } // The speed steps taken when the bag is over the carry limit.
pub struct WeightConfig { base_kg: f32, category_kg: BTreeMap<String, f32>, pack_kg: BTreeMap<String, f32>, pack_quick_slots: BTreeMap<String, usize>, max_quick_slots: usize, strength_skill: String, strength_kg_per_level: f32, steps: WeightSteps } // Everything from `data/weight.json`.
WeightConfig::from_repo() -> Result<Self, String> // Loads `data/weight.json` from the repository root.
WeightConfig::load(path: &Path) -> Result<Self, String> // Reads a weight JSON file at `path`.
WeightConfig::from_json(raw: &str) -> Result<Self, String> // Parses and checks weight configuration from JSON text.
WeightConfig::category_default(&self, category: &str) -> f32 // The default weight of an item category, or 0 when the category is not listed.
WeightConfig::validate(&self) -> Result<(), String> // Rejects numbers that would make the carry rule nonsense.

game_player/src/weight/encumbrance.rs
pub enum CarryLevel { Normal, Heavy, Crawl } // How loaded the player is.
CarryLevel::index(self) -> u8 // 0 normal, 1 heavy, 2 crawl (for the HUD and saves).
CarryLevel::is_heavy(self) -> bool // True when the bag is over the carry limit (the HUD weight line shows).
CarryLevel::label(self) -> &'static str // Short label for the bag and HUD.
pub struct Encumbrance { level: CarryLevel, speed_mul: f32, can_sprint: bool } // One frame's carry result: the level, the walk multiplier and whether sprint is allowed.
pub struct CarryInputs { gear_kg: f32, quick_slots: usize, strength_level: u32, extra_kg: f32 } // The plain numbers the carry limit needs, so the rule stays free of game state.
pub fn carry_limit(inputs: &CarryInputs, cfg: &WeightConfig) -> f32 // The carry limit in kg: base + gear + strength + extra. Never below 1 kg.
pub fn evaluate(total_kg: f32, limit_kg: f32, cfg: &WeightConfig) -> Encumbrance // Walk speed and sprint from the carried weight against the limit.
pub fn gear_bonus_kg(inventory: &Inventory, clothing: &ClothingState, clothing_cfg: &ClothingConfig, cfg: &WeightConfig,) -> f32 // Kg added by the worn clothing rigs and the packs carried in the bag.
pub fn gear_quick_slots(inventory: &Inventory, clothing: &ClothingState, clothing_cfg: &ClothingConfig, cfg: &WeightConfig,) -> usize // Quick pouch slots from the worn clothing rigs and the packs in the bag,

game_player/src/weight/mod.rs
