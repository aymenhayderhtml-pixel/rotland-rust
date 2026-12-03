//! Close camera for the on-foot R53 horse pictures (`--horse=danger|hurt|dead`, R53-11): about 4 m
//! from the horse, from the side, the front or the back (`--horse-cam`). Test only.

use glam::Vec3;

use super::horse::{HorseCam, HorseFlag};

/// Metres from the horse to the picture camera (close enough to read the horse and the zombies).
pub const HORSE_PICTURE_CAM_M: f32 = 4.0; // new: DECISIONS 2026-12-03 (R53-11 close picture)
/// Camera height above the ground.
const HORSE_PICTURE_CAM_UP_M: f32 = 1.4; // new: DECISIONS 2026-12-03 (R53-11 close picture)
/// The point the camera looks at, above the horse's ground.
const HORSE_PICTURE_AIM_UP_M: f32 = 0.9; // new: DECISIONS 2026-12-03 (R53-11 close picture)

/// The camera side when `--horse-cam` is not given: the hurt horse is shown from the front (it runs
/// across the view), the others from the side.
pub fn default_horse_picture_cam(flag: Option<HorseFlag>) -> HorseCam {
    match flag {
        Some(HorseFlag::Hurt) => HorseCam::Front,
        _ => HorseCam::Side,
    }
}

/// True for the on-foot horse pictures that use the close camera.
pub fn uses_horse_picture_cam(flag: Option<HorseFlag>) -> bool {
    matches!(flag, Some(HorseFlag::Danger | HorseFlag::Hurt | HorseFlag::Dead))
}

/// `(eye, target)` of the close camera for a horse standing at `horse` (ground height) and facing `yaw`.
/// `Front` is the side the horse faces, `Back` the side behind it, `Side` the right-hand side.
pub fn horse_picture_camera(horse: Vec3, yaw: f32, cam: HorseCam) -> (Vec3, Vec3) {
    let forward = game::yaw_forward(yaw);
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    let dir = match cam {
        HorseCam::Side => right,
        HorseCam::Front => forward,
        HorseCam::Back => -forward,
    };
    let eye = horse + dir * HORSE_PICTURE_CAM_M + Vec3::Y * HORSE_PICTURE_CAM_UP_M;
    let target = horse + Vec3::Y * HORSE_PICTURE_AIM_UP_M;
    (eye, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_is_about_four_metres_from_the_horse_on_each_side() {
        let horse = Vec3::new(10.0, 2.0, -5.0);
        for cam in [HorseCam::Side, HorseCam::Front, HorseCam::Back] {
            let (eye, target) = horse_picture_camera(horse, 0.3, cam);
            let flat = Vec3::new(eye.x - horse.x, 0.0, eye.z - horse.z);
            assert!((flat.length() - HORSE_PICTURE_CAM_M).abs() < 1e-4, "{cam:?} at {}", flat.length());
            assert!(eye.y > target.y, "the camera looks down at the horse");
        }
    }

    #[test]
    fn front_and_back_are_opposite_and_side_is_across() {
        let horse = Vec3::ZERO;
        // Flat offsets from the horse (the height is the same for all three)
        let flat = |cam| {
            let (eye, _) = horse_picture_camera(horse, 0.0, cam);
            Vec3::new(eye.x, 0.0, eye.z)
        };
        let (front, back, side) = (flat(HorseCam::Front), flat(HorseCam::Back), flat(HorseCam::Side));
        assert!((front + back).length() < 1e-4, "front and back are opposite");
        assert!(front.dot(side).abs() < 1e-3, "side is across the horse");
        assert!(side.length() > 1.0, "side camera is off the horse's line");
    }

    #[test]
    fn only_the_on_foot_horse_pictures_use_it() {
        assert!(uses_horse_picture_cam(Some(HorseFlag::Danger)));
        assert!(uses_horse_picture_cam(Some(HorseFlag::Hurt)));
        assert!(uses_horse_picture_cam(Some(HorseFlag::Dead)));
        assert!(!uses_horse_picture_cam(Some(HorseFlag::Fight)));
        assert!(!uses_horse_picture_cam(None));
    }
}
