game_world/src/animal_fights/apply.rs
AnimalFights::update(&mut self, dt: f32, player: Vec3, animals: &mut Animals, zombies: &[(u64, Vec3, bool)],) -> Vec<AnimalFightHit> // One frame: plans a fight tick (every `checkInterval`) and applies the animal side

game_world/src/animal_fights/config.rs
pub struct PredatorData { range: f32, damage: f32, knockback: f32 } // One predator species: how far it bites a zombie and how hard.
pub struct AnimalFightsConfig { check_interval: f32, near_player_radius: f32, zombie_attack_range: f32, zombie_damage: f32, zombie_knockback: f32, max_zombie_hits_per_animal: usize, flee_radius: f32, predators: HashMap<String, PredatorData>, prey: Vec<String> } // Root data shape of `data/animal_fights.json`.
AnimalFightsConfig::from_json(text: &str) -> Result<Self, String>
AnimalFightsConfig::from_file(path: &Path) -> Result<Self, String>
AnimalFightsConfig::from_repo() -> Result<Self, String>
AnimalFightsConfig::validate(&self) -> Result<(), String>

game_world/src/animal_fights/fight.rs
pub struct AnimalRow<'a> { id: u64, species: &'a str, position: Vec3, dead: bool } // One animal as the fight planner sees it.
pub struct AnimalFightHit { animal_id: u64, zombie_id: u64, damage: f32, knockback: Vec3, hit_point: Vec3, by_predator: bool } // One hit planned by the fight pass.
pub struct AnimalFightFrame { hits: Vec<AnimalFightHit>, flee: Vec<(u64, Vec3)> } // What the fight pass decided this tick.
pub struct AnimalFights { config: AnimalFightsConfig, timer: f32 } // Runs the animal/zombie pair checks at most every `checkInterval` seconds.
AnimalFights::new(config: AnimalFightsConfig) -> Self
AnimalFights::from_repo() -> Result<Self, String>
AnimalFights::config(&self) -> &AnimalFightsConfig

game_world/src/animal_fights/mod.rs

game_world/src/animals/ai.rs
pub struct AnimalAIOutput { wanted_target: Option<(Vec3, f32)>, wanted_yaw: Option<f32>, locomotion: &'static str, one_shot: Option<(&'static str, f32)>, attack_strike: bool, herd_alarm: Option<Vec3>, sound_id: Option<String> } // Output decisions from one think tick.
pub struct AnimalAI { state: AnimalState, home: Vec3, body_left: f32, combat: Option<AnimalCombat>, threat: Vec3, wander: Vec3, has_wander: bool, hit_charge: bool, timer: f32, graze: f32, sense_timer: f32, zigzag_timer: f32, zigzag_side: f32, rng: AnimalRng }
AnimalAI::new(sp: &AnimalSpeciesData, seed: u64) -> Self
AnimalAI::reset(&mut self, home: Vec3)
AnimalAI::die(&mut self, butcher: &AnimalButcherData)
AnimalAI::react(&mut self, threat: Vec3, from_herd: bool, sp: &AnimalSpeciesData, b: &AnimalBehaviourData) -> Option<AnimalAIOutput>
AnimalAI::on_hurt(&mut self, from: Vec3, sp: &AnimalSpeciesData, b: &AnimalBehaviourData) -> Option<AnimalAIOutput>
AnimalAI::on_noise(&mut self, pos: Vec3, radius: f32, animal_pos: Vec3, sp: &AnimalSpeciesData, b: &AnimalBehaviourData,) -> Option<AnimalAIOutput>
AnimalAI::think(&mut self, dt: f32, animal_pos: Vec3, animal_yaw: f32, player_info: Option<(Vec3, bool, bool, bool, f32)>, sp: &AnimalSpeciesData, b: &AnimalBehaviourData,) -> AnimalAIOutput

game_world/src/animals/ai_states.rs

game_world/src/animals/butcher.rs
pub struct AnimalButcher { started: bool, done: bool, left: f32 }
AnimalButcher::new() -> Self
AnimalButcher::reset(&mut self)
AnimalButcher::start(&mut self, seconds: f32) -> bool
AnimalButcher::cancel(&mut self)
AnimalButcher::tick(&mut self, dt: f32) -> bool
AnimalButcher::set_done(&mut self)

game_world/src/animals/clip_alias.rs
pub fn resolve_clip<'a>(wanted: &'a str, fallbacks: &'a HashMap<String, String>, has: impl Fn(&str) -> bool,) -> Option<&'a str> // The clip to play for `wanted`: the clip itself if the model has it, else the species'

game_world/src/animals/combat.rs
pub const FIGHT_COOLDOWN: f32
pub const FIGHT_TICK: f32
pub struct AnimalAttackHit { animal_id: u64, target_id: Option<u64>, damage: f32, knockback: Vec3, hit_point: Vec3, is_player: bool } // Hit dealt by an animal (boar) to the player or a zombie.
pub struct AnimalCombat { attack_cooldown: f32, fight_cooldown: f32, fight_tick: f32 }
AnimalCombat::new() -> Self
AnimalCombat::attack_ready(&self) -> bool
AnimalCombat::reset(&mut self)
AnimalCombat::tick(&mut self, dt: f32)
AnimalCombat::strike(&mut self, animal_id: u64, animal_pos: Vec3, animal_yaw: f32, player_pos: Vec3, sp: &AnimalSpeciesData,) -> AnimalAttackHit // One gore hit on the player.
AnimalCombat::fight_zombies(&mut self, animal_id: u64, animal_pos: Vec3, zombies: &[(u64, Vec3, bool)], sp: &AnimalSpeciesData,) -> Vec<AnimalAttackHit> // Checks if a zombie is within fight range and attacks it.

game_world/src/animals/config.rs
pub struct AnimalSpeciesData { name: String, model: String, buck_model: Option<String>, buck_chance: f32, health: f32, body_radius: f32, body_height: f32, walk_speed: f32, run_speed: f32, detect_range: f32, herd: Vec<usize>, zigzag: bool, danger: bool, flees_zombies: bool, zombie_sense_range: f32, pack_hunt: bool, clip_fallbacks: HashMap<String, String>, scale: f32, stalk: bool, pounce_range: f32, territory: Option<f32>, charge_speed: f32, attack_range: f32, attack_damage: f32, attack_cooldown: f32, attack_knockback: f32, fight_range: f32, fight_damage: f32, xp: u32, meat: u32, hide: u32, antler: u32, alert_sound: Option<String>, attack_sound: Option<String> } // One wild species from the "species" block of data/animals.json.
pub struct AnimalSpawnData { start_delay: f32, interval: f32, min_dist: f32, max_dist: f32, despawn_dist: f32, out_of_view_angle_deg: f32, day_cap: usize, night_cap: usize, biomes: HashMap<String, Vec<String>> } // The "spawn" block of data/animals.json.
pub struct AnimalBehaviourData { crouch_factor: f32, sprint_factor: f32, min_stealth_factor: f32, sight_front_deg: f32, close_sense_dist: f32, gunshot_noise: f32, gunshot_range: f32, alert_seconds: f32, flee_seconds: f32, flee_distance: f32, zigzag_deg: f32, zigzag_seconds: f32, graze_min: f32, graze_max: f32, wander_radius: f32, boar_leash: f32 } // The "behaviour" block of data/animals.json.
pub struct AnimalButcherData { seconds: f32, tool_speed_factor: f32, tool_ids: Vec<String>, tool_slots: usize, range: f32, give_up_range: f32, xp: u32, extra_meat_levels: Vec<u32>, body_seconds: f32 } // The "butcher" block of data/animals.json.
pub struct AnimalConfigData { spawn: AnimalSpawnData, behaviour: AnimalBehaviourData, butcher: AnimalButcherData, species: HashMap<String, AnimalSpeciesData> } // Root data shape of data/animals.json.
AnimalConfigData::from_json(text: &str) -> Result<Self, String>
AnimalConfigData::from_file(path: &Path) -> Result<Self, String>
AnimalConfigData::from_repo() -> Result<Self, String>
AnimalConfigData::species(&self, id: &str) -> Option<&AnimalSpeciesData>
AnimalConfigData::validate(&self) -> Result<(), String>

game_world/src/animals/herd.rs
pub struct AnimalHerd { id: u64, member_ids: Vec<u64> }
AnimalHerd::new(id: u64) -> Self
AnimalHerd::add(&mut self, animal_id: u64)
AnimalHerd::remove(&mut self, animal_id: u64)
AnimalHerd::len(&self) -> usize
AnimalHerd::is_empty(&self) -> bool

game_world/src/animals/hunting.rs
pub struct AnimalHunting
AnimalHunting::damage_multiplier(is_animal: bool, hunting_damage_bonus: f32) -> f32
AnimalHunting::stealth_bonus(hunting_stealth_bonus: f32) -> f32
AnimalHunting::extra_meat(hunting_level: u32, butcher: &AnimalButcherData) -> u32
AnimalHunting::butcher_seconds(bag: &Inventory, butcher: &AnimalButcherData) -> f32
AnimalHunting::has_tool(bag: &Inventory, butcher: &AnimalButcherData) -> bool

game_world/src/animals/instance.rs
pub const PARKED_Y: f32
pub struct AnimalInstance { id: u64, species_id: String, model_id: String, species_data: AnimalSpeciesData, health: Health, position: Vec3, velocity: Vec3, knock: Vec3, yaw: f32, on_floor: bool, ai: AnimalAI, motion: AnimalMotion, butcher: AnimalButcher, herd_id: Option<u64>, ai_paused: bool, retired: bool, anim_clip: String, anim_time: f32, anim_busy: f32, is_buck: bool, visible: bool }
AnimalInstance::new(id: u64, species_id: &str, model_id: &str, species_data: AnimalSpeciesData, seed: u64, feet: Vec3,) -> Self
AnimalInstance::is_buck(&self) -> bool
AnimalInstance::is_dead(&self) -> bool
AnimalInstance::is_valid_and_alive(&self) -> bool
AnimalInstance::can_release(&self) -> bool
AnimalInstance::reset(&mut self, feet: Vec3)
AnimalInstance::park(&mut self)
AnimalInstance::set_locomotion(&mut self, clip: &str)
AnimalInstance::play_once(&mut self, clip: &str, duration: f32)
AnimalInstance::play_die(&mut self)
AnimalInstance::tick_visual(&mut self, dt: f32)
AnimalInstance::current_clip(&self) -> &str

game_world/src/animals/loot.rs
pub const MEAT_ITEM: &str
pub const HIDE_ITEM: &str
pub const ANTLER_ITEM: &str
pub struct AnimalLoot
AnimalLoot::roll(species: &AnimalSpeciesData, buck: bool, extra_meat: u32) -> Vec<(String, u32)>

game_world/src/animals/manager.rs
pub struct AnimalDrawState { id: u64, species: String, model: String, position: Vec3, yaw: f32, anim: String, alive: bool } // Output state per animal per frame for rendering.
pub struct AnimalFrame { draws: Vec<AnimalDrawState>, attacks: Vec<AnimalAttackHit>, sounds: Vec<(String, Vec3)> } // What occurred during the animal simulation frame.
pub struct AnimalUpdateContext<'a> { player_position: Option<Vec3>, player_forward: Vec3, player_is_crouching: bool, player_is_sprinting: bool, player_is_dead: bool, player_hunting_stealth_bonus: f32, player_hunting_level: u32, is_night: bool, biome_name: Option<&'a str>, noises: &'a [(Vec3, f32)], zombies: &'a [(u64, Vec3, bool)], in_no_spawn_zone: Option<&'a dyn Fn(Vec3) -> bool> } // Context provided to the animals system for each simulation tick.
AnimalUpdateContext<'a>::new(player_position: Vec3) -> Self
AnimalUpdateContext<'a>::with_night(mut self, is_night: bool) -> Self
AnimalUpdateContext<'a>::with_biome(mut self, biome: &'a str) -> Self
pub struct Animals { config: AnimalConfigData, list: Vec<AnimalInstance>, pool: AnimalPool, enabled: bool, mover: CharacterMover, next_id: u64, next_herd_id: u64, rng: AnimalRng, kills: Vec<String>, play_time: f32, timer: f32 }
Animals::new(config: AnimalConfigData, seed: u64) -> Self
Animals::from_repo() -> Result<Self, String>
Animals::set_first_id(&mut self, id: u64) // Ids are handed out from here on (keeps them apart from zombie ids).
Animals::active_count(&self) -> usize
Animals::live_count(&self) -> usize
Animals::take_kills(&mut self) -> Vec<String>
Animals::spawn_at(&mut self, species_id: &str, feet: Vec3, herd_id: Option<u64>, model: Option<&str>,) -> Option<u64>
Animals::hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool
Animals::targets(&self) -> Vec<MeleeTarget>
Animals::butcher(&mut self, id: u64, bag: &mut Inventory) -> Vec<ItemStack>
Animals::butcher_with_hunting_level(&mut self, id: u64, bag: &mut Inventory, hunting_level: u32) -> Vec<ItemStack>
Animals::despawn_far(&mut self, player_pos: Vec3)
Animals::draw_states(&self) -> Vec<AnimalDrawState>
Animals::to_save(&self) -> serde_json::Value
Animals::from_save(&mut self, _value: &serde_json::Value)
Animals::spawn_herd_at(&mut self, species_id: &str, spots: &[Vec3]) -> Vec<u64> // R93: spawns one animal of `species_id` at each spot. Two or more spots share one herd id, so a

game_world/src/animals/manager_update.rs
Animals::update(&mut self, dt: f32, ctx: &AnimalUpdateContext, physics: &PhysicsWorld,) -> AnimalFrame

game_world/src/animals/mod.rs

game_world/src/animals/motion.rs
pub const STOP_DISTANCE: f32
pub const GRAVITY: f32
pub struct AnimalMotion { moving: bool }
AnimalMotion::new() -> Self
AnimalMotion::face_direction(dir: Vec3) -> f32 // Turns the body toward a flat direction without moving it.
AnimalMotion::step(&mut self, current_pos: Vec3, current_yaw: f32, target_pos: Vec3, speed: f32,) -> (Vec3, f32, bool) // Computes walk velocity and yaw toward target. Returns (walk_vel, yaw, still_moving).
AnimalMotion::flat(v: Vec3) -> Vec3 // Flat horizontal vector (Y = 0).
AnimalMotion::move_and_slide(mover: &CharacterMover, physics: &PhysicsWorld, current_pos: Vec3, walk_vel: Vec3, knock: Vec3, current_vel_y: f32, on_floor: bool, dt: f32,) -> MoveResult // Moves the animal with CharacterMover matching zombies.rs mover.move_and_slide.

