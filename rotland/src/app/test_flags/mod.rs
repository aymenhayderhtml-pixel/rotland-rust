//! Dev-only gameplay/screenshot test flags (`--down-at`, `--team`, `--tp-rescue`, `--hold-e`, `--biome`, `--weather`).
//!
//! All flags default to off so normal gameplay is untouched.
mod apply;
mod biome_pose;
mod boat;
#[cfg(test)]
mod boat_tests;
mod broken_loops;
#[cfg(test)]
mod broken_loops_tests;
mod camp_night;
#[cfg(test)]
mod camp_night_tests;
mod camp_pen_pose;
mod camp_pose;
#[cfg(test)]
mod camp_pose_tests;
mod pen_run;
mod pen_run_feed;
#[cfg(test)]
mod pen_run_tests;
mod pen_setup;
mod wild_spawn;
mod squad_flags;
#[cfg(test)]
mod squad_flags_tests;
mod gear;
mod graphics;
mod hit_feel;
#[cfg(test)]
mod hit_feel_tests;
mod hospital;
mod mall;
mod bunker;
mod sewers;
mod horse;
mod horse_picture_cam;
mod job_flags;
pub(crate) mod job_apply;
mod crash_flags;
mod storage_flags;
pub(crate) use storage_flags::StorageDemo;
pub use horse_picture_cam::{default_horse_picture_cam, horse_picture_camera, uses_horse_picture_cam};
#[cfg(test)]
mod horse_tests;
mod motor_flags;
mod river_flags;
#[cfg(test)]
mod motor_flags_tests;
mod metro_tp;
mod mine;
mod from_scene;
#[cfg(test)]
mod from_scene_tests;
pub use from_scene::check_scene_setup;
mod pose;
mod recruits;
mod safehouse;
mod siege_horde;
mod breach_scene;
mod nav_scene;
mod subway;
mod tunnel;
mod tick;
mod tp;
#[cfg(test)]
mod tests;

pub use apply::apply_startup;
pub use crash_flags::crash_test_requested;
pub use graphics::apply_graphics_flag;
pub use tick::tick_timers;
pub(crate) use boat::{boat_flag_pose, BoatFlag};
pub(crate) use broken_loops::BrokenLoopFlag;pub(crate) use camp_night::{CampNightFlag, CampNightRun};
pub(crate) use camp_pose::CampPose;
pub(crate) use hit_feel::HitFeelFlag;
pub(crate) use job_flags::JobTabFlag;
pub(crate) use horse::{horse_flag_pose, HorseCam, HorseFlag, HorseGait, HorseWeapon};
pub(crate) use pen_run::PenRun;
pub(crate) use squad_flags::PenAnimal;
use engine::EngineArgs;

/// V10 P7: the bench flythrough switches place while it runs (New Halden core, then the mine hall).
#[allow(clippy::too_many_arguments)]
pub fn bench_travel(
    gpu: &engine::Gpu,
    render: &mut crate::app::state::RenderState,
    world: &mut crate::app::state::WorldState,
    actors: &mut crate::app::state::ActorsState,
    play: &mut crate::app::state::PlaySide,
    session: &crate::app::state::SessionState,
    metro: Option<&str>,
    mine: Option<&str>,
) {
    if let Some(key) = metro {
        metro_tp::apply_metro_tp(gpu, render, world, actors, play, session, key);
    }
    if let Some(key) = mine {
        mine::apply_mine_tp(gpu, render, world, actors, session, key);
    }
}
use rotland_ui::gunsmith_ui::GunsmithTab;
use world::weather::WeatherKind;
use rotland_ui::graphics_presets::Preset;
use world::{BiomeId, TowerStyle};


/// R101 train picture spots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrainFlag {
    /// Stand on the platform facing the stopped train.
    Station,
    /// Ride from the first station toward the next stop.
    Ride,
}

/// MINE-6 `--mine-shop[=stand|open]` picture/test flag.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineShopFlag {
    Stand,
    Open,
}

