//! The play-mode systems that sit around the player: the backpack and hotbar (what is in hand), the
//! zombie spawner, and the HUD numbers. Kept out of main.rs so that file stays small.

use std::sync::Arc;

use game::director::{Director, DirectorConfig, HordeEvent};
use game::items::{start_inventory, Hotbar, Inventory, ItemRegistry};
use game::spawner::Spawner;
use game::spawner_config::SpawnConfig;
use game::{LootState, LootTableRegistry, WeaponDef, WeaponRegistry, WorldItems};
use crate::shooting::{ShootEvents, Shooting};

mod access;
mod equipped;
mod hotbar;
mod hud;
mod interact;
mod items_use;
mod needs;
mod shoot;
mod spawn;

/// How long a pickup message stays on screen (Godot's toast).
const TOAST_SECONDS: f32 = 3.0;
/// Seconds between two uses of food, drink or bandages (ItemUse.cs UseCooldown).
const USE_COOLDOWN: f32 = 0.8;

fn load_tier_zombie_mults() -> Vec<f32> {
    let Ok(text) = std::fs::read_to_string(paths::repo_path("data/world_layout.json")) else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Vec::new();
    };
    val.get("tiers")
        .and_then(|t| t.as_array())
        .map(|arr| {
            arr.iter()
                .map(|e| {
                    e.get("zombie_mult")
                        .and_then(|v| v.as_f64())
                        .map(|v| v as f32)
                        .unwrap_or(1.0) // new: DECISIONS 2026-11-25
                })
                .collect()
        })
        .unwrap_or_default()
}

