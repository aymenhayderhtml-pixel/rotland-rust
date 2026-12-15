//! The chase camera behind the ridden horse (R52-07a): 3.2 m back, 2.4 m up (closer since v3.1, ISSUES 011), aimed 1.6 m above the
//! horse's back. The same pattern as the rowing boat's chase camera (`boat_ride::chase_camera_for`).

use game::Riding;
use game::horses::ride::RideConfig;
use glam::Vec3;

use super::motion::{flat_forward, flat_right};
use super::picture::CamSide;
use crate::horse_view::HorseSim;

/// `(eye, target)` of the chase camera while the player rides the horse, else `None`. A ride picture
/// (`--horse-cam`, R52-07b) picks the side instead of the chase view behind the horse.
pub fn chase_camera(sim: &HorseSim, riding: &Riding) -> Option<(Vec3, Vec3)> {
    riding.horse_id()?;
    let t = sim.tamed.as_ref()?;
    match sim.ride_picture {
        Some(p) => Some(picture_camera(t.position, t.yaw, &sim.ride_cfg, p.cam)),
        None => Some(chase_for(t.position, t.yaw, &sim.ride_cfg)),
    }
}

/// The picture camera for a horse at `pos` facing `yaw`: the same distances as the chase camera,
/// but from the side, the front or the back.
pub fn picture_camera(pos: Vec3, yaw: f32, cfg: &RideConfig, cam: CamSide) -> (Vec3, Vec3) {
    let dir = match cam {
        CamSide::Side => flat_right(yaw),
        CamSide::Front => flat_forward(yaw),
        CamSide::Back => -flat_forward(yaw),
    };
    let eye = pos + dir * cfg.chase_back_m + Vec3::Y * cfg.chase_up_m;
    let target = pos + Vec3::Y * (cfg.seat_height_m + cfg.chase_aim_above_back_m);
    (eye, target)
}

/// The chase camera for a horse at `pos` facing `yaw`.
pub fn chase_for(pos: Vec3, yaw: f32, cfg: &RideConfig) -> (Vec3, Vec3) {
    let back = -flat_forward(yaw);
    let eye = pos + back * cfg.chase_back_m + Vec3::Y * cfg.chase_up_m;
    let target = pos + Vec3::Y * (cfg.seat_height_m + cfg.chase_aim_above_back_m);
    (eye, target)
}
