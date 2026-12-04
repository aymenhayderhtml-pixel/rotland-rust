//! `--camp-pose=stable|kennel`: the camera spot for the pen pictures (R59-04).
//!
//! The pen centre comes from `data/camp_layout.json` (`stableOffset` / `kennelOffset`, site-local like
//! `doctorOffset`, added by R59-01). While those keys are missing the pose gives `None` and the caller warns.

use glam::Vec2;

use super::camp_pose::{local_to_world, CampPose};
use crate::app::metro_flags::yaw_facing;

// new: DECISIONS 2026-12-04 (pen picture distance, test pose only; close so the animal is seen)
const PEN_POSE_M: f32 = 7.0;
/// Look-at height for a pen picture, metres above the camp ground (test aim only).
// new: DECISIONS 2026-12-04 (look-at height for a pen, test aim only)
pub const PEN_AIM_M: f32 = 1.0;

/// The layout key of a pen pose, or `None` for the other poses.
fn pen_offset_key(pose: CampPose) -> Option<&'static str> {
    match pose {
        CampPose::Stable => Some("stableOffset"),
        CampPose::Kennel => Some("kennelOffset"),
        _ => None,
    }
}

/// Reads a site-local `[x, z]` pair from `data/camp_layout.json`. `None` if the key or file is missing.
fn read_offset(key: &str) -> Option<Vec2> {
    let text = std::fs::read_to_string(paths::repo_path("data/camp_layout.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let pair = value.get(key)?.as_array()?;
    let x = pair.first()?.as_f64()? as f32;
    let z = pair.get(1)?.as_f64()? as f32;
    Some(Vec2::new(x, z))
}

/// For a pen pose: `(pen centre, camera spot, godot yaw)` in world XZ. The camera stands `PEN_POSE_M`
/// from the pen on the camp-centre side and faces the pen.
pub fn pen_pose(pose: CampPose, site_center: Vec2, site_yaw: f32) -> Option<(Vec2, Vec2, f32)> {
    let local = read_offset(pen_offset_key(pose)?)?;
    let target = site_center + local_to_world(local, site_yaw);
    let toward_centre = site_center - target;
    let unit = if toward_centre.length_squared() > 1e-6 { toward_centre.normalize() } else { Vec2::X };
    let spot = target + unit * PEN_POSE_M;
    Some((target, spot, yaw_facing(target - spot)))
}
