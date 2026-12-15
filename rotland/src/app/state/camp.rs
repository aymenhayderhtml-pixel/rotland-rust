//! Play-side, session, and audio state.

use std::collections::HashMap;

use game::HintContext;

use crate::{menus, play};

/// Backpack, hotbar, camp management, game clock, and survival stats.
pub struct PlaySide {
    pub play: Option<play::PlayState>,
    pub clock: world::time::Clock,
    /// V10 W1: the season of the clock's day, its snow cover and its effects.
    pub seasons: world::seasons::SeasonsState,
    pub clock_frozen: bool,
    pub hour: f32,
    pub elapsed_hours: f32,
    pub skill_seen: HashMap<String, (u32, f32)>,
    pub hint_text: Option<String>,
    pub voices_played: u32,
    pub pois_cleared: u32,
    pub hint_ctx: HintContext,
    pub hint_inventory_hash: u64,
    pub active_hint_id: Option<String>,
    pub build_mode: super::super::frame_input::build_mode::BuildModeState,
    pub water: super::super::frame_water::WaterPlay,
    /// Base siege simulation (zombies hitting the player's walls); `None` when data/siege.json fails to load.
    pub siege: Option<game::building::siege::SiegeSystem>,
    /// R84 breaching: settings from data/breaching.json, the boarding job, the break log.
    pub breach: crate::breach_play::BreachPlay,
    /// Hired teammates' runtime bodies (R23-N5); `None` when data/companions.json fails to load.
    pub companions: Option<game::guild::companion::CompanionSquad>,
    /// V10 N2: armed Scrap Raiders groups at road checkpoints and roaming; `None` until a world loads.
    pub raiders: Option<game::raiders::Raiders>,
    /// Reused buffers and the guild sync key for the teammates.
    pub team: super::super::frame_team::TeamScratch,
    /// Guild task hooks (fetch hand-ins, explore places, ready notices); `None` when data/guild.json fails to load (R24-N6).
    pub guild_hooks: Option<game::guild::GuildTaskHooks>,
    /// Tracker rows and named places for the guild hooks (R24-N6).
    pub guild_panel: super::super::frame_guild::GuildTaskPanel,
    /// World survivor rescue state (R29-02).
    pub rescue: Option<game::rescue::RescueState>,
    /// Region name banner when crossing biomes (R31-05).
    pub region_banner: crate::region_banner::RegionBannerTracker,
    /// V3 W1: living region state (territories, daily tick, F7 view).
    pub region_play: crate::region_play::RegionPlay,
    /// V3 W4: how the player kills per territory, and the variant of each spawned zombie.
    pub rot_adapt: crate::rot_adapt_play::RotAdaptPlay,
    /// Weather state, particles and fog for the current biome (R32-03).
    pub weather: Option<crate::weather_play::WeatherPlay>,
    /// V3 W5: winter blizzard strength and one-shot start notice state.
    pub blizzard: crate::blizzard::BlizzardState,
    /// Body warmth bar and warm gear (R32-05).
    pub temperature: Option<crate::temperature_play::TemperaturePlay>,
    /// Procedural clouds and biome fog tint (R35-04).
    pub sky: Option<crate::sky_play::SkyPlay>,
    /// New Halden's skyline and haze; None in a world without the metro city.
    pub metro: Option<crate::metro_play::MetroPlay>,
    /// Tallest-landmark radio goal runtime (R43-07).
    pub metro_radio: crate::metro_radio::MetroRadioRuntime,
    /// Rooftop safe house: claim, bed, rope ladder, fast travel, rooftop trader (R44-05).
    pub safe_house: crate::safe_house_play::SafeHousePlay,
    /// Ore shop at the mine entrance pad (MINE-6).
    pub mine_shop: crate::mine_shop::MineShopPlay,
    /// Subway stations: dark hint, underground checks (R46a-05).
    pub subway: crate::metro_subway::SubwayState,
    /// V10-W2: base power (generators, solar, battery, floodlights).
    pub power: crate::power_play::PowerPlay,
    /// V10 S4: comfort at camp and the Rested buff.
    pub comfort: game::comfort::ComfortState,
    /// V10 W6 Z6: the night chase heat and level (resets at dawn).
    pub night_chase: crate::night_chase_play::NightChasePlay,
    /// V10 W4 Z3: plague nests (built from the world seed; saved under "nests").
    pub nests: crate::nests::NestPlay,
    /// V10 N6: town reclaim (kills, freed towns, supply drops; saved under "reclaim").
    pub reclaim: crate::reclaim::ReclaimPlay,
    /// V10 W5 W7: radio towers on hills (built from the world seed; saved under "towers").
    pub towers: crate::towers::TowerPlay,
    /// V10 Z7: penned chickens/goats/rabbits and wire snares (saved under "livestock").
    pub livestock: crate::livestock::LivestockPlay,
    /// V10 W6: world aging (highest day seen; lamp, vine and loot answers).
    pub world_aging: crate::world_aging_view::WorldAgingState,
    /// V10 W5 B3: placed traps (saved under "traps").
    pub traps: crate::traps::TrapPlay,
    /// V10 N4: the order wheel and the per-companion orders.
    pub companion_orders: crate::companion_orders::CompanionOrders,
    /// V10 P3: victory paths and legacy boons (saved under "endgame"). The legacy path is set
    /// when a world starts (`endgame::wire::on_world_start`); the placeholder never touches disk.
    pub endgame: crate::endgame::EndgameTracker,
}