game_world/src/animals/player_push.rs

game_world/src/animals/pool.rs
pub struct AnimalPool { parked: HashMap<String, Vec<AnimalInstance>> }
AnimalPool::new() -> Self
AnimalPool::acquire(&mut self, next_id: &mut u64, species_id: &str, model_id: &str, sp: &AnimalSpeciesData, seed: u64, feet: Vec3,) -> AnimalInstance
AnimalPool::release(&mut self, mut animal: AnimalInstance)
AnimalPool::parked_count(&self) -> usize

game_world/src/animals/rng.rs
pub struct AnimalRng { state: u64 }
AnimalRng::new(seed: u64) -> Self
AnimalRng::next_u64(&mut self) -> u64
AnimalRng::next_f32(&mut self) -> f32
AnimalRng::gen_range_f32(&mut self, min: f32, max: f32) -> f32
AnimalRng::gen_range_usize(&mut self, min: usize, max: usize) -> usize

game_world/src/animals/senses.rs
pub struct AnimalSenses
AnimalSenses::effective_range(species: &AnimalSpeciesData, behaviour: &AnimalBehaviourData, crouching: bool, sprinting: bool, stealth_bonus: f32,) -> f32 // The noticing range for this animal and player state (metres).
AnimalSenses::notices(species: &AnimalSpeciesData, behaviour: &AnimalBehaviourData, animal_pos: Vec3, animal_yaw: f32, player_pos: Vec3, crouching: bool, sprinting: bool, stealth_bonus: f32,) -> bool // True when the animal, facing its forward (-Z), would notice a player at this point.

game_world/src/animals/spawner.rs
pub const MAX_SLOPE_DEG: f32
pub const SLOPE_PROBE_DIST: f32
pub const FLOOR_OFFSET: f32
pub const HERD_SPACING: f32
pub const SPAWN_ATTEMPTS_PER_TICK: usize
pub fn try_ground_at(point: Vec3, physics: &PhysicsWorld, in_no_spawn_zone: impl Fn(Vec3) -> bool,) -> Option<Vec3> // Attempt to find valid ground coordinates for spawning.
pub fn slope_deg(physics: &PhysicsWorld, x: f32, z: f32, fallback_y: f32) -> f32
pub fn pick_spawn_spot(player_pos: Vec3, player_forward: Vec3, config: &AnimalConfigData, biome_name: &str, rng: &mut AnimalRng, physics: &PhysicsWorld, in_no_spawn_zone: impl Fn(Vec3) -> bool,) -> Option<(String, Vec3)> // Spawns a herd of wild animals around the player out of view.
pub fn plan_herd(_species_id: &str, feet: Vec3, room: usize, sp: &AnimalSpeciesData, rng: &mut AnimalRng, physics: &PhysicsWorld, in_no_spawn_zone: impl Fn(Vec3) -> bool,) -> Vec<(Vec3, String)> // Computes spawn points and model variants for a herd of the given species.

game_world/src/animals/state.rs
pub enum AnimalState { Calm, Alert, Flee, Charge, Attack, Dead } // What a wild animal is doing. Prey: Calm, Alert, Flee. Boars: Calm, Charge, Attack. Any: Dead.

game_world/src/animals/zombie_sense.rs
pub fn nearest_live_zombie(pos: Vec3, range: f32, zombies: &[(u64, Vec3, bool)]) -> Option<Vec3> // Position of the nearest live zombie within `range` metres (flat distance) of `pos`.
pub fn flee_from_zombies(ai: &mut AnimalAI, pos: Vec3, sp: &AnimalSpeciesData, b: &AnimalBehaviourData, zombies: &[(u64, Vec3, bool)],) -> Option<AnimalAIOutput> // Startles a calm animal when a live zombie is within its sense range, as if a noise came from it.