pub struct PlayState {
    pub items: Arc<ItemRegistry>,
    pub weapons: WeaponRegistry,
    /// Ammo variants (V10 C3) from data/ammo_types.json and the chosen type per weapon id.
    pub ammo: game::AmmoRegistry,
    pub ammo_choice: std::collections::HashMap<String, usize>,
    pub wear_config: game::WearConfig,
    pub attachments: game::AttachmentRegistry,
    pub inventory: Inventory,
    pub hotbar: Hotbar,
    spawner: Spawner,
    tier_zombie_mults: Vec<f32>,
    loot_tables: LootTableRegistry,
    loot_state: LootState,
    pub world_items: WorldItems,
    loot_multiplier: f32,
    /// V10 W7: chance that a fresh-food loot stack is still fresh (1.0 on day 1).
    fresh_food_chance: f32,
    world_seed: i32,
    shooting: Shooting,
    /// The gun in hand, if any (melee weapons go to combat.rs instead).
    pub gun: Option<WeaponDef>,
    /// The last shooting frame (ammo for the HUD).
    pub last_shot: ShootEvents,
    toast: Option<(String, f32)>,
    prompt: Option<String>,
    pub hunger: game::NeedStat,
    pub thirst: game::NeedStat,
    pub survival: game::SurvivalData,
    use_cooldown: f32,
    /// A hand warmer was used from the hotbar this frame; the warmth system consumes it (R32-05).
    pub hand_warmer_pending: bool,
    /// Health is full this frame (bandages are refused then, like Godot).
    pub health_full: bool,
    /// Wallet, bank, trader, skills, bounties and difficulty.
    pub camp: crate::camp::Camp,
    /// Horizontal sprint distance accumulator for awarding Agility XP.
    pub agility_tracker: game::skills::AgilityTracker,
    /// Horizontal crouched sneaking distance accumulator for awarding Stealth XP.
    pub stealth_tracker: game::skills::StealthTracker,
    /// Something was picked up or a crate opened this frame (pickup sound).
    pub picked_up: bool,
    /// Body animation for something the player just did (taken by frame_actors).
    pub anim_cue: Option<humanoid::ActionCue>,
    /// What the player has explored (Godot WorldMap, saved under "map").
    pub map: game::MapState,
    /// Custom pins, manual looted-place marks, and map layer toggles (saved under "map_pins").
    pub map_pins: game::MapPinsState,
    /// Lifetime numbers for the profile page (Godot PlayerStats, save id "stats").
    pub stats: game::ProfileStats,
    /// The tips for new players (Godot HintSystem, saved under "hints"); None if data/hints.json is broken.
    pub hints: Option<game::HintSystem>,
    /// The auto journal (V10 P6): what the player has seen and done, saved under "journal".
    pub journal: game::journal::Journal,
    /// The main story (V10 N5): note reads, act pins and the ending, saved under "main_quest".
    pub main_quest: crate::main_quest::MainQuest,
    /// The mystery's fragments (V3 W6): finds, notes and places in the world, saved under "mystery".
    pub mystery: crate::mystery_play::MysteryPlay,
    /// Items collected this frame for HUD pickup popups.
    pub pending_pickups: Vec<(String, u32)>,
    /// AI director pacing pressure and wave hordes.
    pub director: Director,
    /// Player health fraction (0.0..1.0) for director input.
    pub player_health: f32,
    /// Cumulative kills count seen from zombies.
    pub last_total_kills: u64,
    /// Events emitted for HUD and camp defense.
    pub pending_horde_events: Vec<HordeEvent>,
    horde_test_spawned: bool,
    pub armor_cfg: game::ArmorConfig,
    pub boosts_cfg: game::BoostsConfig,
    pub boosts: game::Boosts,
    /// Medical conditions (bleeding, fracture, infection, food poisoning) and their tuning.
    pub medical_cfg: game::MedicalConfig,
    pub medical: game::MedicalState,
    /// V10 S3: the 3 meal buff slots and which food gives which buff from data/nutrition.json.
    pub nutrition_cfg: game::nutrition::NutritionConfig,
    pub nutrition: game::nutrition::NutritionState,
    /// V10 S2: the worn clothing (7 layers, wetness) and its numbers from data/clothing.json.
    pub clothing_cfg: game::clothing::ClothingConfig,
    pub clothing: game::clothing::ClothingState,
    /// V10 P5: three bag loadouts (hotbar + worn), saved under key `loadouts`.
    pub loadouts: crate::hub_ui::bag_tools::BagLoadouts,
    /// V10 W5 S6: dirty water, the gas mask and its filter from data/hygiene.json.
    pub hygiene_cfg: game::hygiene::HygieneConfig,
    pub hygiene: game::hygiene::HygieneState,
    /// V10 W4 B4: claimed safehouses (claim flags, boards) from data/claims.json.
    pub claims: crate::claims::ClaimsPlay,
    /// v3.1 K1: the items lost on the last death, waiting where the player fell.
    pub death_bag: Option<game::difficulty::DeathBag>,
    /// V10 W8 S7: fatigue value and its numbers from data/fatigue.json.
    pub fatigue: crate::fatigue_play::FatiguePlay,
    pub night_vision: game::NightVision,
    /// V10 W6 C4: smoke grenades, flares, decoys, bear traps, C4 and the detonator.
    pub gadgets: crate::gadgets::GadgetsPlay,
    pub metro_herds: crate::play_metro::MetroHerdRuntime,
    pub mega_herds: crate::mega_herd_play::MegaHerdRuntime,
    /// V10 W6 W5: curveball world events (saved under "world_events").
    pub world_events: crate::world_events::WorldEventsPlay,
    /// V10 N7: roadside events (saved under "road_events").
    pub road_events: crate::road_events::play::RoadEventsPlay,
    pub stadium_horde: crate::stadium_horde_play::StadiumHordeRuntime, // R45-05
    pub surgery: crate::play_metro::SurgeryUse,
}

