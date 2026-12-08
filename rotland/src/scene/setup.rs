//! Typed scene setup (R72): the `setup` object of a scene file.
//!
//! Each field is a named place or pose (for example `"biome": "desert"`, `"horse": "danger"`), not a
//! game flag string. The values are checked when the scene file is read (`app::test_flags`) and
//! applied to the game's test settings in `TestFlags::from_scene`.

use serde::Deserialize;

/// What a scene sets up in the game. Absent fields leave the game as it is.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct SceneSetup {
    /// Biome key (`plains`, `forest`, `desert`, `snow`, `swamp`, `mountains`): teleport into it.
    pub biome: Option<String>,
    /// Town key (`dusthollow`, `frostmere`, ...): teleport 25 m from its centre.
    pub town: Option<String>,
    /// New Halden spot (`edge`, `core`, `highway`, `town_view`, `top`, ...).
    pub metro: Option<String>,
    /// Mine spot (MINE-2B): `entrance` (the pad at the mouth) or `hall` (level 1 hall floor).
    pub mine: Option<String>,
    /// Lake picture spot (`island`, `motorwreck`, `riverrow`, ...).
    pub boat: Option<String>,
    /// R101 train picture spot: `station` (platform with the train) or `ride` (seated, riding).
    pub train: Option<String>,
    /// Plains horse spot (`herd`, `ride`, `danger`, ...).
    pub horse: Option<String>,
    /// Gait for the ride pictures (`idle`, `walk`, `trot`, `gallop`). Needs `horse`.
    pub horse_gait: Option<String>,
    /// Camera side for the ride pictures (`side`, `front`, `back`). Needs `horse`.
    pub horse_cam: Option<String>,
    /// Weapon in the rider's hand (`pistol`, `knife`, `bat`, `spear`). Needs `horse`.
    pub horse_weapon: Option<String>,
    /// The horse's health, 0-100. Needs `horse`.
    pub horse_hp: Option<f32>,
    /// Tower style for the metro core view (`brick`, `stone`, `glass`, `slab`, `deco`).
    pub tower_style: Option<String>,
    /// Trailhead number (0-based, as the game lists them).
    pub trailhead: Option<usize>,
    /// Road bridge number (0-based).
    pub bridge: Option<usize>,
    /// River number (0-based).
    pub river: Option<usize>,
    /// One fast travel after a short delay: `safehouse` or `camp`.
    pub travel: Option<String>,
    /// Teleport the player to a rescue spot.
    #[serde(default)]
    pub tp_rescue: bool,
    /// Hold the E key (test of the hold action).
    #[serde(default)]
    pub hold_e: bool,
    /// Open the big map on start.
    #[serde(default)]
    pub map: bool,
    /// Seconds after start at which the player goes down (must not be negative).
    pub down_at: Option<f32>,
    /// Number of squad members to add.
    pub team: Option<usize>,
    /// Hit-feel fight pose (`fight`, `gun`, `horde20`).
    pub hit_feel: Option<String>,
    /// Gore level for the pictures: `normal` (default) or `low` (wound marks only, R87).
    pub gore: Option<String>,
    /// Wetness of the ground at the start, 0-1 (R88): 1 = soaked (puddles), 0 = dry.
    pub wetness: Option<f32>,
    /// Broken-loop test pose (`bounty`, `water`, `cars`, `ammo`, `pins`).
    pub broken_loop: Option<String>,
    /// Wood in the bag for the bounty pose (default 2).
    pub broken_loop_wood: Option<u32>,
    /// Camp camera side for the upgrade pictures (`overview`, ...).
    pub camp_pose: Option<String>,
    /// Camp night mode (`siege_view`, `probe`, `siege`, `breach`).
    pub camp_night: Option<String>,
    /// Starting wall health of the camp, 0-1.
    pub wall_hp: Option<f32>,
    /// One zombie of this kind in front of the player (`stalker`, ...).
    pub spawn_zombie: Option<String>,
    /// The scripted pen run for this animal (`horse` or `dog`).
    pub pen_run: Option<String>,
    /// The first living recruit goes down once the squad exists.
    #[serde(default)]
    pub downed_recruit: bool,
    /// A tamed horse's health as a fraction of its max, 0-1.
    pub horse_hp_frac: Option<f32>,
    /// The dog's health as a fraction of its max, 0-1.
    pub dog_hp_frac: Option<f32>,
    /// Gunsmith tab to open (`buy`, `sell`, `repair`, `upgrade`).
    pub gunsmith: Option<String>,
    /// Town key: teleport there and open its gun shop.
    pub gunsmith_town: Option<String>,
    /// Set the condition of a weapon in the bag (adds it if absent).
    pub wear: Option<WearSetup>,
    /// Fit attachments on a weapon in the bag (adds it if absent).
    pub mods: Option<ModsSetup>,
    /// Start with night vision on and 2 batteries in the bag.
    #[serde(default)]
    pub nvg: bool,
    /// The storage screen to open with demo items (`car`, `saddlebags`, `hold`).
    pub storage: Option<String>,
    /// Fill the minimap with demo noise rings.
    #[serde(default)]
    pub noise_demo: bool,
    /// The Job Board tab to open (`quick`, `field`, `radio`).
    pub job_tab: Option<String>,
    /// Accept the first offered radio call and guild tasks on start (test only).
    #[serde(default)]
    pub job_demo: bool,
    /// Graphics preset for this run only (`low`, `medium`, `high`).
    pub graphics: Option<String>,
    /// Game mode: `play` (the default, the whole game) or `forest` (the forest walk benchmark).
    pub game_mode: Option<String>,
    /// The player walks forward by itself (a scripted walk).
    #[serde(default)]
    pub autowalk: bool,
    /// Start the flashlight on.
    #[serde(default)]
    pub flashlight: bool,
    /// Start position `[x, z]` on the ground (metres).
    pub start_at: Option<[f32; 2]>,
    /// Take a bug snapshot once this many sim seconds have passed (the scene's own snapshot test).
    pub bug_snapshot_after_s: Option<f32>,
    /// Camp upgrade levels: `max`, or five numbers `walls,guards,workshop,traders,gunsmith`.
    pub camp_levels: Option<String>,
    /// A fixed camera pose (the one "copy camera to scene file" writes, R73).
    pub camera: Option<CameraPose>,
    /// R80: wandering mega-herd pose (`approaching`).
    pub mega_herd: Option<String>,
    /// R81: spawn this many siege attackers arriving from several sides around camp.
    pub siege_count: Option<usize>,
    /// R83: pre-set learned focus side for the scene's siege (`north`, `east`, `south`, `west`).
    pub siege_focus: Option<String>,
    /// R83: optional siege layout mode (`flank_and_pile` places attackers close to show flanking + wall pile-up).
    pub siege_mode: Option<String>,
    /// R84: a base part (window, door or barricade) with boards and damage, and a crowd pressing on it.
    pub breach: Option<BreachSetup>,
    /// R89: a grass fire (or a molotov burst) that starts next to the player.
    pub fire: Option<FireSetup>,
    /// R90: enable the F1 navmesh & agent path lines view.
    #[serde(default)]
    pub nav_view: bool,
    /// R90: spawn an enclosed house + closed door demo with dog/companion outside and player inside.
    #[serde(default)]
    pub nav_door_demo: bool,
    /// R93: animals and zombies placed in lines in front of the player (scene pictures).
    pub wild_spawn: Option<WildSpawnSetup>,
}