impl MineShopFlag {
    fn from_args(args: &EngineArgs) -> Option<Self> {
        if let Some(val) = args.value("--mine-shop") {
            return match val.trim().to_ascii_lowercase().as_str() {
                "open" | "ui" => Some(Self::Open),
                _ => Some(Self::Stand),
            };
        }
        args.flag("--mine-shop").then_some(Self::Stand)
    }
}

impl TrainFlag {
    /// Parses `station` or `ride`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "station" => Some(Self::Station),
            "ride" => Some(Self::Ride),
            _ => None,
        }
    }

    /// The scene/flag name.
    pub fn key(self) -> &'static str {
        match self {
            Self::Station => "station",
            Self::Ride => "ride",
        }
    }
}

/// R89 scene fire: where it starts (metres from the player), how wide, and whether it is a molotov.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FireFlag {
    pub offset: [f32; 2],
    pub radius_m: f32,
    pub molotov: bool,
}

/// Parsed dev-only test flags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TestFlags {
    pub down_at: Option<f32>,
    pub team: usize,
    pub tp_rescue: bool,
    pub hold_e: bool,
    /// `--travel=safehouse|camp`: one fast travel after a short delay, skipping the sign reach (R44 fix).
    pub travel: Option<String>,
    pub biome: Option<BiomeId>,
    pub weather: Option<WeatherKind>,
    /// `--spawn-zombie=<kind>`: one zombie of that kind in front of the player (R32-07).
    pub spawn_zombie: Option<String>,
    /// `--town=<key>`: teleport 25 m from that town's centre, facing it (R33-05).
    pub town: Option<String>,
    /// `--metro=<spot>`: teleport into New Halden (`edge|core|highway|town_view|top|lobby|landmark|fallen|leaning|burnt|carwall|camp`).
    pub metro: Option<String>,
    /// `--mine=entrance|hall`: stand at the mine entrance or on the hall floor (MINE-2B).
    pub mine: Option<String>,
    /// `--hospital[=inside|entrance]`: stand inside St. Jude Hospital or in front of it (V10 W4A).
    pub hospital: Option<String>,
    /// `--mall[=inside|entrance]`: stand inside the Ruined Mall or in front of it (V10 W6 W4D).
    pub mall: Option<String>,
    /// `--bunker[=inside|hatch]`: stand inside the Sector 4 Bunker or at its hatch (V10 W4B).
    pub bunker: Option<String>,
    /// `--sewers[=inside|junction|pump|manhole]`: stand inside the New Halden Sewers or at its manhole (V10 W5 W4C).
    pub sewers: Option<String>,
    /// `--mine-shop[=stand|open]`: stand at the mine shop stall or open its UI (MINE-6).
    pub mine_shop: Option<MineShopFlag>,
    /// `--boat=<spot>`: teleport to a lake picture spot (`BOAT_FLAG_NAMES`, R49-01, R50-04).
    pub boat: Option<BoatFlag>,
    /// R101: `--train=station|ride` picture spot.
    pub train: Option<TrainFlag>,
    /// `--horse=<spot>`: teleport to a plains horse picture spot (`HORSE_FLAG_NAMES`, R51-04).
    pub horse: Option<HorseFlag>,
    /// `--horse-gait=idle|walk|trot|gallop`: the gait for the ride pictures (R52-01).
    pub horse_gait: Option<HorseGait>,
    /// `--horse-cam=side|front|back`: the camera side for the ride pictures (R52-01).
    /// Ignored (with a warning) when no `--horse=<spot>` is given.
    pub horse_cam: Option<HorseCam>,
    /// `--horse-hp=<0-100>`: the horse's health for the danger pictures (R53-01 parses only).
    /// Ignored (with a warning) when no `--horse=<spot>` is given, or when outside 0-100.
    pub horse_hp: Option<f32>,
    /// `--horse-weapon=pistol|knife|bat|spear`: the rider's weapon for the fight pictures (R53-01 parses only).
    /// Ignored (with a warning) when no `--horse=<spot>` is given.
    pub horse_weapon: Option<HorseWeapon>,
    /// `--tower-style=<key>`: with `--metro=core`, view the nearest tower of that style (R39-08).
    pub tower_style: Option<TowerStyle>,
    /// `--map`: open the big map hub screen on startup (R39-08).
    pub map: bool,
    /// `--trailhead=<n>`: teleport 25 m before trailhead `n`, facing outward along the road (R33-05).
    pub trailhead: Option<usize>,
    /// `--bridge=<n>`: teleport onto the `n`-th road-river bridge deck (R33-05).
    pub bridge: Option<usize>,
    /// `--river=<n>`: teleport 25 m from river `n` on a bank, facing the water (R33-05).
    pub river: Option<usize>,
    /// `--gunsmith=<tab>`: open the camp gunsmith UI on `buy|sell|repair|upgrade` (R37-08).
    pub gunsmith: Option<GunsmithTab>,
    /// `--gunsmith-town=<key>`: teleport to that town and open its gun shop UI (R37-08).
    pub gunsmith_town: Option<String>,
    /// `--wear=<weapon>:<0..1>`: set condition on `<weapon>` in the bag (adding if absent) (R37-08).
    pub wear: Option<(String, f32)>,
    /// `--mods=<weapon>:<id,id>`: fit attachments on `<weapon>` in the bag (adding if absent) (R37-08).
    pub mods: Option<(String, Vec<String>)>,
    /// `--nvg`: start with night vision on and 2 batteries in the bag (R41-09).
    pub nvg: bool,
    /// `--graphics=low|medium|high`: the Graphics preset for this run only (R54-01).
    pub graphics: Option<Preset>,
    /// `--hit-feel=fight|gun|horde20`: deterministic flat-plains combat poses (R55-01).
    pub hit_feel: Option<HitFeelFlag>,
    /// R87: `setup.gore = low` in a scene (wound marks only, no limb loss).
    pub gore_low: bool,
    /// R88: `setup.wetness` in a scene: the ground's wetness at the start (0-1).
    pub wetness: Option<f32>,
    /// R89: `setup.fire` in a scene: a fire that starts at the start (see `FireFlag`).
    pub fire: Option<FireFlag>,
    /// R93: `setup.wild_spawn` in a scene: animals and zombies placed in front of the player.
    pub wild_spawn: Option<crate::scene::setup::WildSpawnSetup>,
    /// `--broken-loops=bounty|water|cars|ammo|pins`: test pose for one R56 loop (R56-01).
    pub broken_loop: Option<BrokenLoopFlag>,
    /// `--broken-loops-wood=<n>`: wood in the bag for the bounty pose (default 2) (R56-08).
    pub broken_loop_wood: Option<u32>,
    /// `--camp-pose=<side>`: camp camera pose for the upgrade pictures (R57-01).
    pub camp_pose: Option<CampPose>,
    /// `--camp-night=<mode>`: camp night test/picture mode (R58-01).
    pub camp_night: Option<CampNightFlag>,
    /// `--wall-hp=<0..1>`: starting wall HP fraction override (R58-01).
    pub wall_hp_frac: Option<f32>,
    /// Scripted run judge for `--camp-night=probe|siege|breach` (R58-01).
    pub camp_night_run: Option<CampNightRun>,
    /// `--horse-hp-frac=<0..1>`: a tamed horse's health as a fraction of its max (R59-04).
    /// Not `--horse-hp`, which keeps its 0-100 meaning (R53-01).
    pub horse_hp_frac: Option<f32>,
    /// `--dog-hp-frac=<0..1>`: the dog's health as a fraction of its max (R59-04).
    pub dog_hp_frac: Option<f32>,
    /// `--downed-recruit`: the first living recruit goes down once the squad exists (R59-04).
    pub downed_recruit: bool,
    /// `--pen-run=horse|dog`: the scripted pen run for that animal (R59-04).
    pub pen_run: Option<PenAnimal>,
    /// The judge for `--pen-run` (R59-04). R59-05 steps it each frame.
    pub pen_run_state: Option<PenRun>,
    /// `--job-tab=quick|field|radio`: the Job Board tab to open (hub Jobs tab with `--hub=`).
    pub job_tab: Option<JobTabFlag>,
    /// `--job-demo`: on start, accepts the first offered radio call and the first offered guild
    /// Explore and Clear tasks, when offered (test only).
    pub job_demo: bool,
    /// `--storage=car|saddlebags|hold`: the storage screen to open with demo items (R61-07 parses only).
    pub storage: Option<StorageDemo>,
    /// `--noise-demo`: fill the minimap with demo noise rings (R61-07 parses only).
    pub noise_demo: bool,
    /// `--crash-test` (with `--save-dir`): panic on the first sim frame to test the crash folder (R70-06).
    pub crash_test: bool,
    /// `--no-fps`: hide the FPS readout so scene pictures do not change with the speed (R71).
    pub no_fps: bool,
    /// `--fixed-dt=S` is given: chunks load in a fixed order (scene runs, R71).
    pub fixed_dt: bool,
    /// R80: `setup.mega_herd` (`approaching`).
    pub mega_herd: Option<String>,
    /// R81: `setup.siege_count` (spawn N siege attackers arriving from several sides).
    pub siege_count: Option<usize>,
    /// R83: `setup.siege_focus` (`north`, `east`, `south`, `west`).
    pub siege_focus: Option<game::horde_tactics::CampSide>,
    /// R83: `setup.siege_mode` (`flank_and_pile`).
    pub siege_mode: Option<String>,
    /// R84: `setup.breach` (a base window, door or barricade with boards, damage and a crowd).
    pub breach: Option<crate::scene::setup::BreachSetup>,
    /// R90: turn on the F1 navmesh outline and agent path view (`setup.nav_view`).
    pub nav_view: bool,
    /// R90: build the enclosed house + closed door navigation demo (`setup.nav_door_demo`).
    pub nav_door_demo: bool,
}

