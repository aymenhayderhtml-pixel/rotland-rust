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
mod squad_flags;
#[cfg(test)]
mod squad_flags_tests;
mod gear;
mod graphics;
mod hit_feel;
#[cfg(test)]
mod hit_feel_tests;
mod horse;
mod horse_picture_cam;
mod job_flags;
pub(crate) mod job_apply;
#[cfg(test)]
mod job_flags_tests;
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
mod parse;
mod pose;
mod recruits;
mod safehouse;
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
pub(crate) use boat::{boat_flag_pose, BoatFlag, BOAT_FLAG_NAMES};
pub(crate) use broken_loops::{BrokenLoopFlag, BROKEN_LOOP_FLAG_NAMES};
pub(crate) use camp_night::{CampNightFlag, CampNightRun, CAMP_NIGHT_FLAG_NAMES};
pub(crate) use camp_pose::{CampPose, CAMP_POSE_FLAG_NAMES};
pub(crate) use hit_feel::{HitFeelFlag, HIT_FEEL_FLAG_NAMES};
pub(crate) use job_flags::JobTabFlag;
pub(crate) use horse::{horse_flag_pose, HorseCam, HorseFlag, HorseGait, HorseWeapon, HORSE_FLAG_NAMES};
pub(crate) use pen_run::PenRun;
pub(crate) use squad_flags::PenAnimal;

use engine::EngineArgs;
use rotland_ui::gunsmith_ui::GunsmithTab;
use world::weather::WeatherKind;
use rotland_ui::graphics_presets::Preset;
use world::{BiomeId, TowerStyle};

use self::job_flags::JOB_TAB_FLAG_NAMES;
use self::parse::{parse_mods_flag, parse_non_negative_f32, parse_wear_flag};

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
    /// `--boat=<spot>`: teleport to a lake picture spot (`BOAT_FLAG_NAMES`, R49-01, R50-04).
    pub boat: Option<BoatFlag>,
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
}

