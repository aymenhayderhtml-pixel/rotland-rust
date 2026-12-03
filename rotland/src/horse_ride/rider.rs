//! The saddle and the rider's body matrix on the horse's `saddle` joint (R52-07b). Pure: the render
//! code passes in the horse's matrices. The saddle mesh and `riderSeatOffsetM` are authored in model
//! axes (not the bone's own axes), so only the joint's MOVEMENT is applied: the skin matrix. The
//! joint's rest position is then the origin they hang from.

use game::horses::ride::RideConfig;
use glam::{Mat4, Vec3};

/// World matrix of the saddle frame for one frame. `model` is the horse's transform, `skin_joint` the
/// `saddle` joint's skin matrix (posed global x inverse bind), and `rest_joint` the joint's rest
/// global matrix (model space). Result: model * skin_joint * translate(rest position). A rest pose
/// has `skin_joint` = identity, so the saddle sits upright on the horse's back.
pub fn saddle_world(model: Mat4, skin_joint: Mat4, rest_joint: Mat4) -> Mat4 {
    model * skin_joint * Mat4::from_translation(rest_joint.w_axis.truncate())
}

/// World matrix of the rider's body (its root, at the feet) for a saddle frame from `saddle_world`.
pub fn rider_world(saddle: Mat4, cfg: &RideConfig) -> Mat4 {
    saddle * Mat4::from_translation(Vec3::from_array(cfg.rider_seat_offset_m))
}