impl TestFlags {
    /// Reads the dev-only test settings: the active scene's `setup` (R72) plus the command-line
    /// flags that are still parsed here.
    pub fn from_args(args: &EngineArgs) -> Self {
        let weather = args.value("--weather").and_then(|raw| {
            let key = raw.trim().to_ascii_lowercase();
            let parsed = WeatherKind::from_key(&key);
            if parsed.is_none() {
                log::warn!("--weather: unknown weather kind '{raw}'");
            }
            parsed
        });
        let mut flags = Self {
            crash_test: crash_test_requested(args),
            no_fps: args.flag("--no-fps"),
            fixed_dt: args.value("--fixed-dt").is_some(),
            weather,
            mine: args.value("--mine").map(|v| v.trim().to_ascii_lowercase()),
            hospital: args
                .value("--hospital")
                .map(|v| v.trim().to_ascii_lowercase())
                .or_else(|| args.flag("--hospital").then(|| "inside".to_string())),
            mall: args
                .value("--mall")
                .map(|v| v.trim().to_ascii_lowercase())
                .or_else(|| args.flag("--mall").then(|| "inside".to_string())),
            bunker: args
                .value("--bunker")
                .map(|v| v.trim().to_ascii_lowercase())
                .or_else(|| args.flag("--bunker").then(|| "inside".to_string())),
            sewers: args
                .value("--sewers")
                .map(|v| v.trim().to_ascii_lowercase())
                .or_else(|| args.flag("--sewers").then(|| "inside".to_string())),
            mine_shop: MineShopFlag::from_args(args),
            ..Self::default()
        };
        from_scene::apply_scene_setup(&mut flags, &crate::scene::active());
        flags
    }
}