impl Default for PlaySide {
    fn default() -> Self {
        Self {
            play: None,
            clock: world::time::Clock::new(),
            seasons: world::seasons::SeasonsState::from_cached(),
            clock_frozen: false,
            hour: 12.0,
            elapsed_hours: 0.0,
            skill_seen: HashMap::new(),
            hint_text: None,
            voices_played: 0,
            pois_cleared: 0,
            hint_ctx: HintContext::default(),
            hint_inventory_hash: 0,
            active_hint_id: None,
            build_mode: super::super::frame_input::build_mode::BuildModeState::new(),
            water: super::super::frame_water::WaterPlay::default(),
            siege: super::super::frame_siege::load_system(),
            breach: crate::breach_play::BreachPlay::load(),
            companions: super::super::frame_team::load_squad(),
            raiders: None,
            team: super::super::frame_team::TeamScratch::default(),
            guild_hooks: super::super::frame_guild::load_hooks(),
            region_banner: crate::region_banner::RegionBannerTracker::default(),
            region_play: crate::region_play::RegionPlay::default(),
            rot_adapt: crate::rot_adapt_play::RotAdaptPlay::default(),
            guild_panel: super::super::frame_guild::GuildTaskPanel::default(),
            rescue: None,
            weather: None,
            blizzard: crate::blizzard::BlizzardState::default(),
            temperature: None,
            sky: None,
            subway: Default::default(),
            metro: None,
            metro_radio: crate::metro_radio::MetroRadioRuntime::default(),
            safe_house: crate::safe_house_play::SafeHousePlay::default(),
            mine_shop: crate::mine_shop::MineShopPlay::default(),
            power: crate::power_play::PowerPlay::default(),
            comfort: game::comfort::ComfortState::default(),
            night_chase: crate::night_chase_play::NightChasePlay::default(),
            companion_orders: crate::companion_orders::CompanionOrders::new(),
            nests: crate::nests::NestPlay::default(),
            reclaim: crate::reclaim::ReclaimPlay::default(),
            towers: crate::towers::TowerPlay::default(),
            livestock: crate::livestock::LivestockPlay::default(),
            world_aging: crate::world_aging_view::WorldAgingState::new(),
            traps: crate::traps::TrapPlay::default(),
            endgame: crate::endgame::EndgameTracker::new(std::path::PathBuf::new()),
        }
    }
}