game_world/src/crows/circlers.rs
pub struct Circlers { center: Vec3, items: Vec<Circler> } // High-altitude crows circling slowly over the city.
Circlers::new(city_center: Vec3, seed: u64, cfg: &CrowsConfig) -> Self // Spawns `cfg.circlers` circling crows above `city_center`.
Circlers::over(center: Vec3, seed: u64, count: usize, radius: [f32 // Spawns `count` circling crows in a custom radius/height band over `center`
Circlers::update(&mut self, dt: f32) // Advances all circling crows by `dt` seconds.
Circlers::instances<'a>(&'a self, cfg: &'a CrowsConfig) -> impl Iterator<Item = CrowPose> + 'a // Iterates over the poses of all circling crows.

game_world/src/crows/flock.rs
pub enum CrowModel { Perched, Peck, Fly } // Which crow model variant to draw for a single crow.
pub struct CrowPose { pos: Vec3, yaw: f32, model: CrowModel } // World pose and model variant for one crow instance.
pub enum FlockState { Perched, Startled, Flying, Gone, Returning } // Lifecycle state of a perched crow flock.
pub struct CrowFlock { perch_pos: Vec3, state: FlockState, members: Vec<CrowMember>, return_timer: f32, rng: AnimalRng } // A flock of crows associated with a single perch.
CrowFlock::new(perch_pos: Vec3, yaw: f32, count: u8, seed: u64) -> Self // Creates a perched flock of `count` crows scattered within 1.2 m of `perch_pos`.
CrowFlock::new_gone(perch_pos: Vec3, yaw: f32, count: u8, seed: u64, return_timer: f32) -> Self // Creates a flock that is already `Gone` with `return_timer` seconds remaining.
CrowFlock::state(&self) -> FlockState // Current flock state.
CrowFlock::gone_remaining(&self) -> Option<f32> // Remaining seconds until return if the flock is currently `Gone`.
CrowFlock::update(&mut self, dt: f32, player_pos: Vec3, player_running: bool, gunshot_at: Option<Vec3>, zombies: &[Vec3], cfg: &CrowsConfig,) // Advances the flock simulation by `dt` seconds.
CrowFlock::instances<'a>(&'a self, cfg: &'a CrowsConfig) -> impl Iterator<Item = CrowPose> + 'a // Iterates over the visible crow poses in this flock. Empty when `Gone`.

game_world/src/crows/mod.rs
pub mod flock
pub struct CrowsConfig { startle_radius: f32, startle_radius_running: f32, zombie_startle_radius: f32, gunshot_startle_radius: f32, takeoff_speed: f32, fly_speed: f32, climb_rate: f32, gone_height: f32, return_after: [f32; 2], flap_rate: f32, glide_share: f32, circlers: usize, circle_radius: [f32; 2], circle_height: [f32; 2], draw_radius: f32, flapper_rate: f32, flapper_draw_radius: f32 } // Configuration loaded from `data/crows.json`.
CrowsConfig::from_repo() -> Result<Self, String> // Loads `data/crows.json` from the repository path.
CrowsConfig::from_path(path: &Path) -> Result<Self, String> // Loads `CrowsConfig` from a JSON file at `path`.
CrowsConfig::from_json(json: &str) -> Result<Self, String> // Parses `CrowsConfig` from a JSON string.
pub fn flap_frame(phase: f32, time: f32, rate: f32) -> usize // Returns the 0..4 animation frame index for flapping flags, plastic, or wings.

game_world/src/crows/zombie_scare.rs
pub fn zombie_startle_from(perch: Vec3, zombies: &[Vec3], radius: f32) -> Option<Vec3> // Position of the nearest live zombie within `radius` metres of the perch, if any.

game_world/src/dogs/breeder.rs
pub struct DogBreeder { position: Vec3 } // Camp breeder interactable object for buying a puppy.
DogBreeder::new(position: Vec3) -> Self
DogBreeder::prompt(&self, has_dog: bool, cfg: &DogConfigData) -> String // Interaction prompt text.
DogBreeder::interact(&self, dogs: &mut Dogs, wallet: &mut Wallet, spawn_at: Vec3, day: i32, now_hours: f64,) -> Result<u64, String> // Attempts to purchase a puppy from the breeder.

game_world/src/dogs/combat.rs
pub struct DogBite { target_id: u64, damage: DamageInfo, knockback: Vec3 } // Represents a bite attack landed by a dog on a target entity.
pub struct DogCombat { scan_left: f32, bark_cooldown: f32, bite_cooldown: f32, hurt_cooldown: f32, target_id: Option<u64>, target_pos: Option<Vec3>, engaged: bool, bark_count: usize, bite_count: usize, in_kennel: bool, focus_target: Option<u64>, range_bonus: f32, cooldown_factor: f32, pins_runners: bool } // The dog's combat logic: scans for zombies/animals, barks at close enemies,
DogCombat::new() -> Self
DogCombat::set_in_kennel(&mut self, in_kennel: bool)
DogCombat::set_focus_target(&mut self, target: Option<u64>) // V10 N4: a target the dog should prefer (Attack my target); None clears it.
DogCombat::focus_target(&self) -> Option<u64>
DogCombat::set_specialty_bonuses(&mut self, range_bonus: f32, cooldown_factor: f32) // V10 N4: Guard specialty bonuses (extra reach and a bite cooldown multiplier).
DogCombat::set_pins_runners(&mut self, pins: bool) // V10 N4: Guard keeps its bite target in place (small knockback) instead of shoving it away.
DogCombat::in_kennel(&self) -> bool
DogCombat::target_id(&self) -> Option<u64>
DogCombat::is_engaged(&self) -> bool
DogCombat::bark_count(&self) -> usize
DogCombat::bite_count(&self) -> usize
DogCombat::clear(&mut self)
DogCombat::fight_point(&mut self, dog_pos: Vec3, cfg: &DogConfigData) -> Option<Vec3> // Where the dog should run to fight, or None when it has no target or is already biting.
DogCombat::step(&mut self, dog_id: u64, dog_pos: Vec3, health: &mut Health, dt: f32, cfg: &DogConfigData, zombies: &[(u64, Vec3, bool)], animals: &[(u64, Vec3, bool)], bites: &mut Vec<DogBite>, sounds: &mut Vec<(String, Vec3)>, one_shot: &mut Option<(&'static str, f32)>,) // Ticks cooldowns and scans for combat targets every scan interval.

game_world/src/dogs/config.rs
pub struct DogConfigData { price: i32, default_name: String, max_name_length: usize, max_health: f32, regen_per_second: f32, regen_delay_seconds: f32, feed_heal: f32, feed_items: Vec<String>, follow_distance: f32, stop_distance: f32, walk_speed: f32, run_speed: f32, catch_up_distance: f32, sit_after_seconds: f32, lie_after_seconds: f32, teleport_distance: f32, home_arrive_distance: f32, kennel_arrive_distance: f32, bark_range: f32, bark_cooldown: f32, bark_noise_radius: f32, attack_range: f32, bite_range: f32, bite_damage: f32, bite_cooldown: f32, zombie_bite_damage: f32, pen_heal_per_second: f32, body_seconds: f32, pack_slots: usize, pack_weight: f32, scan_interval: f32, puppy_scale: f32, grow_days: f32, stray_chance: f32, stray_buildings: Vec<String>, stray_flee_range: f32, stray_flee_seconds: f32, stray_flee_distance: f32, stray_spawn_range: f32, stray_despawn_range: f32 } // Shape of data/dog.json. Numbers only; rules live in Dog, DogMotion, DogCombat and Dogs.
DogConfigData::from_json(text: &str) -> Result<Self, String> // Loads and parses DogConfigData from JSON text.
DogConfigData::from_file(path: &Path) -> Result<Self, String> // Loads DogConfigData from a file on disk.
DogConfigData::from_repo() -> Result<Self, String> // Loads DogConfigData from repo path "data/dog.json".
DogConfigData::validate(&self) -> Result<(), String> // Validates configuration values against valid gameplay ranges.

game_world/src/dogs/dog.rs
pub struct Dog { id: u64, name: String, bought_day: i32, growth_start: f64, mode: DogMode, health: Health, pack: Inventory, position: Vec3, yaw: f32, velocity: Vec3, on_floor: bool, knock: Vec3, model: String, is_friendly: bool, current_clip: String, busy: f32, body_left: f32, since_hurt: f32, speed: f32, motion: DogMotion, combat: DogCombat, steering: DogSteering, nav_path: NavPathFollower, order_goal: Option<Vec3>, progress: DogProgress } // The pet dog entity. Follows the player, fights zombies, regenerates when not hurt,
Dog::new(id: u64, name: String, mode: DogMode, pos: Vec3, cfg: &DogConfigData) -> Self
Dog::id(&self) -> u64
Dog::name(&self) -> &str
Dog::set_name(&mut self, name: String)
Dog::mode(&self) -> DogMode
Dog::set_mode(&mut self, mode: DogMode)
Dog::order_goal(&self) -> Option<Vec3> // V10 N4: where an order sends the dog, or None for its normal mode.
Dog::set_order_goal(&mut self, goal: Option<Vec3>)
Dog::level(&self) -> u32 // V10 N4: training level (1 at the start).
Dog::specialty(&self) -> DogSpecialty // V10 N4: the specialty gained at level 5, or None.
Dog::progress(&self) -> &DogProgress
Dog::progress_mut(&mut self) -> &mut DogProgress
Dog::health(&self) -> &Health
Dog::health_mut(&mut self) -> &mut Health
Dog::pack(&self) -> &Inventory
Dog::pack_mut(&mut self) -> &mut Inventory
Dog::position(&self) -> Vec3
Dog::yaw(&self) -> f32
Dog::active_nav_path(&self) -> Option<Vec<Vec3>> // Returns the dog's current active navmesh polyline if following a nav detour.
Dog::is_dead(&self) -> bool
Dog::is_friendly(&self) -> bool
Dog::idle_seconds(&self) -> f32
Dog::bark_count(&self) -> usize
Dog::bite_count(&self) -> usize
Dog::place_at(&mut self, pos: Vec3)
Dog::snap_ground_y(&mut self, y: f32) // Snaps vertical position to terrain height without resetting locomotion timers.
Dog::feed_from_bag(&mut self, bag: &mut Inventory, cfg: &DogConfigData) -> bool // Feeds one food item from the bag (heals feedHeal). False when dead or no food.
Dog::play_once(&mut self, clip: &'static str, duration: f32) // Plays a one-shot animation clip for the given duration.
Dog::play_die(&mut self) // Plays die animation and marks dog dead.
Dog::drop_pack(&mut self) -> Vec<ItemStack> // Drops all items currently stored in the dog's pack.
Dog::current_scale(&self, now_hours: f64, cfg: &DogConfigData) -> f32
Dog::current_clip(&self) -> &str
Dog::regenerate(&mut self, dt: f32, cfg: &DogConfigData) // Regenerates health over time when not recently damaged.

game_world/src/dogs/dog_update.rs
Dog::behind_player(player_pos: Vec3, player_forward: Vec3, follow_dist: f32) -> Vec3

game_world/src/dogs/food.rs
pub struct DogFood // Functions for finding and consuming dog food items from inventory.
DogFood::find(bag: &Inventory, feed_items: &[String]) -> Option<String> // The first food item the bag holds, or None when there is none.
DogFood::take(bag: &mut Inventory, feed_items: &[String]) -> bool // Removes one food item from the bag. Returns false when there is none.

game_world/src/dogs/growth.rs
pub struct DogGrowth // How big a dog is. A breeder puppy starts at puppyScale and grows to full size
DogGrowth::scale(now_hours: f64, start_hours: f64, cfg: &DogConfigData) -> f32 // Visual scale for a dog that was born (bought) at start_hours, read at now_hours.

game_world/src/dogs/manager.rs
pub struct Dogs { config: DogConfigData, dog: Option<Dog>, strays: Vec<Stray>, tamed: HashSet<String>, dead_count: i32, next_id: u64, stray_timer: f32, spawner_enabled: bool, mover: CharacterMover, kennel_centre: Option<Vec3>, pen_return: Option<DogMode>, orders_cfg: OrdersConfig, dog_order: MemberOrder, pushed_order: SquadOrder, applied_specialty: DogSpecialty } // The Dogs manager: owns the one live pet dog, tracks strays and dead count.
Dogs::new(config: DogConfigData) -> Self
Dogs::set_kennel_centre(&mut self, centre: Option<Vec3>) // R59-05: where a dog in `Kennel` mode walks. Set each frame by the pen wiring.
Dogs::from_repo() -> Result<Self, String>
Dogs::has_dog(&self) -> bool
Dogs::dog(&self) -> Option<&Dog>
Dogs::dog_mut(&mut self) -> Option<&mut Dog>
Dogs::strays(&self) -> &[Stray]
Dogs::stray_near(&self, at: Vec3, reach: f32) -> Option<&Stray> // The nearest stray within `reach` of `at` (adopt it with one food item).
Dogs::dead_count(&self) -> i32
Dogs::is_tamed(&self, lot_id: &str) -> bool
Dogs::toggle_stay(&mut self) // Orders the dog to sit where it is or follow again (matching G key).
Dogs::go_home(&mut self) // Orders the dog to walk back to camp (matching Shift+G key).
Dogs::snap_home_ground_y(&mut self, y: f32) // Keeps a living `Home` dog on terrain height when outside loaded physics chunks.
Dogs::set_mode(&mut self, mode: DogMode) // Sets order mode on the active pet dog.
Dogs::orders_config(&self) -> &OrdersConfig // V10 N4: the numbers of the order wheel and dog training.
Dogs::dog_order(&self) -> SquadOrder // V10 N4: what the dog was last ordered to do.
Dogs::dog_order_target_id(&self) -> Option<u64> // V10 N4: the zombie id the dog's order points at (Attack my target).
Dogs::set_dog_order(&mut self, order: SquadOrder, player: Vec3, forward: Vec3, target: Option<(u64, Vec3)>, loot: Option<Vec3>,) // V10 N4: gives the dog an order picked on the wheel.
Dogs::tick_dog_order(&mut self, dt: f32, player: Vec3, target: Option<(u64, Vec3)>,) // V10 N4: per-frame order upkeep (a moving target, timers, walking back).
Dogs::apply_specialty(&mut self) // V10 N4: puts the unlocked specialty's bonuses on the dog (once per specialty).
Dogs::feed(&mut self, dog_id: u64, bag: &mut Inventory) -> Result<String, String> // Feeds the dog from bag: heals feedHeal and removes 1 food item.
Dogs::set_name(&mut self, name: &str) // Renames the active dog (trimmed, at most max_name_length).
Dogs::adopt_stray(&mut self, lot_id: &str, bag: &mut Inventory, day: i32) -> Result<u64, String> // Tames a stray dog at lot_id using 1 food item from bag.
Dogs::buy_from_breeder(&mut self, wallet: &mut Wallet, spawn_at: Vec3, day: i32, now_hours: f64,) -> Result<u64, String> // Buys a puppy from the camp breeder with dollars from wallet.
Dogs::spawn_dog(&mut self, at: Vec3, health: f32, mode: DogMode, name: &str, bought_day: i32, growth_start: f64,) -> u64 // Spawns the live dog under the manager. Replaces any existing dog.
Dogs::spawn_stray_at(&mut self, lot_id: &str, at: Vec3) -> u64 // Spawns a stray dog directly at a lot (tests and spawner).
Dogs::hit(&mut self, id: u64, damage: DamageInfo, knockback: Vec3) -> bool // Applies damage to a dog or stray. Returns true if hit killed it.
Dogs::set_in_kennel(&mut self, in_kennel: bool) // R59-02: the wiring sets this each frame. A dog in its kennel cannot be bitten or targeted.
Dogs::targets(&self) -> Vec<MeleeTarget> // Targets list for melee combat query.
Dogs::is_friendly(&self, id: u64) -> bool // True if the target entity is friendly to the player (the pet dog).

game_world/src/dogs/manager_update.rs
Dogs::update(&mut self, dt: f32, ctx: &DogUpdateContext, physics: &PhysicsWorld,) -> DogFrame // Advances simulation by dt and returns draw states, bites, sounds, toasts.

game_world/src/dogs/mod.rs

game_world/src/dogs/mode.rs
pub enum DogMode { Follow, Stay, Home, Kennel } // What the dog is doing on the player's orders.
DogMode::from_str_loose(s: &str) -> Self // Parses mode string case-insensitively, falling back to Follow.

game_world/src/dogs/motion.rs
pub const GRAVITY: f32
pub struct DogMotion { idle_seconds: f32, moving: bool, speed: f32 } // Manages dog movement, idle timing, and physics integration.
DogMotion::new() -> Self
DogMotion::idle_seconds(&self) -> f32 // Seconds since the dog last walked. Drives sit (after 5s) and lie (after 20s).
DogMotion::is_moving(&self) -> bool // True when the dog moved during the last step.
DogMotion::speed(&self) -> f32 // Current movement speed (m/s).
DogMotion::face_direction(dir: Vec3) -> f32 // Turns the dog yaw to face the given horizontal direction.
DogMotion::flat(v: Vec3) -> Vec3 // Horizontal component of a 3D vector (Y = 0).
DogMotion::step(&mut self, current_pos: Vec3, current_yaw: f32, target_pos: Vec3, speed: f32, dt: f32, cfg: &DogConfigData, steering: Option<&mut DogSteering>, physics: &PhysicsWorld,) -> (Vec3, f32, bool) // Steps toward target position. Returns (walk_velocity, yaw, moved).
DogMotion::idle(&mut self, dt: f32) // Stands still for this frame.
DogMotion::place_at(&mut self) // Puts the dog at a point directly (teleport, spawn, load).
DogMotion::move_and_slide(mover: &CharacterMover, physics: &PhysicsWorld, current_pos: Vec3, walk_vel: Vec3, knock: Vec3, current_vel_y: f32, on_floor: bool, dt: f32,) -> MoveResult // Moves the character through physics using CharacterMover.

game_world/src/dogs/save.rs
pub const DOG_SAVE_ID: &str // Godot save system id for DogManager.
Dogs::to_save(&self) -> serde_json::Value // Serializes DogManager state using Godot save keys.
Dogs::from_save(&mut self, data: &serde_json::Value) // Restores DogManager state from Godot save data.

game_world/src/dogs/steering.rs
pub struct DogSteering { memory_timer: f32, memory_sign: f32, rng_state: u64 } // Walks the dog around trees, walls and steep drops.
DogSteering::new(seed: u64) -> Self
DogSteering::choose(&mut self, body_pos: Vec3, desired: Vec3, dt: f32, physics: &PhysicsWorld) -> Vec3 // Turns the desired flat direction into a walking direction that avoids obstacles.
DogSteering::clearance(body_pos: Vec3, dir: Vec3, physics: &PhysicsWorld) -> f32 // How far a feeler gets before something blocks it: the full length when clear,
DogSteering::rotate(dir: Vec3, degrees: f32) -> Vec3

game_world/src/dogs/stray.rs
pub struct DogPoiSite { poi_id: String, building_id: String, position: Vec3, yaw: f32, half_depth: f32 } // Lightweight description of a POI building lot for stray dog spawn checks.
DogPoiSite::new(poi_id: impl Into<String>, building_id: impl Into<String>, position: Vec3, yaw: f32, half_depth: f32,) -> Self
pub struct Stray { id: u64, lot_id: String, position: Vec3, yaw: f32, velocity: Vec3, on_floor: bool, fleeing: bool, flee_left: f32, flee_target: Vec3, flee_count: usize, model: String, motion: DogMotion, steering: DogSteering } // A stray dog at a house or cabin lot. Not tamed yet: sits by the lot,
Stray::new(id: u64, lot_id: String, pos: Vec3) -> Self
Stray::id(&self) -> u64
Stray::lot_id(&self) -> &str
Stray::position(&self) -> Vec3
Stray::yaw(&self) -> f32
Stray::flee_count(&self) -> usize
Stray::place_at(&mut self, pos: Vec3)
Stray::tick(&mut self, dt: f32, player_pos: Option<Vec3>, player_sprinting: bool, player_vel: Vec3, cfg: &DogConfigData, mover: &CharacterMover, physics: &PhysicsWorld,) // Simulation step for a stray dog.
pub struct StrayDogSpawner // Helper methods for deterministic stray dog lot placement.
StrayDogSpawner::rolls_stray(world_seed: i32, poi_id: &str, building_id: &str, cfg: &DogConfigData) -> bool // True when this building gets a stray dog in this world. Same seed, same answer.
StrayDogSpawner::sit_point(poi_pos: Vec3, poi_yaw: f32, half_depth: f32) -> Vec3 // Point just outside the building's front wall, so the dog sits beside the lot.

game_world/src/dogs/types.rs
pub struct DogDrawState { id: u64, model: String, position: Vec3, yaw: f32, clip: String, alive: bool, scale: f32, is_stray: bool } // Per-dog draw state sent to the renderer.
pub struct DogFrame { draws: Vec<DogDrawState>, bites: Vec<DogBite>, sounds: Vec<(String, Vec3)>, toasts: Vec<String> } // Output of a simulation frame.
pub struct DogUpdateContext<'a> { player_position: Option<Vec3>, player_forward: Vec3, player_dead: bool, player_sprinting: bool, player_velocity: Vec3, zombies: &'a [(u64, Vec3, bool)], animals: &'a [(u64, Vec3, bool)], is_night: bool, camp_position: Option<Vec3>, now_hours: f64, day: i32, poi_sites: &'a [DogPoiSite], world_seed: i32, nav: Option<&'a dyn game_core::nav::NavQuery> } // Context passed to Dogs::update every tick.
DogUpdateContext<'a>::new(player_position: Vec3) -> Self
DogUpdateContext<'a>::with_forward(mut self, forward: Vec3) -> Self
DogUpdateContext<'a>::with_nav(mut self, nav: &'a dyn game_core::nav::NavQuery) -> Self // Attaches a navmesh query interface for wall/door/bridge pathing.
DogUpdateContext<'a>::with_zombies(mut self, zombies: &'a [(u64, Vec3, bool)]) -> Self

game_world/src/gadgets/config.rs
pub enum GadgetEffect { Smoke, Flare, Decoy, BearTrap, C4, Detonator } // What a gadget does once it is in the world.
pub struct GadgetKindDef { name: String, item: String, model: String, effect: GadgetEffect, fuse_s: f32, duration_s: f32, radius_m: f32, pulse_every_s: f32, light_radius_m: f32, lure_radius_m: f32, damage: f32, hold_seconds: f32, blast_radius_m: f32, max_damage: f32, min_edge_frac: f32, knockback: f32, noise_radius_m: f32 } // One gadget kind: its item, model, timers and radii.
pub struct GadgetsConfigData { active_range_m: f32, throw_speed: f32, gravity: f32, bounce_restitution: f32, kinds: HashMap<String, GadgetKindDef> } // Every gadget number (data/gadgets.json).
GadgetsConfigData::from_repo() -> Result<Self, String> // Reads data/gadgets.json from the repo.
GadgetsConfigData::from_json(text: &str) -> Result<Self, String> // Parses and checks the gadget numbers.
GadgetsConfigData::validate(&self) -> Result<(), String> // Checks the numbers are usable (a bad file turns gadgets off instead of panicking).
GadgetsConfigData::kind_for_item(&self, item: &str) -> Option<(&str, &GadgetKindDef)> // The kind of an item id.

game_world/src/gadgets/effects.rs
pub enum GadgetEvent { Smoke, Flare, Lure, DecoyPop, TrapSnap, Explosion, Done } // What one gadget did this tick, for the game to apply to the world.
pub fn in_radius(at: Vec3, point: Vec3, radius: f32) -> bool // True when `point` is within `radius` of `at`.
pub fn nearest_target(targets: &[GadgetTarget], at: Vec3, radius: f32) -> Option<GadgetTarget> // The nearest target inside `radius` of `at`.
pub fn blast_damage(dist: f32, radius: f32, max_damage: f32, min_edge_frac: f32) -> f32 // Linear blast damage: `max_damage` at the centre down to `max_damage * min_edge_frac`
Gadgets::tick(&mut self, cfg: &GadgetsConfigData, dt: f32, targets: &[GadgetTarget],) -> Vec<GadgetEvent> // Steps every placed gadget for `dt` seconds against the targets.
Gadgets::detonate_all(&mut self, cfg: &GadgetsConfigData) -> Vec<GadgetEvent> // Blows up every placed C4 charge. Returns the explosions to apply.

game_world/src/gadgets/mod.rs

game_world/src/gadgets/state.rs
pub const GADGETS_SAVE_ID: &str // Save key for the placed gadgets.
pub struct GadgetTarget { id: u64, position: Vec3 } // One zombie (or other thing) a gadget may react to.
pub struct Gadget { id: u64, kind: String, effect: GadgetEffect, position: Vec3, yaw: f32, seconds_left: f32, radius_m: f32, pulse_timer: f32, triggered: bool, held_zombie: Option<u64>, hold_left: f32 } // One gadget that landed and is now doing its job in the world.
pub struct FlyingGadget { kind: String, grenade: ActiveGrenade } // One throwable in flight: its kind and the grenade physics it reuses.
pub struct Gadgets { list: Vec<Gadget>, flying: Vec<FlyingGadget>, next_id: u64 } // Every gadget in the world, with ids that stay unique across saves.
Gadgets::activate(&mut self, kind: &str, def: &GadgetKindDef, position: Vec3, yaw: f32) -> u64 // Puts a landed gadget of `kind` into the world. Returns its id.
Gadgets::throw(&mut self, kind: &str, grenade: ActiveGrenade) // Throws a gadget: it flies on the grenade arc until its fuse ends.
Gadgets::step_throws(&mut self, cfg: &GadgetsConfigData, dt: f32, raycast: impl Fn(Vec3, Vec3, f32) -> Option<(Vec3, Vec3)>,) -> Vec<(String, Vec3)> // Steps every gadget in flight and lands the ones whose fuse ended.
Gadgets::smoke_covers(&self, point: Vec3) -> bool // True when a smoke cloud covers `point` (used to blind the zombies).
Gadgets::has_c4(&self) -> bool // True when at least one C4 charge lies in the world.
Gadgets::is_empty(&self) -> bool // True when no gadget is placed or flying.
Gadgets::to_save(&self) -> serde_json::Value // The save value stored under [`GADGETS_SAVE_ID`].
Gadgets::load_save(&mut self, value: &serde_json::Value) // Restores the placed gadgets. Bad entries are skipped.

game_world/src/grenade.rs
pub struct GrenadeConfig { throw_speed: f32, gravity: f32, bounce_restitution: f32, fuse_sec: f32, blast_radius: f32, max_damage: f32, min_edge_frac: f32, knockback: f32, noise_radius: f32 } // Tunable parameters for a thrown grenade.
pub struct ActiveGrenade { position: Vec3, velocity: Vec3, fuse_remaining: f32, bounced: bool } // Live state of a thrown grenade in flight or resting on the ground.
pub struct GrenadeHit { target_id: u64, damage: f32, knockback: Vec3 } // One target affected by a grenade detonation.
pub fn step_grenade(g: &mut ActiveGrenade, dt: f32, gravity: f32, bounce_restitution: f32, raycast: impl Fn(Vec3, Vec3, f32) -> Option<(Vec3, Vec3)>,) -> bool // Advances a grenade by `dt` seconds.
pub fn compute_arc_points(origin: Vec3, vel: Vec3, gravity: f32, steps: usize, step_dt: f32,) -> Vec<Vec3> // Samples `steps` points along a parabolic throw arc for UI preview.
pub fn compute_explosion_damage(dist: f32, radius: f32, max_damage: f32, min_edge_frac: f32,) -> f32 // Linear damage falloff from `max_damage` at center (`dist == 0`) down to
pub fn compute_explosion_hits(blast_pos: Vec3, cfg: &GrenadeConfig, targets: &[(u64, Vec3)], is_blocked: impl Fn(Vec3, Vec3) -> bool,) -> Vec<GrenadeHit> // Computes all targets damaged and knocked back by a detonation at `blast_pos`.

game_world/src/guns_fire.rs
pub struct GunRng { state: u64 } // Small deterministic random numbers (xorshift64). The same seed gives the same spread, so a shot
GunRng::new(seed: u64) -> Self
GunRng::next_u64(&mut self) -> u64
GunRng::next_f32(&mut self) -> f32 // A number in [0, 1). Uses the top 24 bits, which an f32 holds exactly.
pub struct Ray { origin: Vec3, dir: Vec3 } // One straight shot: where it starts and its unit direction.
pub struct GunTarget { id: u64, position: Vec3, body_radius: f32, head_center: Vec3, head_radius: f32, headshots: bool } // A zombie (or other target) as the shot sees it. `position` is the feet. The body is a vertical
pub struct GunHit { target: Option<u64>, point: Vec3, distance: f32, damage: Option<DamageInfo>, normal: Vec3 } // What one ray hit first. `target` is None when a wall or the ground stopped it; walls take no
pub fn fire_rays(def: &WeaponDef, origin: Vec3, aim_dir: Vec3, aiming: bool, rng: &mut GunRng,) -> Vec<Ray> // One ray per pellet, each tilted inside the spread cone. Aiming uses the tighter aim spread
pub fn shot_noise(def: &WeaponDef, player_position: Vec3) -> Noise // The noise a shot makes. It is centred on the player's feet, like the C# (not on the camera).
pub fn resolve_hits(rays: &[Ray], def: &WeaponDef, targets: &[GunTarget], physics: &PhysicsWorld, max_range: f32,) -> Vec<GunHit> // For each ray, the first thing it touches within `max_range`: a target or the world. Targets
pub fn resolve_hits_ammo(rays: &[Ray], def: &WeaponDef, targets: &[GunTarget], physics: &PhysicsWorld, max_range: f32, ammo: Option<&AmmoDef>,) -> Vec<GunHit> // Like [`resolve_hits`], but with an ammo variant: its damage scale and tag are applied to every

game_world/src/horse_herds/ai.rs
pub enum WildHorseState { Calm, Graze, Wander, Rear, Flee, Dead }

game_world/src/horse_herds/herd.rs
pub struct HorseHerds { config: HerdStepConfig, horses: Vec<WildHorse>, throttle_accums: HashMap<u64, f32>, killed_wild_ids: HashSet<u64>, next_id: u64 } // Manages active wild horse herds spawned from deterministic `HerdSpot`s.
HorseHerds::new(config: HerdStepConfig) -> Self
HorseHerds::set_first_id(&mut self, id: u64)
HorseHerds::sync_spots(&mut self, spots: &[HerdSpot], skip: &HashSet<u64>, player_pos: Vec3) // Synchronizes active herds against nearby `HerdSpot`s and `player_pos`.
HorseHerds::step_herds(&mut self, dt: f32, player_pos: Vec3, player_crouch: bool, player_sprint: bool, player_speed: f32, noises: &[(Vec3, f32)], ground: &dyn Fn(f32, f32) -> f32, blocked: &dyn Fn(f32, f32) -> bool, physics: &PhysicsWorld, body: &CharacterMover,) -> Vec<u64> // Steps all active herds within `activeRadiusM + despawnPadM`, returning `herd_uid`s scared in this call.
HorseHerds::set_calm_hold(&mut self, id: u64, hold: bool)
HorseHerds::spook_herd(&mut self, herd_uid: u64, from: Vec3)
HorseHerds::take(&mut self, id: u64) -> Option<WildHorse>
HorseHerds::hit_wild(&mut self, id: u64, damage: f32, from: Vec3) -> bool // Applies damage to a wild horse, spooking its herd (`hurt` clip) and setting `Dead` (`die` clip) at 0 HP.
HorseHerds::horses(&self) -> impl Iterator<Item = &WildHorse>

game_world/src/horse_herds/mod.rs
pub struct WildHorse { id: u64, wild_uid: u64, herd_uid: u64, coat_idx: u8, position: Vec3, yaw: f32, health: Health, clip: String, state: WildHorseState, speed: f32, home: Vec3, calm_hold: bool, solid_stuck_sec: f32, ai: WildHorseAI } // One live (or freshly dead) wild horse in an active herd.
WildHorse::is_dead(&self) -> bool
pub struct HerdStepConfig { walk_speed_mps: f32, trot_speed_mps: f32, gallop_speed_mps: f32, sprint_threshold_mps: f32, scare_sprint_range_m: f32, loud_noise_min_radius_m: f32, rear_range_m: f32, rear_seconds: f32, flee_seconds: f32, active_radius_m: f32, throttle_radius_m: f32, throttle_step_sec: f32, max_health: f32, wander_radius_m: f32, graze_min_sec: f32, graze_max_sec: f32, body_seconds: f32, hurt_seconds: f32, despawn_pad_m: f32, turn_rate_deg_per_sec: f32, min_spacing_m: f32, solids: SolidsConfig } // Simulation parameters for wild horse herds.
HerdStepConfig::from_repo() -> Result<Self, String> // Loads herd-only fields from `data/horse_herds.json` while keeping shared defaults.
HerdStepConfig::load_from_file(path: impl AsRef<Path>) -> Result<Self, String> // Loads herd-only fields from an explicit JSON file path.

game_world/src/horse_herds/motion.rs
pub fn turn_towards(yaw: f32, wanted: f32, max_delta: f32) -> f32 // Rotates `yaw` toward `wanted` along the shortest arc around +/-PI, clamped by `max_delta` radians.

game_world/src/horse_herds/separation.rs

game_world/src/horse_herds/solids.rs
pub struct SolidsConfig { sub_step_m: f32, stuck_fraction: f32, stuck_steer_sec: f32 } // Tuning for horses against solids, from `data/horse_solids.json`.
SolidsConfig::from_repo() -> Result<Self, String> // Loads `data/horse_solids.json`.

game_world/src/horses/bags.rs
pub struct SaddlebagConfig { slots: usize, max_weight: f32 } // Size of the saddlebags.
SaddlebagConfig::from_care(cfg: &CareConfig) -> SaddlebagConfig // Reads the saddlebag numbers from the horse care config.
pub fn can_open(care: &HorseCare, horse_stopped: bool) -> bool // The saddlebags open only on a saddled horse that is standing still.
pub fn bags_to_save(bags: &Inventory) -> Value // The save value of the saddlebag contents (the same shape as a bag save).
pub fn bags_from_save(v: Option<&Value>) -> Option<InventorySaveData> // Reads the saddlebag save value. `None` for a missing key or `null` (an old save).

game_world/src/horses/care.rs
pub const FED_START: f32 // Fed value of a new horse. Also the default of a save record without a `fed` field.
pub const SADDLE_ITEM: &str // The bag item that saddles a horse (`data/items.json` `saddle`).
pub struct FoodEffect { restore: f32, says: String } // What one food item does for the horse (`data/horse_care.json` `feedRestore`).
pub struct CareConfig { names: Vec<String>, horse_price: i32, saddle_price: i32, fed_start: f32, fed_fall_per_sec: f32, gallop_fed_drain_per_sec: f32, hungry_below: f32, feed_max: f32, feed_restore: BTreeMap<String, FoodEffect>, whistle_cooldown_sec: f32, saddle_seconds: f32, saddlebag_slots: usize, saddlebag_max_weight: f32 } // Horse care numbers (`data/horse_care.json`).
CareConfig::from_json(text: &str) -> Result<Self, String> // Parses `horse_care.json` text and checks it.
CareConfig::from_repo() -> Result<Self, String> // Loads `data/horse_care.json`.
CareConfig::validate(&self) -> Result<(), String> // Checks that the values are in a playable range.
pub struct HorseCare { fed: f32, saddled: bool, barded: bool, name: String } // The owned horse's care state: how fed it is, whether it has a saddle or barding on, and its name.
pub fn tick_fed(care: &mut HorseCare, dt: f32, galloping: bool, cfg: &CareConfig) // Fed falls while time passes, and faster while galloping. Clamped to 0..feed_max.
pub fn is_hungry(care: &HorseCare, cfg: &CareConfig) -> bool // True when the horse is hungry (no gallop).
pub fn try_feed(care: &mut HorseCare, bag: &mut Inventory, cfg: &CareConfig,) -> Result<String, &'static str> // Feeds the horse one food item from the bag (the first food in id order that the bag holds).
pub fn try_saddle(care: &mut HorseCare, bag: &mut Inventory) -> Result<String, &'static str> // Puts a saddle on the horse, using one saddle item from the bag.
pub fn try_barding(care: &mut HorseCare, bag: &mut Inventory, item: &str) -> Result<(), &'static str> // Fits horse barding from the bag (V10 V7): one `item` gives the horse armor for good.
pub fn whistle_ready(cooldown_s: f32) -> bool // The whistle is ready when its cooldown has run out.
pub fn pick_name(seed: u64, cfg: &CareConfig) -> String // A name from the list, the same for the same seed. Seeds 0..8 give 8 different names.
pub fn buy_horse(wallet: &mut Wallet, has_horse: bool, cfg: &CareConfig) -> Result<(), String> // Buys a horse with dollars from the wallet. Only one horse at a time.

game_world/src/horses/config.rs
pub struct HorseConfig { food_items: Vec<String>, feeds_needed: u32, feed_range_m: f32, feed_trust_gain: f32, eat_seconds: f32, feed_cooldown_sec: f32, calm_trust_max: f32, calm_down_sec: f32, approach_range_m: f32, crouch_trust_per_sec: f32, walk_trust_per_sec: f32, sprint_threshold_mps: f32, scare_sprint_range_m: f32, loud_noise_min_radius_m: f32, scare_trust_loss: f32, shot_trust_loss: f32, rear_range_m: f32, rear_seconds: f32, flee_seconds: f32, walk_speed_mps: f32, trot_speed_mps: f32, gallop_speed_mps: f32, follow_distance_m: f32, stop_distance_m: f32, walk_start_distance_m: f32, trot_down_distance_m: f32, trot_up_distance_m: f32, gallop_down_distance_m: f32, gallop_up_distance_m: f32, teleport_distance_m: f32, teleport_behind_m: f32, active_radius_m: f32, throttle_radius_m: f32, throttle_step_sec: f32, max_health: f32, hud_show_range_m: f32 } // Gameplay, taming, scare, and follow parameters for horses (`data/horse.json`).
HorseConfig::from_json(text: &str) -> Result<Self, String> // Parses `HorseConfig` from JSON text and validates all ranges.
HorseConfig::from_file(path: &Path) -> Result<Self, String> // Loads `HorseConfig` from a JSON file on disk.
HorseConfig::from_repo() -> Result<Self, String> // Loads `HorseConfig` from the repository's `data/horse.json`.
HorseConfig::validate(&self) -> Result<(), String> // Validates that all horse config fields are within valid gameplay ranges.

game_world/src/horses/danger.rs
pub struct DangerConfig { badly_hurt_below: f32, throw_damage: f32, get_up_seconds: f32, flee_clear_m: f32, feed_heal_hp: f32, bandage_heal_hp: f32, stable_heal_per_second: f32, bandage_item: String, dead_body_seconds: f32, hurt_clip_cooldown_sec: f32, flee_seconds: f32, max_health: f32 } // Danger and healing numbers (`data/horse_danger.json`, plus `fleeSeconds` and `maxHealth` from `data/horse.json`).
DangerConfig::from_json(text: &str) -> Result<Self, String> // Parses the danger numbers from JSON text (`flee_seconds` and `max_health` keep their defaults).
DangerConfig::from_repo() -> Result<Self, String> // Loads `data/horse_danger.json` and takes `fleeSeconds` and `maxHealth` from `data/horse.json`.
DangerConfig::validate(&self) -> Result<(), String> // Checks that every value is in a playable range.
pub fn throw_damage(cfg: &DangerConfig) -> f32 // Damage the rider takes when thrown.
pub fn get_up_seconds(cfg: &DangerConfig) -> f32 // Seconds the rider needs to get up after a throw.
pub enum HorseMood { Calm, Fleeing, Dead } // Mood of one horse. `Dead` is final.
pub enum HorseEvent { Hit, BadlyHurt, Thrown, FleeStart, FleeEnd, Died, FedHeal, BandageHeal, BodyGone } // Something that happened to a horse's health. Only the HUD and notice code turns these into text.
pub struct HorseHealth { hp: f32, max: f32, mood: HorseMood, flee_s: f32, body_s: f32, hurt_clip_cd: f32 } // Health, mood and timers of one horse.
HorseHealth::new(cfg: &DangerConfig) -> Self // A healthy, calm horse at full health.
HorseHealth::from_saved(hp: f32, dead: bool, flee_s: f32, cfg: &DangerConfig) -> Self // Restores a saved horse. `flee_s > 0` means it was fleeing. A dead horse has no body timer left.
HorseHealth::to_saved(&self) -> (f32, bool, f32) // The saved values: (hp, dead, flee_s). A horse that was fleeing with 0 seconds saved loads as calm.
HorseHealth::is_dead(&self) -> bool
HorseHealth::is_fleeing(&self) -> bool
HorseHealth::hp_fraction(&self) -> f32 // Health as 0.0..=1.0 (0 when max is 0).
HorseHealth::take_hit(&mut self, dmg: f32, ridden: bool, cfg: &DangerConfig) -> Vec<HorseEvent> // One hit. A dead horse ignores it. A hit to 0 is only `Hit` + `Died` (a dead horse does not flee).
HorseHealth::tick(&mut self, dt: f32, zombie_within_clear: bool, cfg: &DangerConfig) -> Vec<HorseEvent> // Time passes. Counts down the clip cooldown, the flee timer and the body timer.
HorseHealth::heal_feed(&mut self, cfg: &DangerConfig) -> Vec<HorseEvent> // Feeding heals a little. Does nothing on a dead horse. Does not stop a flee.
HorseHealth::heal_bandage(&mut self, cfg: &DangerConfig) -> Vec<HorseEvent> // A bandage heals a lot. Does nothing on a dead horse. Does not stop a flee.
HorseHealth::stable_heal_tick(&mut self, cfg: &DangerConfig, dt: f32) // Heals a horse standing in its stable, per second of `dt`. Never revives a dead horse.

game_world/src/horses/follow.rs
pub fn follow_step(horse: &mut TamedHorse, player_pos: Vec3, camera_forward: Vec3, free_spot: &dyn Fn(Vec3) -> Option<Vec3>, cfg: &HorseConfig,) -> Vec3 // Steps companion follow/stay behavior for a tamed horse, returning desired horizontal velocity (m/s).

game_world/src/horses/mod.rs
pub mod bags
pub mod care
pub mod danger
pub mod ride
pub mod ride_run

game_world/src/horses/ride.rs
pub enum Gait { Idle, Walk, Trot, Gallop } // Gait the ridden horse is using. `clip()` names the matching animation.
Gait::clip(self) -> &'static str // Animation clip name for this gait.
pub struct RideConfig { mount_range_m: f32, mount_seconds: f32, dismount_seconds: f32, mount_max_speed_mps: f32, dismount_max_speed_mps: f32, gallop_stamina_min: f32, gallop_drain_per_sec: f32, walk_regen_per_sec: f32, idle_regen_per_sec: f32, trot_regen_per_sec: f32, max_slope_deg: f32, slope_speed_divisor_deg: f32, slope_floor_factor: f32, shallow_max_depth_m: f32, shallow_speed_factor: f32, rider_seat_offset_m: [f32; 3], rider_side_offset_m: f32, seat_height_m: f32, chase_back_m: f32, chase_up_m: f32, chase_aim_above_back_m: f32, dismount_lift_m: f32, turn_deg_per_sec: f32, run: RunConfig, walk_speed_mps: f32, trot_speed_mps: f32, gallop_speed_mps: f32 } // Riding parameters (`data/horse_ride.json`), plus gait speeds copied from `data/horse.json`.
RideConfig::set_speeds(&mut self, horse: &HorseConfig) // Copies the three gait speeds from the horse config (`data/horse.json`).
RideConfig::from_json(text: &str) -> Result<Self, String> // Parses `horse_ride.json` text (speeds come from the default horse config) and validates it.
RideConfig::from_repo() -> Result<Self, String> // Loads `data/horse_ride.json` and the gait speeds from `data/horse.json`.
RideConfig::validate(&self) -> Result<(), String> // Checks that the values are in a playable range.
pub fn gait_from_keys(forward: bool, sprint: bool, walk: bool) -> Gait // Gait from held keys: W + C = walk, W + Shift = gallop, W = trot, nothing = idle.
pub fn speed_for(gait: Gait, cfg: &RideConfig) -> f32 // Speed in m/s for a gait, from the config's gait speeds.
pub fn step_gait(state: &mut RideState, wanted: Gait, dt: f32, cfg: &RideConfig) -> Gait // Advances stamina for `dt` seconds and returns the gait actually used.
pub fn slope_factor(uphill_deg: f32, cfg: &RideConfig) -> Option<f32> // Speed factor going uphill: `None` above `max_slope_deg` (blocked); downhill is not slowed.
pub fn water_factor(depth_m: f32, cfg: &RideConfig) -> Option<f32> // Speed factor in water of `depth_m` (0 = dry). `None` when too deep for the horse.
pub fn mount_check(horse_speed: f32, dist_m: f32, saddled: bool, cfg: &RideConfig,) -> Result<(), &'static str> // Checks whether the player may mount the horse now.
pub fn dismount_check(horse_speed: f32, cfg: &RideConfig) -> Result<(), &'static str> // Checks whether the rider may get off at this horse speed.
pub struct RideState { stamina: f32, gait: Gait } // Live riding state: current stamina (0..100) and the gait last used.

game_world/src/horses/ride_run.rs
pub struct RunConfig { limit_s: f32, stuck_s: f32, progress_m: f32, arrive_m: f32, teleport_m: f32, mount_retry_s: f32, mount_limit_s: f32, stall_m: f32, stall_s: f32, avoid_deg: f32, avoid_s: f32, avoid_repeat_extra_s: f32, gallop_stamina: f32, walk_below_stamina: f32, steer_dead_deg: f32, waypoint_reach_m: f32 } // The scripted ride run's limits and route rules.

game_world/src/horses/save.rs
pub const HORSE_SAVE_ID: &str // Key inside `systems.extra` for saved horses (`extra["horses"]`).
pub struct HorseRecord { id: u64, wild_uid: Option<u64>, coat: HorseCoat, name: String, mode: HorseMode, x: f32, y: f32, z: f32, yaw: f32, fed: f32, saddled: bool, barded: bool, breed: Breed, hp: f32, dead: bool, flee_s: f32 } // Serializable snapshot of one tamed horse.
HorseRecord::from_horse(h: &TamedHorse) -> Self // Builds a save record from a live `TamedHorse` (with the default care: fed, no saddle).
HorseRecord::to_horse(&self) -> TamedHorse // Reconstructs a `TamedHorse` from a saved record in idle rest pose.
pub struct HorseSaveData { horses: Vec<HorseRecord>, tamed_wild_ids: Vec<u64>, care: HorseCare } // Complete saved horse state (`extra["horses"]`).
pub fn to_save(horses: &[TamedHorse], tamed_wild_ids: &[u64]) -> serde_json::Value // Serializes the tamed horse list and `tamed_wild_ids` into JSON for `systems.extra["horses"]`.
pub fn to_save_with_care(horses: &[TamedHorse], tamed_wild_ids: &[u64], care: &HorseCare,) -> serde_json::Value // Like `to_save`, and each record also keeps the horse's `fed` and `saddled` (R52-06). Health is full.
pub fn to_save_with_health(horses: &[TamedHorse], tamed_wild_ids: &[u64], care: &HorseCare, health: &HorseHealth,) -> serde_json::Value // Like `to_save_with_care`, and each record also keeps the horse's `health` (`hp`, `dead`,
pub fn from_save(val: &serde_json::Value) -> HorseSaveData // Restores horse save data from JSON, tolerating missing, empty, or malformed fields safely.

game_world/src/horses/state.rs
pub enum HorseCoat { Bay, Chestnut, Black, Dapple } // Available coat colors for wild and tamed horses.
HorseCoat::all() -> &'static [HorseCoat] // All four coat variants in canonical index order (0..4).
HorseCoat::model_name(&self) -> &'static str // Asset model name for this coat (`horse_bay`, `horse_chestnut`, `horse_black`, `horse_dapple`).
HorseCoat::label(&self) -> &'static str // Human-readable coat label for HUD and prompts.
HorseCoat::from_str_loose(s: &str) -> Self // Parses a coat name case-insensitively (accepts `"bay"` or `"horse_bay"`), defaulting to `Bay`.
pub enum HorseMode { Follow, Stay } // Companion behavior order for a tamed horse (`E` toggles Follow / Stay).
HorseMode::label(&self) -> &'static str // Human-readable mode label.
HorseMode::from_str_loose(s: &str) -> Self // Parses a mode string case-insensitively, defaulting to `Follow`.
pub struct TamedHorse { id: u64, wild_uid: Option<u64>, coat: HorseCoat, name: String, mode: HorseMode, position: Vec3, yaw: f32, clip: String, speed: f32 } // Persistent state of a player's tamed horse.
TamedHorse::breed(&self) -> Breed // The horse's breed (V10 V7): seeded by its id, so the same horse always keeps the same breed.
pub struct WildTameState { trust: f32, feeds: u32, eat_timer: f32, feed_cooldown: f32, calm_trust: f32, spooked: bool, spook_timer: f32 } // Per-horse taming progress while a wild horse is being approached and fed.
pub enum TameOutcome { None, Eating, Fed, Tamed, Spooked } // Result of a taming tick or scare event for a wild horse.

game_world/src/horses/taming.rs
pub fn scare(state: &mut WildTameState, loss: f32, dist: f32, cfg: &HorseConfig,) -> TameOutcome // Applies a scare event to a wild horse.
pub fn apply_shot_scare(state: &mut WildTameState, dist: f32, cfg: &HorseConfig,) -> TameOutcome // Applies gunshot scare directly when a shot hits or passes near a wild horse.
pub fn try_feed(state: &mut WildTameState, dist: f32, bag: &mut Inventory, cfg: &HorseConfig,) -> Result<String, &'static str> // Attempts to feed one accepted food item (`apple`, `carrot`, `wheat`) from `bag` to a wild horse.
pub fn tame_tick(state: &mut WildTameState, horse_pos: Vec3, player_pos: Vec3, crouching: bool, sprinting: bool, speed: f32, noises: &[(Vec3, f32)], dt: f32, cfg: &HorseConfig,) -> TameOutcome // Advances one simulation step of wild-horse taming: timers, scares, calm approach trust, and completion.

game_world/src/lib.rs
pub mod animal_fights
pub mod animals
pub mod crows
pub mod dogs
pub mod gadgets
pub mod livestock
pub mod grenade
pub mod guns_fire
pub mod horse_herds
pub mod horses
pub mod melee
pub mod melee_depth
pub mod melee_guard
pub mod orders
pub mod pens
pub mod projectiles
pub mod raiders
pub mod radio
pub mod region
pub mod road_events
pub mod safe_house

game_world/src/livestock/animal.rs
pub struct PenOutput { products: u32, newborn: bool } // What one day of pen life made.
pub struct PennedAnimal { species: String, hp: f32, stock_days: f32, product_progress: f32 }
PennedAnimal::new(spec: &SpeciesSpec) -> Self // A new animal at full health with no feed.
PennedAnimal::is_alive(&self) -> bool
PennedAnimal::is_thin(&self) -> bool
PennedAnimal::feed(&mut self, spec: &SpeciesSpec, item_id: &str) -> bool // Adds feed from one item. Returns false when the item is not feed for this species
PennedAnimal::advance(&mut self, spec: &SpeciesSpec, dt_days: f32, rng: &mut LivestockRng) -> PenOutput // Runs `dt_days` of pen life. Fed time makes products and may breed; unfed time costs health.

game_world/src/livestock/config.rs
pub struct SpeciesSpec { id: String, name: String, feed_items: Vec<String>, feed_days_per_item: f32, max_hp: f32, starve_hp_per_day: f32, product: Option<String>, product_per_day: f32, product_amount: u32, breed_chance_per_day: f32 } // One animal kind kept in a pen (chicken, goat, rabbit).
pub struct SnareConfig { catch_chance_per_hour: f32, max_bush_distance_m: f32, catch_species: String, catch_item: String } // Wire snare numbers.
pub struct WildSpawn { species: String, count: u32 } // How many wild animals of one species spawn near the farms and forest edges.
pub struct WildConfig { spawns: Vec<WildSpawn>, wander_radius_m: f32, wander_speed_mps: f32, hop_height_m: f32, hop_period_s: f32, lure_range_m: f32 } // Wild animal roaming numbers.
pub struct LivestockConfig { species: Vec<SpeciesSpec>, snare: SnareConfig, wild: WildConfig } // Everything in `data/livestock.json`.
LivestockConfig::from_repo() -> Result<Self, String> // Loads `data/livestock.json` from the repository path.
LivestockConfig::from_path(path: &Path) -> Result<Self, String> // Loads the config from a JSON file at `path`.
LivestockConfig::from_json(json: &str) -> Result<Self, String> // Parses the config from a JSON string.
LivestockConfig::species(&self, id: &str) -> Option<&SpeciesSpec> // Finds one species by id.

game_world/src/livestock/mod.rs

game_world/src/livestock/rng.rs
pub struct LivestockRng { state: u64 } // Seeded generator. The same seed always gives the same rolls.
LivestockRng::new(seed: u64) -> Self
LivestockRng::next_u64(&mut self) -> u64 // Next 64 random bits.
LivestockRng::next_unit(&mut self) -> f32 // Random number in `[0, 1)`.

game_world/src/livestock/snare.rs
pub fn catch_chance(cfg: &SnareConfig, hours: f32) -> f32 // Chance that a snare catches something during `hours` of game time.
pub fn can_place_near_bush(cfg: &SnareConfig, distance_to_bush_m: f32) -> bool // True when a snare may be placed this far from the nearest bush.
pub struct Snare { set: bool, caught: bool } // One placed snare. `set` means it is on the ground, `caught` means it holds an animal.
Snare::place(&mut self) -> bool // Sets the snare. Returns false if one is already on the ground.
Snare::advance(&mut self, cfg: &SnareConfig, hours: f32, rng: &mut LivestockRng) -> bool // Runs `hours` of game time. Returns true on the step that catches an animal.
Snare::collect(&mut self) -> bool // Takes the animal out of a caught snare. The snare is then gone. Returns true if

game_world/src/livestock/wander.rs
pub fn wander_target(home: Vec2, radius: f32, roll_angle: f32, roll_dist: f32) -> Vec2 // A wander spot inside a circle of `radius` around `home`. `roll_angle` and `roll_dist` are
pub fn step_toward(pos: Vec2, target: Vec2, speed: f32, dt: f32) -> Vec2 // Moves `pos` toward `target` by at most `speed * dt`. Lands exactly on the target when close.
pub fn hop_height(t: f32, period: f32, height: f32) -> f32 // Height above the ground of a hop at time `t` (seconds). Always 0..=`height`.
pub fn lure_in_range(dist_m: f32, range_m: f32) -> bool // True when food in hand is close enough to lure an animal.
pub fn idle_bob(species: &str, clock: f32, hop_height_m: f32, hop_period_s: f32) -> f32 // Height offset of the small idle bob of one animal at `clock` seconds:

game_world/src/melee.rs
pub struct Attacker { id: u64, position: Vec3, facing: Vec3, eye: Vec3 } // The one who swings. `facing` gives the swing direction; its height is ignored.
pub struct MeleeTarget { id: u64, position: Vec3, radius: f32 } // A living thing that can be hit. `position` is its feet.
pub struct MeleeHit { target: u64, damage: DamageInfo, knockback: Vec3, stagger: f32 } // One target struck by a swing, ready to apply.
pub enum SwingState { Idle, WindingUp, CoolingDown } // Where a swing is. A swing can be cooling down while it is winding up.
pub struct MeleeSwing { cooldown_left: f32, windup: Option<Windup>, noise: Option<Noise>, aim_pitch: f32, bleed_chance: f32, swings: u32 } // The state of one melee weapon user. Keep one per player.
MeleeSwing::new() -> Self
MeleeSwing::state(&self) -> SwingState
MeleeSwing::set_aim_pitch(&mut self, pitch: f32) // Sets the aim pitch (radians, camera pitch) used to pick the hit height on a target.
MeleeSwing::set_bleed_chance(&mut self, chance: f32) // Sets the chance (0..1) that a melee hit procs a bleeding wound (nail wrap).
MeleeSwing::try_start(&mut self, weapon: &WeaponDef, stamina: &mut Stamina) -> bool // Starts a swing if no swing is winding up or cooling down, and stamina covers the cost.
MeleeSwing::cancel(&mut self) // Stops a windup in progress, for example when switching weapon. The cooldown keeps running,
MeleeSwing::update(&mut self, dt: f32, attacker: Attacker, targets: &[MeleeTarget], physics: &PhysicsWorld,) -> Vec<MeleeHit> // Advances the cooldown and the windup. Returns the hits when the windup ends (once per swing).
MeleeSwing::take_noise(&mut self) -> Option<Noise> // The noise from the last swing that resolved. Returns it once, then None until the next swing.
pub fn gun_bash(gun: &WeaponDef) -> WeaponDef // The melee version of a gun, used when its magazine and spare ammo are both empty (GunBash.cs).

game_world/src/melee_depth/config.rs
pub struct ChargeConfig { min_seconds: f32, full_seconds: f32, max_damage_mult: f32, max_stagger_mult: f32, max_knockback_mult: f32, max_stamina_mult: f32, max_windup_mult: f32 } // Charged heavy swing ramp: hold attack past `minSeconds`, full power at `fullSeconds`.
pub struct MeleeDepthConfig { version: u32, body_height_m: f32, hip_height_m: f32, head_height_m: f32, head_damage_mult: f32, leg_damage_mult: f32, head_stagger_mult: f32, charge: ChargeConfig } // Hit-zone heights and multipliers for melee hits.
MeleeDepthConfig::from_json(s: &str) -> Result<Self, String> // Parses the configuration from a JSON string.
MeleeDepthConfig::from_repo() -> Result<Self, String> // Loads `data/melee_depth.json` from the repository root.
MeleeDepthConfig::shared() -> &'static Self // The shared configuration, loaded once. Falls back to the defaults if the file is missing.

game_world/src/melee_depth/mod.rs
pub enum HitZone { Head, Torso, Legs } // Where a melee hit landed on a body, by height above the feet.
pub struct ChargeScale { damage: f32, stagger: f32, knockback: f32, stamina: f32, windup: f32 } // Multipliers for one swing, from how long attack was held. All 1.0 for a normal swing.
pub fn config() -> &'static MeleeDepthConfig // The shared tuning (`data/melee_depth.json`).
pub fn zone_for(height_m: f32, cfg: &MeleeDepthConfig) -> HitZone // The zone of a hit `height_m` above the target's feet.
pub fn zone_damage_mult(zone: HitZone, cfg: &MeleeDepthConfig) -> f32 // Damage multiplier for a zone: head crits, legs do less, torso is normal.
pub fn zone_stagger_mult(zone: HitZone, cfg: &MeleeDepthConfig) -> f32 // Stagger multiplier for a zone (a head hit rocks a zombie harder).
pub fn clamp_body_height(height_m: f32, cfg: &MeleeDepthConfig) -> f32 // Clamps an aim point onto a target body: never below the feet, never above the head.
pub fn charge_scale(held_seconds: f32, cfg: &MeleeDepthConfig) -> ChargeScale // Charge multipliers for an attack held `held_seconds`. Flat 1.0 below `min_seconds`,

game_world/src/melee_guard.rs
pub struct ShoveConfig { range: f32, arc_deg: f32, max_targets: usize, stamina_cost: f32, push: f32, stagger_seconds: f32, cooldown: f32, clip: String, clip_speed: f32, immune_kinds: Vec<String> } // Tuning parameters for melee shove.
pub struct BlockConfig { arc_deg: f32, damage_scale: f32, stamina_per_hit: f32, drain_per_second: f32, min_stamina: f32, break_seconds: f32, hit_clip: String } // Tuning parameters for melee block.
pub struct GuardConfig { version: u32, tap_seconds: f32, shove: ShoveConfig, block: BlockConfig } // Tuning parameters for melee shove and block.
GuardConfig::from_json(s: &str) -> Result<Self, String> // Parses a guard configuration from a JSON string.
GuardConfig::from_repo() -> Result<Self, String> // Loads `data/melee_guard.json` from the repository root.
pub struct GuardInput { held: bool, can_guard: bool } // Per-frame guard input from the player.
pub enum GuardEvent { None, Shove, BlockStart, BlockEnd, GuardBroken } // Event emitted by `GuardState::update`.
pub struct GuardState { held_time: f32, blocking: bool, shove_cooldown: f32, break_left: f32, was_held: bool } // Player melee shove and block state.
GuardState::update(&mut self, dt: f32, input: GuardInput, stamina: &mut Stamina, cfg: &GuardConfig,) -> GuardEvent // One frame. Press starts timing; held past `tap_seconds` starts blocking (if stamina >=
GuardState::is_blocking(&self) -> bool // True while the player is actively holding a block.
GuardState::filter_bite(&mut self, damage: f32, player_pos: Vec3, player_yaw: f32, attacker: Option<Vec3>, stamina: &mut Stamina, cfg: &GuardConfig,) -> (f32, bool) // Filters one zombie bite on the player. Returns `(damage_to_take, blocked)`.
pub fn shove_targets(position: Vec3, facing: Vec3, targets: &[MeleeTarget], cfg: &GuardConfig, out: &mut Vec<(u64, Vec3)>,) // Targets a shove reaches, nearest first, at most `max_targets`: pushes `(id, push_velocity)`

game_world/src/orders/config.rs
pub struct OrdersConfig { wheel_hold_seconds: f32, attack_range_m: f32, loot_radius_m: f32, retreat_distance_m: f32, scout_ahead_m: f32, scout_seconds: f32, loot_seconds: f32, dog_specialty_level: u32, dog_xp_per_bite: u32, dog_xp_per_level: u32, dog_tracker_radius_m: f32, dog_guard_range_bonus_m: f32, dog_guard_cooldown_factor: f32, dog_pack_weight_bonus: f32 } // One order-wheel and dog-training setup from `data/orders.json`.
OrdersConfig::from_repo() -> Result<Self, String> // Loads `data/orders.json` from the repository path.
OrdersConfig::from_path(path: &Path) -> Result<Self, String> // Loads `OrdersConfig` from a JSON file at `path`.
OrdersConfig::from_json(json: &str) -> Result<Self, String> // Parses `OrdersConfig` from a JSON string and checks the numbers.
OrdersConfig::validate(&self) -> Result<(), String> // Checks that every number is in a playable range.

game_world/src/orders/mod.rs
pub mod config
pub mod specialty
pub mod state

game_world/src/orders/specialty.rs
pub enum DogSpecialty { None, Tracker, Guard, Packhound } // What a trained dog is especially good at.
DogSpecialty::label(self) -> &'static str
DogSpecialty::from_str_loose(s: &str) -> Self
DogSpecialty::at_level(level: u32, seed: u64, cfg: &OrdersConfig) -> Self // The specialty a dog gets at `level`: none below `dogSpecialtyLevel`, else one of the
DogSpecialty::tracker_radius_m(self, cfg: &OrdersConfig) -> Option<f32> // Tracker: radius of the zombie marks on the compass, or None for other specialties.
DogSpecialty::guard_bite_range_bonus_m(self, cfg: &OrdersConfig) -> f32 // Guard: extra bite reach in metres.
DogSpecialty::guard_bite_cooldown_factor(self, cfg: &OrdersConfig) -> f32 // Guard: bite cooldown multiplier (below 1 bites faster).
DogSpecialty::pack_weight_bonus(self, cfg: &OrdersConfig) -> f32 // Packhound: extra pack weight in kg.
pub struct DogProgress { xp: u32, level: u32, specialty: DogSpecialty } // A dog's training: XP, level and specialty. Saved with the dog.
DogProgress::new() -> Self
DogProgress::xp(&self) -> u32
DogProgress::level(&self) -> u32
DogProgress::specialty(&self) -> DogSpecialty
DogProgress::add_xp(&mut self, amount: u32, seed: u64, cfg: &OrdersConfig) -> Option<DogSpecialty> // Adds XP. Returns the new specialty when this unlocks one.
DogProgress::set_specialty(&mut self, specialty: DogSpecialty) // Sets the specialty directly (a future choice menu or a save).
DogProgress::xp_to_next(&self, cfg: &OrdersConfig) -> u32 // XP still needed for the next level.
DogProgress::to_json(&self) -> serde_json::Value // Save shape: `{"xp", "level", "specialty"}`.
DogProgress::from_json(value: Option<&serde_json::Value>) -> Self // Reads the save shape, tolerating missing or old fields.
pub fn tracker_marks(player: Vec3, zombies: &[(u64, Vec3, bool)], radius: f32, max: usize,) -> Vec<(u64, Vec3)> // Live zombies within `radius` of the player, nearest first, at most `max` marks.

game_world/src/orders/state.rs
pub enum SquadOrder { Follow, HoldPosition, AttackTarget, LootNearby, Retreat, ScoutAhead } // One choice on the order wheel, in wheel order (slot 0 is the top).
SquadOrder::slot(self) -> usize
SquadOrder::from_slot(slot: usize) -> Option<Self>
SquadOrder::label(self) -> &'static str // Text on the wheel and in the HUD message.
pub const AIM_DEADZONE: f32 // Smallest aim length (in mouse pixels) that selects a slot.
pub const AIM_MAX: f32 // Aim is clamped to this length so the angle stays stable.
pub fn slot_for_aim(aim: Vec2, slots: usize) -> Option<usize> // Which wheel slot an aim vector points at. Screen coordinates: +x right, +y down.
pub struct OrderWheel { open: bool, held: f32, aim: Vec2, hovered: Option<usize> } // Hold-to-open order wheel. The key opens it after `wheelHoldSeconds`; the mouse (or the
OrderWheel::new() -> Self
OrderWheel::is_open(&self) -> bool
OrderWheel::hovered_slot(&self) -> Option<usize>
OrderWheel::hovered_order(&self) -> Option<SquadOrder>
OrderWheel::aim(&self) -> Vec2
OrderWheel::set_hover(&mut self, slot: Option<usize>) // Chooses a slot directly (number keys 1..6). Ignored while the wheel is closed, and an
OrderWheel::update(&mut self, held: bool, mouse_delta: (f32, f32), dt: f32, cfg: &OrdersConfig,) -> Option<SquadOrder> // One frame of the wheel. `held` is the key, `mouse_delta` the mouse motion of this frame.
OrderWheel::cancel(&mut self) // Closes the wheel without picking anything (menu opened, player died...).
pub struct MemberOrder { order: SquadOrder, anchor: Option<Vec3>, target_id: Option<u64>, timer: f32 } // The order of one follower and where it is walking for it.
MemberOrder::new() -> Self
MemberOrder::order(&self) -> SquadOrder
MemberOrder::anchor(&self) -> Option<Vec3>
MemberOrder::target_id(&self) -> Option<u64>
MemberOrder::timer(&self) -> f32
MemberOrder::is_active(&self) -> bool // True when the order is more than plain following.
MemberOrder::apply(&mut self, order: SquadOrder, member: Vec3, player: Vec3, forward: Vec3, target: Option<(u64, Vec3)>, loot: Option<Vec3>, cfg: &OrdersConfig,) // Gives a new order. The anchor is where the follower should walk for it.
MemberOrder::step(&mut self, dt: f32, member: Vec3, player: Vec3, target: Option<(u64, Vec3)>, cfg: &OrdersConfig,) -> Option<SquadOrder> // One frame of the order. Keeps the anchor on a moving target and ends timed orders.
pub fn nearest_point(from: Vec3, points: &[Vec3], radius: f32) -> Option<Vec3> // The nearest of `points` within `radius` of `from` (flat distance).
pub fn pick_attack_target(player: Vec3, forward: Vec3, zombies: &[(u64, Vec3, bool)], range_m: f32,) -> Option<(u64, Vec3)> // The live zombie in front of the player that fits `range_m` best (closest, most centered).

game_world/src/pens/heal.rs
pub fn pen_heal(hp: f32, max: f32, per_second: f32, dt: f32) -> f32 // Adds `per_second * dt` health, capped at `max`. A dead animal (hp <= 0) stays dead.

game_world/src/pens/mod.rs

game_world/src/pens/pen_box.rs
pub struct PenBox { centre: Vec2, half: Vec2, yaw: f32 } // A flat box on the ground. `centre` is (x, z) in the world; `half` is the half size along the
PenBox::new(centre: Vec2, half: Vec2, yaw: f32) -> Self
PenBox::contains(&self, p: Vec3) -> bool // True when a world point is inside the box. Height (y) is ignored.

game_world/src/projectiles/mod.rs
pub mod sim
pub mod types

game_world/src/projectiles/sim.rs
pub struct ProjectileSim { projectiles: Vec<Projectile>, rng: GunRng } // Pure simulation of active projectiles across time steps.
ProjectileSim::new(seed: u64) -> Self
ProjectileSim::spawn(&mut self, projectile: Projectile)
ProjectileSim::len(&self) -> usize
ProjectileSim::is_empty(&self) -> bool
ProjectileSim::projectiles(&self) -> &[Projectile]
ProjectileSim::step(&mut self, dt: f32, mut raycast: impl FnMut(Vec3, Vec3) -> Option<Hit>,) -> Vec<ProjectileEvent> // Advances the simulation by dt. Calls raycast(from, to) for each projectile to check
pub fn bow_shot(draw: f32, aim_origin: Vec3, aim_dir: Vec3, def: &WeaponDef) -> Projectile // Creates an arrow projectile fired from a bow based on draw amount (0..1).
pub fn spear_throw(aim_origin: Vec3, aim_dir: Vec3, def: &WeaponDef) -> Projectile // Creates a thrown spear projectile from a spear weapon definition.
pub fn raycast_projectile(from: Vec3, to: Vec3, targets: &[GunTarget], physics: &PhysicsWorld,) -> Option<Hit> // Finds the nearest collision segment along a ray from `from` to `to` against gun targets and the physics world.

game_world/src/projectiles/types.rs
pub enum ProjectileKind { Arrow, CrossbowBolt, ThrownSpear } // Projectile type: arrows from bows or thrown spears.
pub enum Hit { Zombie, World } // Result of a collision raycast along a projectile's flight path.
Hit::zombie(point: Vec3, id: u64, headshot: bool) -> Self
Hit::world(point: Vec3) -> Self
Hit::point(&self) -> Vec3
pub enum ProjectileEvent { HitZombie, HitWorld, Expired } // Events produced during projectile simulation steps.
ProjectileEvent::pickup(&self) -> Option<&str>
pub struct Projectile { pos: Vec3, vel: Vec3, kind: ProjectileKind, damage: f32, owner: Option<u64>, headshot_multiplier: f32, gravity: f32, max_flight_seconds: f32, flight_time: f32, pickup_chance: f32 } // One physical projectile flying through the world.
Projectile::new(pos: Vec3, vel: Vec3, kind: ProjectileKind, damage: f32, owner: Option<u64>,) -> Self

game_world/src/radio.rs
pub struct RadioConfig { use_radius_m: f32, prompt: String, used_prompt: String, line_seconds: f32, lines: Vec<String>, crate_id: String, map_label: String } // Configuration for the rooftop radio console, loaded from `data/radio.json`.
RadioConfig::from_repo() -> Result<Self, String> // Loads `data/radio.json` from the repository path.
RadioConfig::from_path(path: &Path) -> Result<Self, String> // Loads `RadioConfig` from a JSON file at `path`.
RadioConfig::from_json(json: &str) -> Result<Self, String> // Parses `RadioConfig` from a JSON string.
pub struct RadioState { used: bool } // Persistent state of the rooftop radio (`systems.extra["metro_radio"]`).
RadioState::to_json(&self) -> serde_json::Value // Serializes the radio state for `systems.extra["metro_radio"]`.
RadioState::from_json(value: &serde_json::Value) -> Self // Restores the radio state from JSON; missing or invalid values default to not used.
pub struct RadioOutcome { lines: Vec<String>, unlock_crate: String } // Result of activating the radio for the first time.
pub fn radio_prompt<'a>(state: &RadioState, player_pos: Vec3, console_pos: Vec3, cfg: &'a RadioConfig,) -> Option<&'a str> // Returns the HUD prompt when `player_pos` is within `cfg.use_radius_m` (3D) of `console_pos`.
pub fn use_radio(state: &mut RadioState, player_pos: Vec3, console_pos: Vec3, cfg: &RadioConfig,) -> Option<RadioOutcome> // Uses the radio if in 3D range and not yet used; returns lines and crate ID on first use only.

game_world/src/raiders/ai.rs
pub struct AiInput<'a> { player: Vec3, player_alive: bool, player_visibility: f32, zombies: &'a [(u64, Vec3, bool)], cover_points: &'a [Vec3], los: &'a dyn Fn(Vec3, Vec3) -> bool, ground: &'a dyn Fn(f32, f32) -> Option<f32>, cfg: &'a RaiderConfig, rng: &'a mut RaiderRng } // The world as one raider sees it this tick.
pub struct AiOutput { shot: Option<RaiderShot>, bite_damage: f32 } // What one raider decided this tick.
pub struct RaiderShot { raider_id: u64, from: Vec3, to: Vec3, target: RaiderTarget, damage: f32, hit: bool } // One shot: from the raider's eye toward the target's chest. `hit` is the loose accuracy roll.
pub fn step_ai(r: &mut Raider, dt: f32, input: &mut AiInput) -> AiOutput // Runs one tick of one raider and returns its shot and any bite it took.

game_world/src/raiders/config.rs
pub struct LootEntry { item: String, min: u32, max: u32, chance: f32 } // One possible item a dead raider drops.
pub struct RaiderConfig { max_active: usize, group_min: usize, group_max: usize, group_spread_m: f32, checkpoint_spacing_m: f32, checkpoint_chance: f32, spawn_radius_m: f32, min_spawn_distance_m: f32, despawn_radius_m: f32, respawn_seconds: f32, roam_interval_s: f32, roam_chance: f32, roam_min_m: f32, roam_max_m: f32, patrol_radius_m: f32, patrol_speed_mps: f32, chase_speed_mps: f32, patrol_pause_min_s: f32, patrol_pause_max_s: f32, sight_range_m: f32, sight_front_deg: f32, min_visibility: f32, alert_seconds: f32, lose_target_seconds: f32, fire_range_m: f32, preferred_range_m: f32, fire_interval_s: f32, shot_damage: f32, hit_chance: f32, zombie_hit_chance: f32, zombie_engage_range_m: f32, zombie_bite_range_m: f32, zombie_bite_damage: f32, zombie_bite_interval_s: f32, cover_below_health_frac: f32, cover_seconds: f32, health: f32, body_seconds: f32, body_radius: f32, eye_height_m: f32, chest_height_m: f32, head_height_m: f32, head_radius_m: f32, scrap_raider_faction: String, other_rep: i32, loot: Vec<LootEntry> } // Every raider number. Loaded from `data/raiders.json`.
RaiderConfig::from_repo() -> Result<Self, String> // Loads `data/raiders.json` from the repository path.
RaiderConfig::from_path(path: &Path) -> Result<Self, String> // Loads the config from a JSON file at `path`.
RaiderConfig::from_json(json: &str) -> Result<Self, String> // Parses and checks JSON text.
RaiderConfig::validate(&self) -> Result<(), String> // True when every number makes sense.

game_world/src/raiders/loot.rs
pub fn roll_loot(cfg: &RaiderConfig, rng: &mut RaiderRng) -> Vec<(String, u32)> // Rolls the loot table: each entry drops its own chance, with a count in min..=max.

game_world/src/raiders/mod.rs

game_world/src/raiders/placement.rs
pub struct CheckpointSpot { key: u64, position: Vec3, yaw: f32 } // One road checkpoint: a stable key (same spot every time) and where it stands.
pub fn checkpoint_spots(roads: &[Road], seed: u64, player: Vec3, cfg: &RaiderConfig, ground: &dyn Fn(f32, f32) -> Option<f32>,) -> Vec<CheckpointSpot> // Every checkpoint near `player` that the seed gives a group. The same seed and
pub fn roam_spot(player: Vec3, rng: &mut RaiderRng, cfg: &RaiderConfig, ground: &dyn Fn(f32, f32) -> Option<f32>,) -> Option<Vec3> // A random point 45..85 m around the player on loaded ground, for a roaming band.

game_world/src/raiders/rng.rs
pub struct RaiderRng { state: u64 } // A tiny seeded generator: the same seed gives the same raider groups and loot.
RaiderRng::new(seed: u64) -> Self // A generator from a seed. Zero is remapped so it never sticks.
RaiderRng::next_u64(&mut self) -> u64 // The next 64 random bits.
RaiderRng::next_f32(&mut self) -> f32 // A number in `[0, 1)`.
RaiderRng::range_f32(&mut self, min: f32, max: f32) -> f32 // A number in `[min, max)` (or `min` when the range is empty).
RaiderRng::range_usize(&mut self, min: usize, max: usize) -> usize // An integer in `[min, max)` (or `min` when the range is empty).
RaiderRng::chance(&mut self, chance: f32) -> bool // True with probability `chance`.

game_world/src/raiders/squad.rs
pub struct RaiderWorld<'a> { player: Vec3, player_alive: bool, player_visibility: f32, zombies: &'a [(u64, Vec3, bool)], ground: &'a dyn Fn(f32, f32) -> Option<f32>, los: &'a dyn Fn(Vec3, Vec3) -> bool, cover: &'a dyn Fn(Vec3, Vec3) -> Vec<Vec3> } // The world a raider tick reads.
pub struct RaiderFrame { shots: Vec<RaiderShot> } // What happened to the raiders this tick.
pub struct RaiderDeath { id: u64, group: u64, position: Vec3, killed_by_player: bool, loot: Vec<(String, u32)> } // A raider death: where, what dropped and whether the player did it.
pub struct Raiders { cfg: RaiderConfig, seed: u64, rng: RaiderRng, list: Vec<Raider>, next_id: u64, next_group: u64, roam_timer: f32, group_cooldowns: HashMap<u64, f32>, pending_deaths: Vec<RaiderDeath> } // All raiders of this world and the timers that spawn them.
Raiders::new(cfg: RaiderConfig, seed: u64) -> Self // A squad for `seed` with the given numbers.
Raiders::from_repo(seed: u64) -> Result<Self, String> // Loads `data/raiders.json` and makes a squad for `seed`.
Raiders::config(&self) -> &RaiderConfig
Raiders::raiders(&self) -> &[Raider] // Every raider, living or a body.
Raiders::active_count(&self) -> usize // Living raiders.
Raiders::take_deaths(&mut self) -> Vec<RaiderDeath> // Deaths since the last call, for loot drops and reputation.
Raiders::sync(&mut self, player: Vec3, roads: &[Road], ground: &dyn Fn(f32, f32) -> Option<f32>, no_spawn: &dyn Fn(Vec3) -> bool,) // Spawns checkpoint groups near the player and forgets raiders left far behind.
Raiders::tick(&mut self, dt: f32, world: &RaiderWorld) -> RaiderFrame // Steps every raider and returns this tick's shots. Kills wait in `take_deaths`.
Raiders::hit(&mut self, id: u64, damage: f32, _knockback: Vec3) -> bool // A hit from the player (gun, bow or melee). Returns true when it killed.
Raiders::gun_targets(&self) -> Vec<GunTarget> // Living raiders as gun targets.
Raiders::melee_targets(&self) -> Vec<MeleeTarget> // Living raiders as melee targets.
Raiders::spawn_ambush(&mut self, at: Vec3, want: usize, ground: &dyn Fn(f32, f32) -> Option<f32>,) -> usize // Spawns an ambush group at `at` (a roadside event). Returns how many appeared.

game_world/src/raiders/state.rs
pub const FIRST_RAIDER_ID: u64 // Raiders start their ids here so they never collide with zombies (from 100),
pub enum RaiderState { Patrol, Alert, Combat, Cover, Dead } // What a raider is doing. `Dead` is final; the body stays for a while.
pub enum RaiderTarget { Player, Zombie } // Who a raider is fighting.
pub enum RaiderAnim { Idle, Walk, Run, Aim, Fire, Die } // Animation state of a raider, mapped to a clip by the model code.
pub struct Raider { id: u64, group: u64, home: Vec3, patrol_point: Vec3, position: Vec3, yaw: f32, health: f32, max_health: f32, state: RaiderState, target: Option<RaiderTarget>, state_timer: f32, fire_timer: f32, bite_timer: f32, lost_timer: f32, cover_point: Option<Vec3>, cover_timer: f32, death_timer: f32, anim: RaiderAnim } // One armed raider.
Raider::new(id: u64, group: u64, at: Vec3, max_health: f32) -> Self // A fresh raider of a group at `at`, at full health.
Raider::health_fraction(&self) -> f32 // Health as 0.0..=1.0 (0 when max is 0).
Raider::is_dead(&self) -> bool // True once killed (the body may still be there).

game_world/src/region/config.rs
pub struct TerritoryDef { id: String, name: String, center: [f32; 2], radius: f32, kind: String, start_owner: String, population: u32 } // One territory on the region map.
pub struct RegionConfig { territories: Vec<TerritoryDef>, neighbours: Vec<[String; 2]>, food_per_worker: f32, food_per_person: f32, horde_growth: f32, horde_migrate_min: f32, horde_migrate_chance: f32, horde_migrate_frac: f32, threat_per_horde: f32, defence_per_pop: f32, defence_growth: f32, threat_from_defence: f32, takeover_chance: f32, takeover_spare_food: f32, takeover_spare_defence: f32, takeover_max_horde: f32, overrun_horde_per_pop: f32, focus_food_extra: f32, focus_defence_mult: f32, focus_supplies: f32, focus_balanced_frac: f32, leader_focus_bonus: f32, morale_food_surplus: f32, morale_hunger: f32, morale_leader: f32, morale_no_leader: f32, morale_threat: f32, morale_max: f32, home_territory: String, home_defence_floor: f32, squads: SquadConfig } // data/region.json. W1-LOGIC adds the tick numbers as new fields (with serde defaults).
pub struct SquadConfig { travel_days_per_step: u32, max_target_steps: u32, attack_power_per_unit: f32, roll_spread: f32, win_loss_factor: f32, lose_base_loss: f32, lose_extra_loss_per_ratio: f32, horde_cut_per_unit: f32, defend_power_per_unit: f32, defend_days: u32, scout_reveal_days: i32 } // data/region_squads.json: tuning for player squads (v3 W3).
RegionConfig::from_json(text: &str) -> Result<Self, String>
RegionConfig::from_repo() -> Result<Self, String>
RegionConfig::territory(&self, id: &str) -> Option<&TerritoryDef>

game_world/src/region/lords.rs
pub struct HordeLord { name: String, territory: String, strength: f32 }
pub struct LordsConfig { rise_horde: f32, growth_bonus: f32, threat_mult: f32, base_strength: f32, strength_per_horde: f32, max_strength: f32, slain_cut_frac: f32, names: Vec<String> } // data/region_lords.json: the lord names and tuning numbers.
LordsConfig::from_json(text: &str) -> Result<Self, String>
LordsConfig::from_repo() -> Result<Self, String>
pub fn lord_in<'a>(s: &'a RegionState, territory: &str) -> Option<&'a HordeLord> // The lord whose horde is in `territory`, if any.
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) // One daily pass of the Horde Lords rules. Called at the end of `tick::tick_day`, after the
pub fn step_day_with(s: &mut RegionState, cfg: &RegionConfig, lcfg: &LordsConfig, events: &mut Vec<RegionEvent>,) // `step_day` with an explicit config (for tests).
pub fn slay(s: &mut RegionState, name: &str) -> Option<RegionEvent> // Kills the named lord: cuts its territory's horde by the data fraction, removes the lord and
pub fn slay_with(s: &mut RegionState, lcfg: &LordsConfig, name: &str) -> Option<RegionEvent> // `slay` with an explicit config (for tests).

