//! Scene setup -> test settings (R72). Values in a scene file's `setup` are checked here once,
//! when the scene file is read, and applied to `TestFlags` with no string flags in between.

use crate::scene::setup::SceneSetup;

use super::boat::BoatFlag;
use super::broken_loops::BrokenLoopFlag;
use super::camp_night::{start_wall_frac, CampNightFlag, CampNightRun};
use super::camp_pose::CampPose;
use super::hit_feel::HitFeelFlag;
use super::horse::{HorseCam, HorseFlag, HorseGait, HorseWeapon};
use super::pen_run::PenRun;
use super::graphics::parse_graphics_flag;
use super::job_flags::parse_job_tab;
use super::squad_flags::{parse_hp_frac, parse_pen_run};
use super::storage_flags::parse_storage;
use super::TestFlags;
use rotland_ui::gunsmith_ui::GunsmithTab;
use world::{BiomeId, TowerStyle};

mod checks;

pub use checks::check_scene_setup;

/// Copies the scene's setup into the test settings. Call only after `check_scene_setup` passed.
pub fn apply_scene_setup(flags: &mut TestFlags, s: &SceneSetup) {
    flags.biome = s.biome.as_deref().and_then(|k| BiomeId::from_key(&k.to_ascii_lowercase()));
    flags.town = s.town.as_deref().map(|t| t.trim().to_ascii_lowercase());
    flags.metro = s.metro.as_deref().map(|t| t.trim().to_ascii_lowercase());
    if let Some(mine) = &s.mine {
        flags.mine = Some(mine.trim().to_ascii_lowercase());
    }
    flags.boat = s.boat.as_deref().and_then(BoatFlag::parse);
    flags.train = s.train.as_deref().and_then(super::TrainFlag::parse);
    flags.horse = s.horse.as_deref().and_then(HorseFlag::parse);
    flags.horse_gait = s.horse_gait.as_deref().and_then(HorseGait::parse);
    flags.horse_cam = s.horse_cam.as_deref().and_then(HorseCam::parse);
    flags.horse_weapon = s.horse_weapon.as_deref().and_then(HorseWeapon::parse);
    flags.horse_hp = s.horse_hp;
    flags.tower_style = s.tower_style.as_deref().and_then(TowerStyle::parse);
    flags.trailhead = s.trailhead;
    flags.bridge = s.bridge;
    flags.river = s.river;
    flags.travel = s.travel.clone();
    flags.tp_rescue = s.tp_rescue;
    flags.hold_e = s.hold_e;
    flags.map = s.map;
    flags.down_at = s.down_at;
    flags.team = s.team.unwrap_or(0);
    apply_batch_two(flags, s);
    apply_batch_three(flags, s);
}

/// Gunsmith, bag and screen settings (batch 3).
fn apply_batch_three(flags: &mut TestFlags, s: &SceneSetup) {
    flags.gunsmith = s.gunsmith.as_deref().and_then(GunsmithTab::parse_name);
    flags.gunsmith_town = s.gunsmith_town.as_deref().map(|t| t.trim().to_ascii_lowercase());
    flags.wear = s
        .wear
        .as_ref()
        .map(|w| (w.weapon.trim().to_ascii_lowercase(), w.condition.clamp(0.0, 1.0)));
    flags.mods = s.mods.as_ref().map(|m| {
        (
            m.weapon.trim().to_ascii_lowercase(),
            m.mods.iter().map(|x| x.trim().to_ascii_lowercase()).filter(|x| !x.is_empty()).collect(),
        )
    });
    flags.nvg = s.nvg;
    flags.storage = s.storage.as_deref().and_then(parse_storage);
    flags.noise_demo = s.noise_demo;
    flags.job_tab = s.job_tab.as_deref().and_then(parse_job_tab);
    flags.job_demo = s.job_demo;
    flags.graphics = s.graphics.as_deref().and_then(|g| parse_graphics_flag(Some(g)));
    flags.mega_herd = s.mega_herd.as_deref().map(|v| v.trim().to_ascii_lowercase());
    flags.siege_count = s.siege_count;
    flags.siege_focus = s.siege_focus.as_deref().and_then(game::horde_tactics::CampSide::parse);
    flags.siege_mode = s.siege_mode.as_deref().map(|v| v.trim().to_ascii_lowercase());
    flags.breach = s.breach.clone();
    flags.nav_view = s.nav_view;
    flags.nav_door_demo = s.nav_door_demo;
}

/// The combat and camp settings (batch 2). Derived values (camp night run, wall start, pen judge)
/// are computed here, as the command line used to do.
fn apply_batch_two(flags: &mut TestFlags, s: &SceneSetup) {
    flags.hit_feel = s.hit_feel.as_deref().and_then(HitFeelFlag::parse);
    flags.gore_low = s.gore.as_deref().is_some_and(|g| g.trim().eq_ignore_ascii_case("low"));
    flags.wetness = s.wetness.map(|v| v.clamp(0.0, 1.0));
    flags.wild_spawn = s.wild_spawn.clone();
    flags.fire = s.fire.as_ref().map(|f| super::FireFlag {
        offset: f.offset_m.unwrap_or([0.0, 0.0]),
        radius_m: f.radius_m.unwrap_or(3.0),
        molotov: f.molotov.unwrap_or(false),
    });
    flags.broken_loop = s.broken_loop.as_deref().and_then(BrokenLoopFlag::parse);
    flags.broken_loop_wood = s.broken_loop_wood;
    flags.camp_pose = s.camp_pose.as_deref().and_then(CampPose::parse);
    flags.camp_night = s.camp_night.as_deref().and_then(CampNightFlag::parse);
    flags.wall_hp_frac = start_wall_frac(flags.camp_night, s.wall_hp);
    flags.camp_night_run = flags.camp_night.and_then(CampNightRun::new);
    flags.spawn_zombie = s.spawn_zombie.as_deref().map(|z| z.trim().to_ascii_lowercase());
    flags.pen_run = s.pen_run.as_deref().and_then(parse_pen_run);
    flags.pen_run_state = flags.pen_run.map(PenRun::new);
    flags.downed_recruit = s.downed_recruit;
    flags.horse_hp_frac = s.horse_hp_frac;
    flags.dog_hp_frac = s.dog_hp_frac;
}
