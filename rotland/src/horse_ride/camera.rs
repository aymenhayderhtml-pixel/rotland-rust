//! The chase camera behind the ridden horse (R52-07a): 4.5 m back, 2.4 m up, aimed 1.6 m above the
//! horse's back. The same pattern as the rowing boat's chase camera (`boat_ride::chase_camera_for`).

use game::Riding;
use game::horses::ride::RideConfig;
use glam::Vec3;

use super::motion::flat_forward;
use crate::horse_view::HorseSim;

/// `(eye, target)` of the chase camera while the player rides the horse, else `None`.
pub fn chase_camera(sim: &HorseSim, riding: &Riding) -> Option<(Vec3, Vec3)> {
    riding.horse_id()?;
    let t = sim.tamed.as_ref()?;
    Some(chase_for(t.position, t.yaw, &sim.ride_cfg))
}

/// The chase camera for a horse at `pos` facing `yaw`.
pub fn chase_for(pos: Vec3, yaw: f32, cfg: &RideConfig) -> (Vec3, Vec3) {
    let back = -flat_forward(yaw);
    let eye = pos + back * cfg.chase_back_m + Vec3::Y * cfg.chase_up_m;
    let target = pos + Vec3::Y * (cfg.seat_height_m + cfg.chase_aim_above_back_m);
    (eye, target)
}