game_world/src/region/mod.rs
pub mod config
pub mod lords
pub mod orders
pub mod rng
pub mod rivals
pub mod squads
pub mod state
pub mod tick

game_world/src/region/orders.rs
pub enum RegionOrder { SetFocus, SetLeader, SendCaravan, SendSquad, Diplomacy }
RegionState::apply_order(&mut self, _cfg: &RegionConfig, order: &RegionOrder) -> Result<(), String> // Applies one order; Err holds a short reason the map screen can show.

game_world/src/region/rivals.rs
pub struct RivalFactionDef { goal: String, raid_chance: f32, raid_food_frac: f32, trade_food_per_day: f32, attack_chance: f32, attack_per_pop: f32, attack_defence_loss: f32, expand_max_horde: f32, expand_min_pop: u32, tribute_chance: f32, tribute_food: f32, tribute_days: u32, truce_cost_food: f32, allows_trade: bool, spread_chance: f32, spread_horde: f32, spread_threat_drop: f32 }
pub struct RivalsConfig { truce_break_chance: f32, tribute_from_day: i32, factions: BTreeMap<String, RivalFactionDef> }
RivalsConfig::from_json(text: &str) -> Result<Self, String>
RivalsConfig::from_repo() -> Result<Self, String>
RivalsConfig::faction(&self, id: &str) -> Option<&RivalFactionDef>
RivalsConfig::goal(&self, id: &str) -> &str // Goal of a faction; unknown factions or goals fall back to "hold".
pub fn relation<'a>(s: &'a RegionState, faction: &str) -> &'a str // The relation with a faction; missing means "neutral".
pub fn apply_diplomacy(s: &mut RegionState, cfg: &RegionConfig, faction: &str, action: &str,) -> Result<(), String> // Applies one diplomacy order ("truce", "trade", "tribute", "war") using data/region_rivals.json.
pub fn apply_diplomacy_with(s: &mut RegionState, _cfg: &RegionConfig, rcfg: &RivalsConfig, faction: &str, action: &str,) -> Result<(), String>
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) // One daily step for every rival faction. Emits events into `events`.
pub fn step_day_with(s: &mut RegionState, cfg: &RegionConfig, rcfg: &RivalsConfig, events: &mut Vec<RegionEvent>,)

