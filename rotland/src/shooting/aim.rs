//! Aim field-of-view numbers and the per-weapon aim FOV rule.

use game::WeaponDef;
use glam::Vec3;

/// Camera aim FOVs from scripts/Player/CameraRig.cs.
pub const THIRD_PERSON_AIM_FOV: f32 = 55.0;
pub const FIRST_PERSON_AIM_FOV: f32 = 50.0;

/// Aim FOV for a weapon: scope FOV if scoped (including scoped crossbows), else 50 deg for 1st-person or 55 deg for 3rd-person.
/// Returns None for unscoped non-guns (melee, unscoped bows).
pub fn aim_fov(weapon: &WeaponDef, first_person: bool) -> Option<f32> {
    if let Some(scope) = &weapon.scope {
        return Some(scope.fov);
    }
    if !weapon.is_gun() {
        return None;
    }
    if first_person {
        Some(FIRST_PERSON_AIM_FOV)
    } else {
        Some(THIRD_PERSON_AIM_FOV)
    }
}

/// Where a shot starts and which way it points. The camera ray finds the world point under the
/// crosshair (`focus` = its world hit distance, else `range`); the shot leaves `muzzle` toward that
/// point, so a zombie close to the player, low on screen, is still hit. Falls back to the camera ray
/// when that point lies behind the muzzle (a wall right in front of the camera).
pub fn converged_shot(eye: Vec3, aim: Vec3, muzzle: Vec3, focus: Option<f32>, range: f32) -> (Vec3, Vec3) {
    let aim = aim.normalize_or_zero();
    let point = eye + aim * focus.unwrap_or(range).min(range);
    let to = point - muzzle;
    if to.dot(aim) <= 0.0 {
        return (eye, aim);
    }
    (muzzle, to.normalize())
}

#[cfg(test)]
mod converge_tests {
    use super::converged_shot;
    use glam::Vec3;

    #[test]
    fn close_zombie_under_crosshair_is_on_the_shot_path() {
        // Third-person: camera 4 m behind the player and 3.9 m up, looking down 14 degrees.
        let eye = Vec3::new(0.0, 3.9, 4.0);
        let aim = Vec3::new(0.0, -0.249, -1.0).normalize();
        let muzzle = Vec3::new(0.0, 1.35, 0.0);
        // The crosshair meets the ground about 16 m from the camera.
        let (origin, dir) = converged_shot(eye, aim, muzzle, Some(16.0), 120.0);
        assert_eq!(origin, muzzle);
        // A zombie 1.5 m straight ahead (its body is 0 to 1.5 m high) is crossed at a height inside the body.
        let t = 1.5 / -dir.z;
        let y = origin.y + dir.y * t;
        assert!((0.2..1.4).contains(&y), "shot passes at {y} m");
    }

    #[test]
    fn focus_behind_muzzle_uses_camera_ray() {
        let eye = Vec3::new(0.0, 3.9, 4.0);
        let aim = Vec3::NEG_Z;
        let muzzle = Vec3::new(0.0, 1.35, 0.0);
        // A wall 0.5 m in front of the camera: the focus is behind the muzzle, so keep the camera ray.
        assert_eq!(converged_shot(eye, aim, muzzle, Some(0.5), 120.0), (eye, aim));
    }
}
