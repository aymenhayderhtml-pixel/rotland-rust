//! The lower chase camera behind a rowing boat (pure).

use glam::Vec3;

use super::config::BoatConfig;
use super::motion::Boat;

/// Height above the water line that the camera looks at.
// new: DECISIONS 2026-11-29 (look a metre above the water so the rower and bow stay in frame)
const LOOK_AT_ABOVE_WATER_M: f32 = 1.0;

/// Eye and target for the chase camera. The eye sits `chaseCamDistanceM` behind the boat and
/// `chaseCamHeightM` above the water line `water_y`; the target is a point above the hull.
pub fn chase_camera(boat: &Boat, cfg: &BoatConfig, water_y: f32) -> (Vec3, Vec3) {
    let fwd2 = boat.forward();
    let fwd = Vec3::new(fwd2.x, 0.0, fwd2.y);
    let hull = Vec3::new(boat.pos.x, water_y, boat.pos.y);
    let eye = hull - fwd * cfg.chase_cam_distance_m + Vec3::Y * cfg.chase_cam_height_m;
    let target = hull + Vec3::Y * LOOK_AT_ABOVE_WATER_M;
    (eye, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec2;

    fn boat() -> Boat {
        Boat {
            id: "b".into(),
            pos: Vec2::new(10.0, -4.0),
            yaw: 0.7,
            speed: 2.0,
        }
    }

    #[test]
    fn boat_rider_chase_camera_is_behind_and_low() {
        let cfg = BoatConfig::default();
        let b = boat();
        let water_y = 3.0;
        let (eye, target) = chase_camera(&b, &cfg, water_y);
        let fwd2 = b.forward();
        let fwd = Vec3::new(fwd2.x, 0.0, fwd2.y);
        let hull = Vec3::new(b.pos.x, water_y, b.pos.y);
        assert!((eye - hull).dot(fwd) < 0.0, "eye must be behind the boat");
        assert!((eye.y - water_y - cfg.chase_cam_height_m).abs() < 1e-5);
        assert!(target.y > water_y, "target is above the water");
        assert!(target.y < eye.y, "camera looks slightly down at the boat");
    }
}