game_world/src/region/rng.rs
pub fn next_u64(state: &mut u64) -> u64 // Next raw xorshift64 value (never zero).
pub fn next_f32(state: &mut u64) -> f32 // Next value in 0..1 (24 bits of precision).

game_world/src/region/squads.rs
pub enum SquadPhase { Travel, Stationed, Return } // Where a squad is on its trip.
pub struct Squad { from: String, to: String, size: u32, mission: String, days_left: u32, phase: SquadPhase, outcome: String }
pub fn send_squad(s: &mut RegionState, cfg: &RegionConfig, from: &str, to: &str, size: u32, mission: &str,) -> Result<(), String> // Validates and queues a squad order from a player holding; people leave the holding at once.
pub fn is_scouted(s: &RegionState, territory: &str) -> bool // True while a scout has revealed `territory` for today or later.
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) // Daily squad step: walk, resolve missions (attack/defend/scout), defend for N days, come home.

game_world/src/region/state.rs
pub const REGION_SAVE_ID: &str // Save key under systems.extra.
pub struct Territory { id: String, owner: String, population: u32, food: f32, defence: f32, horde: f32, threat: f32, focus: String, leader: Option<String>, morale: f32 } // One territory's live numbers.
pub struct Caravan { from: String, to: String, food: f32 } // Food sent from one player holding to another; arrives on the next daily tick.
pub enum RegionEvent { OwnerChanged, Overrun, HordeMoved, Rebelled, SquadReturned, Raided, TributeDemand, RelationChanged, LordRose, LordSlain } // Something that happened during a daily tick (shown as toasts / journal lines).
pub struct RegionState { day: i32, territories: Vec<Territory>, rng: u64, caravans: Vec<Caravan>, player_supplies: f32, squads: Vec<super::squads::Squad>, relations: std::collections::BTreeMap<String, String>, tribute_demands: BTreeMap<String, f32>, tribute_due: BTreeMap<String, i32>, pending_relations: BTreeMap<String, String>, scouted_until: BTreeMap<String, i32>, lords: Vec<super::lords::HordeLord> }
RegionState::new(cfg: &RegionConfig, seed: u64) -> Self // Fresh region from the data (day 0).
RegionState::tick_day(&mut self, cfg: &RegionConfig) -> Vec<RegionEvent> // One strategy turn for every territory.
RegionState::territory_at(&self, cfg: &RegionConfig, x: f32, z: f32) -> Option<&Territory> // The territory whose circle holds world point (x, z); nearest centre wins on overlap.
RegionState::get(&self, id: &str) -> Option<&Territory>
RegionState::to_save(&self) -> Value
RegionState::from_save(cfg: &RegionConfig, v: &Value, seed: u64) -> Self // Reads a saved region; a missing or broken value (old save) starts fresh. Territories added

