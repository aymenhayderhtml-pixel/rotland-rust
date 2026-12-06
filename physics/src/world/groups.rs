use super::*;

/// Collision groups for static world geometry (ground and static props).
/// Static-vs-static pairs are disabled so Rapier never tests them during broad/narrow phase.
pub(super) fn world_collision_groups() -> InteractionGroups {
    InteractionGroups::none()
        .with_memberships(GROUP_WORLD)
        .with_filter(GROUP_CHARACTER)
}

pub(super) fn world_pose(position: Vec3, yaw: f32) -> Pose {
    let translation = Vector::new(position.x, position.y, position.z);
    let rotation = Rotation::from_scaled_axis(Vector::Y * yaw);
    Pose::from_parts(translation, rotation)
}

pub(super) fn push_convex_parts(
    parts: &mut Vec<(Pose, SharedShape)>,
    colliders: &[Vec<[f32; 3]>],
    pose: Pose,
    scale: f32,
) {
    for points in colliders {
        if points.len() < 4 {
            continue;
        }
        let scaled: Vec<Vector> = points
            .iter()
            .map(|p| Vector::new(p[0] * scale, p[1] * scale, p[2] * scale))
            .collect();
        if let Some(shape) = SharedShape::convex_hull(&scaled) {
            parts.push((pose, shape));
        }
    }
}