impl TestFlags {
    /// Parses dev-only test flags from CLI args.
    pub fn from_args(args: &EngineArgs) -> Self {
        let biome = args.value("--biome").and_then(|raw| {
            let key = raw.trim().to_ascii_lowercase();
            let parsed = BiomeId::from_key(&key);
            if parsed.is_none() {
                log::warn!("--biome: unknown biome key '{raw}'");
            }
            parsed
        });
        let weather = args.value("--weather").and_then(|raw| {
            let key = raw.trim().to_ascii_lowercase();
            let parsed = WeatherKind::from_key(&key);
            if parsed.is_none() {
                log::warn!("--weather: unknown weather kind '{raw}'");
            }
            parsed
        });
        let gunsmith = args.value("--gunsmith").and_then(|raw| {
            let parsed = GunsmithTab::parse_name(raw);
            if parsed.is_none() {
                log::warn!("--gunsmith: unknown tab '{raw}' (expected buy|sell|repair|upgrade)");
            }
            parsed
        });
        let tower_style = args.value("--tower-style").and_then(|raw| {
            let parsed = TowerStyle::parse(raw);
            if parsed.is_none() {
                log::warn!(
                    "--tower-style: unknown style '{raw}' (expected brick|stone|glass|slab|deco)"
                );
            }
            parsed
        });
        let boat = args.value("--boat").and_then(|raw| {
            let parsed = BoatFlag::parse(raw);
            if parsed.is_none() {
                log::warn!("--boat: unknown spot '{raw}' (expected {BOAT_FLAG_NAMES})");
            }
            parsed
        });
        let horse = args.value("--horse").and_then(|raw| {
            let parsed = HorseFlag::parse(raw);
            if parsed.is_none() {
                log::warn!("--horse: unknown spot '{raw}' (expected {HORSE_FLAG_NAMES})");
            }
            parsed
        });
        let horse_gait = args.value("--horse-gait").and_then(|raw| {
            let parsed = HorseGait::parse(raw);
            if parsed.is_none() {
                log::warn!("--horse-gait: unknown gait '{raw}' (expected idle|walk|trot|gallop)");
            }
            parsed
        });
        let horse_cam = args.value("--horse-cam").and_then(|raw| {
            let parsed = HorseCam::parse(raw);
            if parsed.is_none() {
                log::warn!("--horse-cam: unknown side '{raw}' (expected side|front|back)");
            }
            parsed
        });
        let horse_cam = if horse.is_some() {
            horse_cam
        } else {
            if horse_cam.is_some() {
                log::warn!("--horse-cam is ignored without a --horse=<spot> flag");
            }
            None
        };
        let horse_hp = args.value("--horse-hp").and_then(|raw| {
            let parsed = raw.trim().parse::<f32>().ok().filter(|hp| (0.0..=100.0).contains(hp));
            if parsed.is_none() {
                log::warn!("--horse-hp: '{raw}' is not a health from 0 to 100, ignored");
            }
            parsed
        });
        let horse_weapon = args.value("--horse-weapon").and_then(|raw| {
            let parsed = HorseWeapon::parse(raw);
            if parsed.is_none() {
                log::warn!("--horse-weapon: unknown weapon '{raw}' (expected pistol|knife|bat|spear)");
            }
            parsed
        });
        let (horse_hp, horse_weapon) = if horse.is_some() {
            (horse_hp, horse_weapon)
        } else {
            if horse_hp.is_some() || horse_weapon.is_some() {
                log::warn!("--horse-hp and --horse-weapon are ignored without a --horse=<spot> flag");
            }
            (None, None)
        };
        let hit_feel = args.value("--hit-feel").and_then(|raw| {
            let parsed = HitFeelFlag::parse(raw);
            if parsed.is_none() {
                log::warn!("--hit-feel: unknown pose '{raw}' (expected {HIT_FEEL_FLAG_NAMES})");
            }
            parsed
        });
        let broken_loop = args.value("--broken-loops").and_then(|raw| {
            let parsed = BrokenLoopFlag::parse(raw);
            if parsed.is_none() {
                log::warn!("--broken-loops: unknown loop '{raw}' (expected {BROKEN_LOOP_FLAG_NAMES})");
            }
            parsed
        });
        let camp_pose = args.value("--camp-pose").and_then(|raw| {
            let parsed = CampPose::parse(raw);
            if parsed.is_none() {
                log::warn!("--camp-pose: unknown side '{raw}' (expected {CAMP_POSE_FLAG_NAMES})");
            }
            parsed
        });
        let camp_night = args.value("--camp-night").and_then(|raw| {
            let parsed = CampNightFlag::parse(raw);
            if parsed.is_none() {
                log::warn!("--camp-night: unknown mode '{raw}' (expected {CAMP_NIGHT_FLAG_NAMES})");
            }
            parsed
        });
        let wall_hp = args.value("--wall-hp").and_then(|raw| {
            let parsed = camp_night::parse_wall_hp(raw);
            if parsed.is_none() {
                log::warn!("--wall-hp: '{raw}' is not a fraction from 0 to 1, ignored");
            }
            parsed
        });
        let wall_hp_frac = camp_night::start_wall_frac(camp_night, wall_hp);
        let camp_night_run = camp_night.and_then(CampNightRun::new);
        let broken_loop_wood = args.value("--broken-loops-wood").and_then(|raw| raw.trim().parse::<u32>().ok());
        let pen_run = squad_flags::pen_run_flag(args);
        let storage = args.value("--storage").and_then(|raw| {
            let parsed = storage_flags::parse_storage(raw.trim());
            if parsed.is_none() {
                log::warn!("{}", storage_flags::storage_flag_warning(raw));
            }
            parsed
        });
        let job_tab = args.value("--job-tab").and_then(|raw| {
            let parsed = job_flags::parse_job_tab(raw);
            if parsed.is_none() {
                log::warn!("--job-tab: unknown tab '{raw}' (expected {JOB_TAB_FLAG_NAMES})");
            }
            parsed
        });
        Self {
            job_tab,
            job_demo: args.flag("--job-demo"),
            storage,
            noise_demo: args.flag("--noise-demo"),
            crash_test: crash_test_requested(args),
            no_fps: args.flag("--no-fps"),
            fixed_dt: args.value("--fixed-dt").is_some(),
            horse_hp_frac: squad_flags::hp_frac_flag(args, "--horse-hp-frac"),
            dog_hp_frac: squad_flags::hp_frac_flag(args, "--dog-hp-frac"),
            downed_recruit: args.flag("--downed-recruit"),
            pen_run,
            pen_run_state: pen_run.map(PenRun::new),
            camp_pose,
            camp_night,
            wall_hp_frac,
            camp_night_run,
            broken_loop,
            broken_loop_wood,
            down_at: args.value("--down-at").and_then(parse_non_negative_f32),
            team: args
                .value("--team")
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(0),
            tp_rescue: args.flag("--tp-rescue"),
            hold_e: args.flag("--hold-e"),
            travel: args
                .value("--travel")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| s == "safehouse" || s == "camp"),
            biome,
            weather,
            spawn_zombie: args
                .value("--spawn-zombie")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty()),
            town: args
                .value("--town")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty()),
            metro: args
                .value("--metro")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty()),
            boat,
            horse,
            horse_gait,
            horse_cam,
            horse_hp,
            horse_weapon,
            tower_style,
            map: args.flag("--map"),
            trailhead: args
                .value("--trailhead")
                .and_then(|s| s.trim().parse::<usize>().ok()),
            bridge: args
                .value("--bridge")
                .and_then(|s| s.trim().parse::<usize>().ok()),
            river: args
                .value("--river")
                .and_then(|s| s.trim().parse::<usize>().ok()),
            gunsmith,
            gunsmith_town: args
                .value("--gunsmith-town")
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty()),
            wear: args.value("--wear").and_then(parse_wear_flag),
            mods: args.value("--mods").and_then(parse_mods_flag),
            nvg: args.flag("--nvg"),
            graphics: graphics::parse_graphics_flag(args.value("--graphics")),
            hit_feel,
        }
    }
}