game_world/src/region/tick.rs
pub fn tick_day(s: &mut RegionState, cfg: &RegionConfig) -> Vec<RegionEvent>

game_world/src/road_events/config.rs
pub enum RoadEventKind { Message, DropAhead, DropAtPlayer, Zombies, WoundedDog, Survivor, Raiders } // What a roadside event does once it fires.
pub struct RoadDrop { item: String, min: u32, max: u32, chance: f32 } // One item an event may drop: a count in `min..=max`, rolled with its own chance.
pub struct RoadEventDef { id: String, kind: RoadEventKind, title: String, text: String, weight: f32, zombie: String, count: u32, drops: Vec<RoadDrop>, food: String, faction: String, rep: i32 } // One roadside event definition.
pub struct RoadEventsConfig { distance_per_roll_m: f32, roll_chance: f32, spawn_ahead_m: f32, hud_seconds: f32, events: Vec<RoadEventDef> } // Root data shape of `data/road_events.json`.
RoadEventsConfig::from_json(text: &str) -> Result<Self, String> // Parses and checks JSON text.
RoadEventsConfig::from_repo() -> Result<Self, String> // Loads `data/road_events.json` from the repository path.
RoadEventsConfig::validate(&self) -> Result<(), String> // Checks every number and id.

game_world/src/road_events/mod.rs
pub mod config
pub mod state

