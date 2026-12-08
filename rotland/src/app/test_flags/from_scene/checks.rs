//! Scene `setup` value checks (R72), split out of `from_scene.rs`.

use super::*;

/// Checks every value of a scene `setup`. Returns the first problem as text.
pub fn check_scene_setup(s: &SceneSetup) -> Result<(), String> {
    check_fire_and_camera(s)?;
    check_travel_and_spots(s)?;
    check_feel_and_gear(s)?;
    check_camp_and_ui(s)?;
    check_placement(s)?;
    check_siege_and_breach(s)?;
    Ok(())
}

/// The fire and camera numbers.
fn check_fire_and_camera(s: &SceneSetup) -> Result<(), String> {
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
    Ok(())
}

/// The travel spot names and the horse settings that depend on them.
fn check_travel_and_spots(s: &SceneSetup) -> Result<(), String> {
    if let Some(key) = &s.biome
        && BiomeId::from_key(&key.to_ascii_lowercase()).is_none()
    {
        return Err(format!("setup.biome '{key}' is not a biome"));
    }
    if let Some(raw) = &s.mine
        && crate::mine::MineSpot::parse(raw).is_none()
    {
        return Err(format!("setup.mine '{raw}' is not entrance|hall"));
    }
    if let Some(raw) = &s.boat
        && BoatFlag::parse(raw).is_none()
    {
        return Err(format!("setup.boat '{raw}' is not a lake spot"));
    }
    if let Some(raw) = &s.train
        && super::super::TrainFlag::parse(raw).is_none()
    {
        return Err(format!("setup.train '{raw}' is not station|ride"));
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
    Ok(())
}

/// The hit feel, camp night and combat gear settings.
fn check_feel_and_gear(s: &SceneSetup) -> Result<(), String> {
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
    Ok(())
}

/// The wear, bag and screen settings.
fn check_camp_and_ui(s: &SceneSetup) -> Result<(), String> {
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
    Ok(())
}

/// The start position and timed events.
fn check_placement(s: &SceneSetup) -> Result<(), String> {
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
    Ok(())
}

/// The siege and breach showcase settings.
fn check_siege_and_breach(s: &SceneSetup) -> Result<(), String> {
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
