//! `--horse=coats`: the four coats standing in a line, side on to the camera.

use glam::Vec2;
use game::horses::HorseCoat;

use super::clips::phase_of;
use super::sim::DrawHorse;

/// Distance between neighbouring horses in the line (body is 2.4 m long).
// new: DECISIONS 2026-12-01 (picture spacing so no two horses overlap)
pub const COAT_SPACING_M: f32 = 2.5;

/// Four horses (bay, chestnut, black, dapple) in a line through `anchor`, across the view direction
/// `view_dir` (player to anchor, xz), each facing sideways so its profile shows. Standing on the ground.
pub fn spawn_pose_coats(anchor: Vec2, view_dir: Vec2, ground: &dyn Fn(f32, f32) -> f32) -> Vec<DrawHorse> {
    let across = Vec2::new(-view_dir.y, view_dir.x).normalize_or(Vec2::X);
    let yaw = crate::app::metro_flags::yaw_facing(across);
    HorseCoat::all()
        .iter()
        .enumerate()
        .map(|(i, coat)| {
            let offset = (i as f32 - 1.5) * COAT_SPACING_M;
            let p = anchor + across * offset;
            DrawHorse {
                key: 0,
                model: coat.model_name(),
                position: glam::Vec3::new(p.x, ground(p.x, p.y), p.y),
                yaw,
                clip: "idle".to_string(),
                clock: 0.0,
                phase: phase_of(i as u64 + 1),
            }
        })
        .collect()
}