game_world/src/road_events/state.rs
pub const ROAD_EVENTS_SAVE_ID: &str // The save key for this runtime (`systems.extra`).
pub struct RoadEventHit { event: RoadEventDef, drops: Vec<(String, u32)> } // One event that fired, with its drops already rolled.
pub struct PendingRoadEvent { position: Vec3, food: String, faction: String, rep: i32, drops: Vec<(String, u32)> } // A roadside survivor waiting at a spot: E gives one food for reputation and items.
pub struct RoadEventsState { cfg: RoadEventsConfig, rng: u64, travelled_m: f32, seen: HashSet<String>, pending: Vec<PendingRoadEvent> } // The roadside event state: a tiny seeded RNG, the distance since the last roll and the seen ids.
RoadEventsState::new(cfg: RoadEventsConfig, seed: u64) -> Self // A fresh state for `seed` (same seed, same events).
RoadEventsState::config(&self) -> &RoadEventsConfig // The numbers in use.
RoadEventsState::seen_count(&self) -> usize // Ids of the events that already fired.
RoadEventsState::pending(&self) -> &[PendingRoadEvent] // The survivors waiting for food.
RoadEventsState::push_pending(&mut self, pending: PendingRoadEvent) // Queues a waiting survivor.
RoadEventsState::pending_near(&self, at: Vec3, reach: f32) -> Option<(usize, &PendingRoadEvent)> // The nearest pending event within `reach` of `at`, with its index.
RoadEventsState::resolve_pending(&mut self, index: usize) -> Option<PendingRoadEvent> // Removes the pending event at `index` (the player handled it).
RoadEventsState::add_road_distance(&mut self, metres: f32) -> Vec<RoadEventHit> // Adds `metres` of road travelled and returns the events that fired on the way.
RoadEventsState::to_save(&self) -> serde_json::Value // The save value: seen ids, distance, the RNG state and the waiting survivors.
RoadEventsState::from_save(&mut self, value: &serde_json::Value) -> Result<(), String> // Reads a saved value back. Unknown ids are kept so they stay seen.