/// Save slots, session timers, and command line test flags.
pub struct SessionState {
    /// Bug snapshot (R72): the picture the engine saves on this frame, if a snapshot was taken.
    pub snapshot_picture: Option<std::path::PathBuf>,
    /// Scene setup: take one snapshot once this many sim seconds have passed.
    pub snapshot_after_s: Option<f32>,
    /// True once the scene's own snapshot was taken (it is taken once).
    pub snapshot_taken: bool,
    pub slots: Option<save::Slots>,
    pub slot_cards: [menus::SlotSummary; 3],
    pub active_slot: u8,
    pub loaded_save: Option<save::SaveFile>,
    pub pending_world: Option<(i32, Option<save::SaveFile>)>,
    /// The profession/traits/sandbox choice from the new game screen, taken when the world starts.
    pub new_game_setup: Option<game::professions::NewGameSetup>,
    pub play_time: f64,
    pub quit: bool,
    pub time: f32,
    pub last_dt: f32,
    pub seed: i32,
    pub scene: String,
    pub walk: bool,
    pub walk_time: f32,
    pub free_cam: bool,
    pub autowalk: bool,
    pub autoattack: bool,
    pub die_at: Option<f32>,
    pub save_at: Option<f32>,
    pub forced_zombies: Option<usize>,
    /// V10 P7: the 60 s flythrough benchmark run (scene flag `--bench-v10`), None otherwise.
    pub bench_v10: Option<crate::app::bench_v10_run::V10Run>,
    /// --at=X,Z: start the player there (screenshots, dev).
    pub start_at: Option<(f32, f32)>,
    pub start_yaw: Option<f32>,
    pub give: Vec<(String, u32)>,
    pub near_animals: Vec<String>,
    /// R76 test flag `--campfires=N`: N lit campfires on a ring around the player (night camp scene).
    pub test_campfires: usize,
    pub test_climb: bool,
    pub test_chop: bool,
    pub test_first_person: bool,
    pub test_poi: bool,
    pub test_backpack: Option<crate::backpack_view::BackpackKind>,
    pub test_explosion: bool,
    /// `--car-yaw=<deg>`: holds the car camera at this angle around the car (screenshots).
    pub test_car_yaw: Option<f32>,
    pub anim_shot: super::super::anim_shot::AnimShotState,
    pub test_flags: super::super::test_flags::TestFlags,
    pub bench: Option<super::super::bench::BenchState>,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            snapshot_picture: None,
            snapshot_after_s: None,
            snapshot_taken: false,
            slots: None,
            slot_cards: [
                menus::SlotSummary::default(),
                menus::SlotSummary::default(),
                menus::SlotSummary::default(),
            ],
            active_slot: 1,
            loaded_save: None,
            pending_world: None,
            new_game_setup: None,
            play_time: 0.0,
            quit: false,
            time: 0.0,
            last_dt: 0.0,
            seed: 42,
            scene: "play".to_string(),
            walk: false,
            walk_time: 0.0,
            free_cam: false,
            autowalk: false,
            autoattack: false,
            die_at: None,
            save_at: None,
            forced_zombies: None,
            bench_v10: None,
            start_at: None,
            start_yaw: None,
            give: Vec::new(),
            near_animals: Vec::new(),
            test_campfires: 0,
            test_climb: false,
            test_chop: false,
            test_first_person: false,
            test_poi: false,
            test_backpack: None,
            test_explosion: false,
            test_car_yaw: None,
            anim_shot: super::super::anim_shot::AnimShotState::default(),
            test_flags: super::super::test_flags::TestFlags::default(),
            bench: None,
        }
    }
}

/// Sound and audio effects.
#[derive(Default)]
pub struct AudioState {
    pub audio: Option<audio::Audio>,
    pub step_timer: f32,
    pub car_horn_cooldown: f32,
    pub trunk_was_open: bool,
}