/// What changed in hand this frame.
#[allow(clippy::large_enum_variant)] // made a few times a minute at most; boxing would only add noise
pub enum HandChange {
    /// A weapon was taken out (its definition) or put away (None).
    Weapon(Option<WeaponDef>),
    /// The flashlight was switched on or off.
    ToggleFlashlight,
    /// Food, drink or a bandage changed health (heal if above 0, sickness if below).
    Health(f32),
    /// The campfire kit was used: place a fire in front (needs the ground, so main.rs does it).
    PlaceCampfire,
    /// The claim flag was used: claim the building the player stands in (or release it).
    PlaceClaimFlag,
    /// A raft kit was used: float the raft on the water in front (needs the lake and the world, so the frame input does it).
    PlaceRaft(game_player::rafts::RaftKind),
    /// A holdable tool (such as the fishing rod) was taken out; the value is its model id.
    Tool(String),
    ToggleNightVision,
    UseAdrenaline,
    StartSurgery,
    RepairCarParts,
}

impl PlayState {
    /// Read-only access to the player's gun magazines (R56-05).
    pub fn shooting(&self) -> &Shooting {
        &self.shooting
    }

    /// Mutable access to the player's gun magazines (R56-05).
    pub fn shooting_mut(&mut self) -> &mut Shooting {
        &mut self.shooting
    }

    /// Sets the loot multiplier of crate rolls (V10 P2 sandbox).
    pub fn set_loot_multiplier(&mut self, value: f32) {
        self.loot_multiplier = if value.is_finite() { value.max(0.0) } else { 1.0 };
    }

    /// V10 W7: sets the fresh-food chance from the world age (see world_aging_view).
    pub fn set_fresh_food_chance(&mut self, value: f32) {
        self.fresh_food_chance = if value.is_finite() { value.clamp(0.0, 1.0) } else { 1.0 };
    }

    /// The metro spawn settings (for the stats' `metroDensity`). R45-05.
    pub fn metro_spawn_cfg(&self) -> Option<&game::MetroSpawnConfig> {
        self.spawner.config.metro.as_ref()
    }