game_world/src/safe_house.rs
pub struct SafeHousePrompts { claim: String, bed: String, chest: String, ladder_up: String, ladder_down: String, travel_to_safe_house: String, travel_to_camp: String, travel_blocked: String, not_claimed: String, claimed_toast: String, rested: String } // Prompt and toast texts for the safe house, from the `prompts` block.
pub struct SafeHouseConfig { travel_hours: f32, rest_hour: f32, chase_radius_m: f32, use_radius_m: f32, map_label: String, prompts: SafeHousePrompts } // Configuration for the rooftop safe house, loaded from `data/safe_house.json`.
SafeHouseConfig::from_repo() -> Result<Self, String> // Loads `data/safe_house.json` from the repository path.
SafeHouseConfig::from_path(path: &Path) -> Result<Self, String> // Loads `SafeHouseConfig` from a JSON file at `path`.
SafeHouseConfig::from_json(json: &str) -> Result<Self, String> // Parses `SafeHouseConfig` from a JSON string.
pub struct SafeHouseState { claimed: bool, ladder_down: bool } // Persistent state of the safe house (`systems.extra["metro_safehouse"]`).
SafeHouseState::claim(&mut self) // Claims the safe house. The rope ladder comes down on the first claim.
SafeHouseState::toggle_ladder(&mut self) -> bool // Flips the rope ladder. Does nothing before the house is claimed.
SafeHouseState::to_json(&self) -> serde_json::Value // Serializes the state as `{"claimed": bool, "ladderDown": bool}`.
SafeHouseState::from_json(value: &serde_json::Value) -> Self // Restores the state; a missing or broken value gives the default (unclaimed, ladder up).
pub fn travel_blocked(chasing: usize) -> bool // Fast travel is blocked while any zombie is chasing the player.
