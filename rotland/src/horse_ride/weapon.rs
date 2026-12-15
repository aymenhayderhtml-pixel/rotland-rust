//! Fighting from the saddle (R53-08): which weapons the rider may use on the horse, and which
//! upper-body clip plays. The rules are pure (`game_player::riding_weapon`); this file wires them.

use std::sync::OnceLock;

use game::riding_weapon::RidingWeaponText;
use game::{WeaponDef, WeaponKind};
use game_player::horse_gear::{MountedSwingConfig, mounted_swing_takes};
use humanoid::ride_anim::RideUpperAction;

/// The notice texts, loaded once from `data/riding_weapons.json` (defaults if the file is missing).
pub fn saddle_text() -> &'static RidingWeaponText {
    static TEXT: OnceLock<RidingWeaponText> = OnceLock::new();
    TEXT.get_or_init(|| RidingWeaponText::from_repo().unwrap_or_default())
}

/// The notice to show when the rider tries `kind` from the saddle, or `None` when it is allowed.
/// `kind` is the weapon kind name ("gun", "melee", "bow" or "throwable").
pub fn saddle_refusal_for(riding_horse: bool, kind: &str, two_handed: bool, text: &RidingWeaponText) -> Option<String> {
    if !riding_horse {
        return None;
    }
    if kind == "bow" || kind == "throwable" {
        return Some(text.must_be_on_foot_notice.clone());
    }
    game::riding_weapon::saddle_refusal(kind, two_handed, text).map(str::to_string)
}

/// The saddle notice for the equipped weapon (`None` when no weapon, or when it is allowed).
pub fn saddle_notice(riding_horse: bool, def: Option<&WeaponDef>) -> Option<String> {
    let def = def?;
    let kind = match def.kind {
        WeaponKind::Gun => "gun",
        WeaponKind::Melee => "melee",
        WeaponKind::Bow => "bow",
        WeaponKind::Throwable => "throwable",
    };
    saddle_refusal_for(riding_horse, kind, def.two_handed, saddle_text())
}

/// The upper-body action from the saddle: a gun while it fires or aims, a melee weapon while it swings.
/// `fired_or_swing` is true while the shot (or the aim) or the swing is active.
pub fn upper_action(kind: &str, is_gun: bool, fired_or_swing: bool) -> RideUpperAction {
    if !fired_or_swing {
        RideUpperAction::None
    } else if is_gun {
        RideUpperAction::AimPistol
    } else if kind == "melee" {
        RideUpperAction::Swing1h
    } else {
        RideUpperAction::None
    }
}

/// The mounted swing numbers, loaded once from `data/horse_gear.json`.
pub fn mounted_cfg() -> &'static MountedSwingConfig {
    static CFG: OnceLock<MountedSwingConfig> = OnceLock::new();
    CFG.get_or_init(|| {
        MountedSwingConfig::from_repo().unwrap_or(MountedSwingConfig {
            // data: horse_gear.json mountedSwing
            reach_m: 2.2,
            damage_mul: 0.8,
            cooldown_sec: 0.6,
        })
    })
}

/// The mounted melee swing (V10 V7): left click while riding with a one-handed melee weapon hits
/// every zombie beside the horse. The damage comes from the weapon, scaled by the mounted swing
/// numbers. `already_hit` are the ids the normal swing hit this frame, so each zombie is hit once.
/// Returns how many zombies were hit.
pub fn mounted_swing(
    riding_horse: bool,
    weapon: Option<&WeaponDef>,
    rider: glam::Vec3,
    already_hit: &[u64],
    zombies: &mut crate::zombies::Zombies,
) -> u32 {
    if !riding_horse {
        return 0;
    }
    let Some(def) = weapon else { return 0 };
    if def.kind != WeaponKind::Melee || def.two_handed {
        return 0;
    }
    let cfg = mounted_cfg();
    let mut hits = 0;
    for target in zombies.targets() {
        if !mounted_swing_takes(
            [rider.x, rider.z],
            [target.position.x, target.position.z],
            cfg.reach_m,
            already_hit.contains(&target.id),
        ) {
            continue;
        }
        let dir = (target.position - rider).normalize_or_zero();
        let damage = game::DamageInfo {
            amount: def.damage * cfg.damage_mul,
            source: Some(1),
            hit_point: glam::Vec3::ZERO,
            direction: dir,
            damage_type: "melee".to_string(),
            headshot: false,
            leg_hit: false,
        };
        zombies.hit(target.id, damage, dir * def.knockback);
        hits += 1;
    }
    hits
}

/// Whether the upper-body action is active this frame (R53-08 fix). A gun counts only while it is aimed
/// or just fired (`just_fired`: the muzzle flash timer runs); a melee weapon only while its swing plays.
/// A gun that is merely held while riding shows the normal riding arms.
pub fn upper_active(is_gun: bool, aimed: bool, just_fired: bool, swinging: bool) -> bool {
    if is_gun { aimed || just_fired } else { swinging }
}