/// R93 `setup.wild_spawn`: `animals` (species ids) and `zombies` (zombie kinds) groups.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default, rename_all = "camelCase")]
pub struct WildSpawnSetup {
    pub animals: Vec<WildSpawnGroup>,
    pub zombies: Vec<WildSpawnGroup>,
}

/// One R93 `wild_spawn` group: `id` (species or zombie kind), `count`, `offsetM` (`[side, ahead]` in
/// metres from the player), `spreadM` (gap between members along the side; default 0). Two or more
/// animals in one group form one herd.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default, rename_all = "camelCase")]
pub struct WildSpawnGroup {
    pub id: String,
    pub count: usize,
    pub offset_m: [f32; 2],
    pub spread_m: Option<f32>,
}

/// R89 `setup.fire`: `offsetM` (x, z from the player, metres; default 0,0), `radiusM` (0.5-60,
/// default 3), `molotov` (true = a molotov burst with its flame pool; false = dry cells only).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default, rename_all = "camelCase")]
pub struct FireSetup {
    pub offset_m: Option<[f32; 2]>,
    pub radius_m: Option<f32>,
    pub molotov: Option<bool>,
}

/// R84 `setup.breach`: `part` (`wall_window`, `wall_door`, `barricade`), `pushers` (zombies pressing on it),
/// `boards` (0-3), `hpFrac` (health as a fraction of the maximum, 0.05-1).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default, rename_all = "camelCase")]
pub struct BreachSetup {
    pub part: Option<String>,
    pub pushers: Option<usize>,
    pub boards: Option<u32>,
    pub hp_frac: Option<f32>,
}

/// Camera position in metres, yaw and pitch in radians (yaw 0 looks toward -Z).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CameraPose {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
}

/// A weapon's condition, 0-1.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WearSetup {
    pub weapon: String,
    pub condition: f32,
}

/// Attachments fitted to a weapon (ids as in `data/`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ModsSetup {
    pub weapon: String,
    pub mods: Vec<String>,
}
