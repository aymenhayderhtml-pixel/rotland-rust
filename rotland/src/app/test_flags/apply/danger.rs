use super::*;

/// Id of the tamed test horse in the R53 pictures (the offset the tame test uses for its test horse).
pub(super) const DANGER_TEST_HORSE_ID: u64 = 1 << 50;
/// The zombie kind the `--horse=danger` picture spawns.
pub(super) const DANGER_ZOMBIE_KIND: &str = "walker";
/// Metres from the horse to the zombie in `--horse=danger` (picture spot).
pub(super) const DANGER_ZOMBIE_M: f32 = 8.0; // new: DECISIONS 2026-12-03 (R53-10 picture spot)
/// The second zombie of `--horse=hurt`, on the same side as the first (picture spot).
pub(super) const HURT_SECOND_ZOMBIE_M: f32 = 9.5; // new: DECISIONS 2026-12-03 (R53-11 picture spot)
/// Horse health for `--horse=hurt` when `--horse-hp` is not given (picture spot).
pub(super) const HURT_DEFAULT_HP: f32 = 25.0; // new: DECISIONS 2026-12-03 (R53-10 picture spot)

/// The item the `--horse=fight` picture holds: `--horse-weapon` (pistol by default).
pub(in crate::app::test_flags) fn fight_weapon_id(weapon: Option<HorseWeapon>) -> &'static str {
    match weapon.unwrap_or(HorseWeapon::Pistol) {
        HorseWeapon::Pistol => "pistol",
        HorseWeapon::Knife => "knife",
        HorseWeapon::Bat => "bat",
        HorseWeapon::Spear => "spear",
    }
}

/// Sets up the R53 danger pictures: a waiting tamed horse at the plains anchor, with the health that
/// `hurt` or `dead` asks for (through the real rules), and one zombie 8 m from it for `danger`.
pub(super) fn apply_danger_pictures(
    flag: HorseFlag,
    horse_hp: Option<f32>,
    pose: &HorseFlagPose,
    actors: &mut ActorsState,
    ground: &dyn Fn(f32, f32) -> f32,
) {
    let Some(h) = actors.horses.as_mut() else {
        return;
    };
    let anchor = pose.anchor_xz;
    let player = Vec2::new(pose.pos.x, pose.pos.z);
    // The player stands `back` from the anchor, and the horse faces the player
    let back = (player - anchor).normalize_or(Vec2::X);
    let sim = &mut h.sim;
    sim.tamed = Some(TamedHorse {
        id: DANGER_TEST_HORSE_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Stay,
        position: Vec3::new(anchor.x, ground(anchor.x, anchor.y), anchor.y),
        yaw: yaw_facing(back),
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    match flag {
        // The hit that takes the horse to its hp: the real rule starts the flee (the flee timer counts up)
        HorseFlag::Hurt => {
            let hp = horse_hp.unwrap_or(HURT_DEFAULT_HP);
            sim.danger = HorseHealth::new(&sim.danger_cfg);
            let _ = sim.danger.take_hit(sim.danger_cfg.max_health - hp, false, &sim.danger_cfg);
            sim.zombie_clear = false;
        }
        HorseFlag::Dead => {
            sim.danger = HorseHealth::new(&sim.danger_cfg);
            let max = sim.danger_cfg.max_health;
            let _ = sim.danger.take_hit(max, false, &sim.danger_cfg);
        }
        _ => {}
    }
    // Danger and hurt both have the zombies 8 m off (the hurt horse flees from them)
    if matches!(flag, HorseFlag::Danger | HorseFlag::Hurt)
        && let Some(z) = actors.zombies.as_mut()
    {
        let side = Vec2::new(-back.y, back.x);
        // Danger: one zombie on each side. Hurt: both on one side, so the flee runs across the view
        // (two zombies on opposite sides cancel out and the horse would not flee).
        let spots = if flag == HorseFlag::Hurt {
            [(side, DANGER_ZOMBIE_M), (side, HURT_SECOND_ZOMBIE_M)]
        } else {
            [(side, DANGER_ZOMBIE_M), (-side, DANGER_ZOMBIE_M)]
        };
        for (dir, metres) in spots {
            let at = anchor + dir * metres;
            z.spawn_kind(DANGER_ZOMBIE_KIND, Vec3::new(at.x, ground(at.x, at.y), at.y));
        }
    }
}

/// The picture a `--horse=` flag holds (R52-07b): `gaits` rides one gait from one camera side,
/// `mount` stops in the middle of the mount. Other flags have no ride picture.
pub(super) fn ride_picture_for(flag: HorseFlag, gait: Option<HorseGait>, cam: Option<HorseCam>) -> Option<RidePicture> {
    let cam = match cam.unwrap_or_default() {
        HorseCam::Side => CamSide::Side,
        HorseCam::Front => CamSide::Front,
        HorseCam::Back => CamSide::Back,
    };
    // The solid picture trots at the fence unless a gait is asked for (R52-10)
    let gait = match (gait, flag) {
        (None, HorseFlag::Solid) => Gait::Trot,
        (gait, _) => match gait.unwrap_or_default() {
            HorseGait::Idle => Gait::Idle,
            HorseGait::Walk => Gait::Walk,
            HorseGait::Trot => Gait::Trot,
            HorseGait::Gallop => Gait::Gallop,
        },
    };
    match flag {
        HorseFlag::Gaits => Some(RidePicture { gait, cam, mid_mount: false, solid: false }),
        HorseFlag::Mount => Some(RidePicture { gait: Gait::Idle, cam, mid_mount: true, solid: false }),
        HorseFlag::Solid => Some(RidePicture { gait, cam, mid_mount: false, solid: true }),
        // The saddle fight picture (R53-11): the close camera from the side, the front or the back
        HorseFlag::Fight => Some(RidePicture { gait, cam, mid_mount: false, solid: false }),
        _ => None,
    }
}
