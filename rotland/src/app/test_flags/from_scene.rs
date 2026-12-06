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

/// Checks every value of a scene `setup`. Returns the first problem as text.
pub fn check_scene_setup(s: &SceneSetup) -> Result<(), String> {
    if let Some(f) = &s.fire {
        let r = f.radius_m.unwrap_or(3.0);
        let finite = f.offset_m.is_none_or(|o| o.iter().all(|v| v.is_finite() && v.abs() <= 200.0));
        if !(0.5..=60.0).contains(&r) || !finite {
            return Err("setup.fire: radiusM must be 0.5-60 and offsetM within 200 m".to_string());
        }
    }
    if let Some(cam) = &s.camera
        && !(cam.pos.iter().all(|v| v.is_finite()) && cam.yaw.is_finite() && cam.pitch.is_finite())
    {
        return Err("setup.camera has a value that is not a number".to_string());
    }
    if let Some(key) = &s.biome
        && BiomeId::from_key(&key.to_ascii_lowercase()).is_none()
    {
        return Err(format!("setup.biome '{key}' is not a biome"));
    }
    if let Some(raw) = &s.boat
        && BoatFlag::parse(raw).is_none()
    {
        return Err(format!("setup.boat '{raw}' is not a lake spot"));
    }
    if let Some(raw) = &s.horse
        && HorseFlag::parse(raw).is_none()
    {
        return Err(format!("setup.horse '{raw}' is not a horse spot"));
    }
    let horse_only = [
        (s.horse_gait.is_some(), "horse_gait"),
        (s.horse_cam.is_some(), "horse_cam"),
        (s.horse_weapon.is_some(), "horse_weapon"),
        (s.horse_hp.is_some(), "horse_hp"),
    ];
    if s.horse.is_none()
        && let Some((_, name)) = horse_only.iter().find(|(set, _)| *set)
    {
        return Err(format!("setup.{name} needs setup.horse"));
    }
    if let Some(raw) = &s.horse_gait
        && HorseGait::parse(raw).is_none()
    {
        return Err(format!("setup.horse_gait '{raw}' is not idle|walk|trot|gallop"));
    }
    if let Some(raw) = &s.horse_cam
        && HorseCam::parse(raw).is_none()
    {
        return Err(format!("setup.horse_cam '{raw}' is not side|front|back"));
    }
    if let Some(raw) = &s.horse_weapon
        && HorseWeapon::parse(raw).is_none()
    {
        return Err(format!("setup.horse_weapon '{raw}' is not pistol|knife|bat|spear"));
    }
    if let Some(hp) = s.horse_hp
        && !(0.0..=100.0).contains(&hp)
    {
        return Err(format!("setup.horse_hp {hp} must be from 0 to 100"));
    }
    if let Some(raw) = &s.tower_style
        && TowerStyle::parse(raw).is_none()
    {
        return Err(format!("setup.tower_style '{raw}' is not brick|stone|glass|slab|deco"));
    }
    if let Some(raw) = &s.travel
        && !matches!(raw.as_str(), "safehouse" | "camp")
    {
        return Err(format!("setup.travel '{raw}' must be safehouse or camp"));
    }
    if let Some(raw) = &s.hit_feel
        && HitFeelFlag::parse(raw).is_none()
    {
        return Err(format!("setup.hit_feel '{raw}' is not a known pose"));
    }
    if let Some(raw) = &s.gore
        && !matches!(raw.trim().to_ascii_lowercase().as_str(), "normal" | "low")
    {
        return Err(format!("setup.gore '{raw}' must be normal or low"));
    }
    if let Some(raw) = &s.broken_loop
        && BrokenLoopFlag::parse(raw).is_none()
    {
        return Err(format!("setup.broken_loop '{raw}' is not a known loop"));
    }
    if let Some(raw) = &s.camp_pose
        && CampPose::parse(raw).is_none()
    {
        return Err(format!("setup.camp_pose '{raw}' is not a known side"));
    }
    if let Some(raw) = &s.camp_night
        && CampNightFlag::parse(raw).is_none()
    {
        return Err(format!("setup.camp_night '{raw}' is not a known mode"));
    }
    if let Some(hp) = s.wall_hp
        && !(0.0..=1.0).contains(&hp)
    {
        return Err(format!("setup.wall_hp {hp} must be from 0 to 1"));
    }
    if let Some(raw) = &s.pen_run
        && parse_pen_run(raw).is_none()
    {
        return Err(format!("setup.pen_run '{raw}' is not horse or dog"));
    }
    for (value, name) in [(s.horse_hp_frac, "horse_hp_frac"), (s.dog_hp_frac, "dog_hp_frac")] {
        if let Some(v) = value
            && parse_hp_frac(&v.to_string()).is_none_or(|_| !(0.0..=1.0).contains(&v))
        {
            return Err(format!("setup.{name} {v} must be from 0 to 1"));
        }
    }
    if let Some(raw) = &s.gunsmith
        && GunsmithTab::parse_name(raw).is_none()
    {
        return Err(format!("setup.gunsmith '{raw}' is not buy|sell|repair|upgrade"));
    }
    if let Some(w) = &s.wear
        && (w.weapon.trim().is_empty() || !w.condition.is_finite())
    {
        return Err("setup.wear needs a weapon name and a condition".to_string());
    }
    if let Some(m) = &s.mods
        && (m.weapon.trim().is_empty() || m.mods.is_empty())
    {
        return Err("setup.mods needs a weapon name and at least one mod".to_string());
    }
    if let Some(raw) = &s.storage
        && parse_storage(raw).is_none()
    {
        return Err(format!("setup.storage '{raw}' is not car|saddlebags|hold"));
    }
    if let Some(raw) = &s.job_tab
        && parse_job_tab(raw).is_none()
    {
        return Err(format!("setup.job_tab '{raw}' is not quick|field|radio"));
    }
    if let Some(raw) = &s.graphics
        && parse_graphics_flag(Some(raw)).is_none()
    {
        return Err(format!("setup.graphics '{raw}' is not low|medium|high"));
    }
    if let Some(raw) = &s.game_mode
        && !matches!(raw.as_str(), "play" | "forest")
    {
        return Err(format!("setup.game_mode '{raw}' must be play or forest"));
    }
    if let Some(raw) = &s.camp_levels
        && crate::camp::camp_upgrade_view::parse_camp_levels(raw).is_none()
    {
        return Err(format!("setup.camp_levels '{raw}' must be max or five numbers"));
    }
    if let Some([x, z]) = s.start_at
        && !(x.is_finite() && z.is_finite())
    {
        return Err("setup.start_at needs two finite numbers".to_string());
    }
    if let Some(t) = s.bug_snapshot_after_s
        && !(t.is_finite() && t > 0.0)
    {
        return Err(format!("setup.bug_snapshot_after_s {t} must be above 0"));
    }
    if let Some(t) = s.down_at
        && (!t.is_finite() || t < 0.0)
    {
        return Err(format!("setup.down_at {t} must be 0 or more"));
    }
    if let Some(raw) = &s.mega_herd
        && !raw.trim().eq_ignore_ascii_case("approaching")
    {
        return Err(format!("setup.mega_herd '{raw}' must be approaching"));
    }
    if let Some(n) = s.siege_count
        && !(1..=500).contains(&n)
    {
        return Err(format!("setup.siege_count {n} must be from 1 to 500"));
    }
    if let Some(raw) = &s.siege_focus
        && game::horde_tactics::CampSide::parse(raw).is_none()
    {
        return Err(format!("setup.siege_focus '{raw}' must be north|east|south|west"));
    }
    if let Some(raw) = &s.siege_mode
        && !matches!(raw.trim().to_ascii_lowercase().as_str(), "flank_and_pile")
    {
        return Err(format!("setup.siege_mode '{raw}' must be flank_and_pile"));
    }
    if let Some(b) = &s.breach {
        let part = b.part.as_deref().unwrap_or("wall_window");
        if !matches!(part, "wall_window" | "wall_door" | "barricade") {
            return Err(format!("setup.breach.part '{part}' must be wall_window|wall_door|barricade"));
        }
        // new: DECISIONS 2026-12-06 (a showcase crowd of up to 40, up to 3 boards)
        if b.pushers.is_some_and(|n| n > 40) || b.boards.is_some_and(|n| n > 3) {
            return Err("setup.breach: pushers must be 0-40 and boards 0-3".to_string());
        }
        // new: DECISIONS 2026-12-06 (health fraction from almost broken to full)
        if b.hp_frac.is_some_and(|f| !(0.05..=1.0).contains(&f)) {
            return Err("setup.breach.hpFrac must be from 0.05 to 1".to_string());
        }
    }
    Ok(())
}

/// Copies the scene's setup into the test settings. Call only after `check_scene_setup` passed.
pub fn apply_scene_setup(flags: &mut TestFlags, s: &SceneSetup) {
    flags.biome = s.biome.as_deref().and_then(|k| BiomeId::from_key(&k.to_ascii_lowercase()));
    flags.town = s.town.as_deref().map(|t| t.trim().to_ascii_lowercase());
    flags.metro = s.metro.as_deref().map(|t| t.trim().to_ascii_lowercase());
    flags.boat = s.boat.as_deref().and_then(BoatFlag::parse);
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