    pub fn new(seed: u64) -> Result<Self, String> {
        let items = ItemRegistry::from_repo().map_err(|e| format!("data/items.json: {e:?}"))?;
        let weapons = WeaponRegistry::load(&paths::repo_path("data/weapons.json")).map_err(|e| format!("data/weapons.json: {e:?}"))?;
        let ammo = game::AmmoRegistry::from_repo().unwrap_or_else(|e| {
            log::warn!("data/ammo_types.json: {e}; no ammo variants");
            game::AmmoRegistry::default()
        });
        let wear_config = game::WearConfig::from_repo().map_err(|e| format!("data/weapon_wear.json: {e}"))?;
        let attachments = game::AttachmentRegistry::from_repo().map_err(|e| format!("data/attachments.json: {e}"))?;
        let config = SpawnConfig::load_default().map_err(|e| format!("data/spawning.json: {e}"))?;
        let tier_zombie_mults = load_tier_zombie_mults();
        let loot_tables = LootTableRegistry::from_repo().map_err(|e| format!("data/loot_tables.json: {e:?}"))?;
        let loot_multiplier = game::DifficultyConfigData::from_repo().map(|d| d.default_loot_multiplier()).unwrap_or(1.0);
        let survival = game::SurvivalData::from_repo().map_err(|e| format!("data/survival.json: {e}"))?;
        let hunger = game::NeedStat::from_config("hunger", &survival).ok_or("survival.json has no hunger")?;
        let thirst = game::NeedStat::from_config("thirst", &survival).ok_or("survival.json has no thirst")?;
        let mut inventory = start_inventory(&items);
        let items = Arc::new(items);
        let camp = crate::camp::Camp::new(seed as i32, items.clone())?;
        inventory.set_registry(items.clone());
        // V10 W4 B4: a new game starts with its claim flag(s)
        let claims = crate::claims::ClaimsPlay::load();
        if let Some(cfg) = claims.cfg.as_ref() {
            inventory.add("claim_flag", cfg.starter_flags);
        }
        let director_cfg = DirectorConfig::load_default()
            .unwrap_or_else(|e| {
                log::warn!("data/director.json: {e}; using default");
                DirectorConfig::default()
            });
        let director = Director::new(director_cfg);
        let hotbar = Hotbar::new_game(&inventory);
        Ok(Self {
            items,
            weapons,
            ammo,
            ammo_choice: std::collections::HashMap::new(),
            wear_config,
            attachments,
            inventory,
            hotbar,
            spawner: Spawner::new(config, seed),
            tier_zombie_mults,
            loot_tables,
            loot_state: LootState::default(),
            world_items: WorldItems::default(),
            loot_multiplier,
            fresh_food_chance: 1.0,
            world_seed: seed as i32,
            shooting: Shooting::new(seed ^ 0x5157),
            gun: None,
            last_shot: ShootEvents::default(),
            toast: None,
            prompt: None,
            hunger,
            thirst,
            survival,
            use_cooldown: 0.0,
            hand_warmer_pending: false,
            health_full: true,
            camp,
            agility_tracker: game::skills::AgilityTracker::new(),
            stealth_tracker: game::skills::StealthTracker::new(),
            picked_up: false,
            anim_cue: None,
            map: game::MapState::new(),
            map_pins: game::MapPinsState::new(),
            stats: game::ProfileStats::default(),
            hints: game::HintSystem::from_repo().map_err(|e| log::warn!("data/hints.json: {e}")).ok(),
            journal: game::journal::Journal::from_repo().unwrap_or_else(|e| {
                log::warn!("data/journal.json: {e}; the journal starts empty");
                game::journal::Journal::default()
            }),
            main_quest: crate::main_quest::MainQuest::load(),
            mystery: crate::mystery_play::MysteryPlay::load(),
            pending_pickups: Vec::new(),
            director,
            player_health: 1.0,
            last_total_kills: 0,
            pending_horde_events: Vec::new(),
            horde_test_spawned: false,
            armor_cfg: game::ArmorConfig::from_repo().unwrap_or_default(),
            boosts_cfg: game::BoostsConfig::from_repo().unwrap_or_default(),
            boosts: game::Boosts::new(),
            medical_cfg: game::MedicalConfig::from_repo().unwrap_or_default(),
            medical: game::MedicalState::new(seed),
            nutrition_cfg: game::nutrition::NutritionConfig::from_repo().unwrap_or_else(|e| {
                log::warn!("data/nutrition.json: {e}; meal buffs off");
                game::nutrition::NutritionConfig::default()
            }),
            nutrition: game::nutrition::NutritionState::new(),
            clothing_cfg: game::clothing::ClothingConfig::from_repo().unwrap_or_else(|e| {
                log::warn!("data/clothing.json: {e}; clothing uses defaults");
                game::clothing::ClothingConfig::default()
            }),
            clothing: game::clothing::ClothingState::new(),
            loadouts: Default::default(),
            hygiene_cfg: game::hygiene::HygieneConfig::from_repo().unwrap_or_else(|e| {
                log::warn!("data/hygiene.json: {e}; hygiene uses defaults");
                game::hygiene::HygieneConfig::default()
            }),
            hygiene: game::hygiene::HygieneState::new(),
            claims,
            death_bag: None,
            fatigue: crate::fatigue_play::FatiguePlay::load(),
            night_vision: game::NightVision::new(),
            gadgets: crate::gadgets::GadgetsPlay::default(),
            metro_herds: crate::play_metro::MetroHerdRuntime::default(),
            mega_herds: crate::mega_herd_play::MegaHerdRuntime::default(),
            world_events: crate::world_events::WorldEventsPlay::new(seed as i32),
            road_events: crate::road_events::play::RoadEventsPlay::new(seed as i32),
            stadium_horde: crate::stadium_horde_play::StadiumHordeRuntime::default(), // R45-05
            surgery: crate::play_metro::SurgeryUse::default(),
        })
    }
}
