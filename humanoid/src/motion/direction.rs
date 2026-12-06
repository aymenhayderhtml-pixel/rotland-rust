use super::*;

/// Normalized 4-way movement weights in body-local space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DirectionWeights {
    pub forward: f32,
    pub back: f32,
    pub left: f32,
    pub right: f32,
}

/// Converts a body-local movement vector (`x` = right, `y` = forward) to 4-way weights summing to 1.
pub fn direction_weights(local_move: Vec2) -> DirectionWeights {
    if !local_move.is_finite() {
        return DirectionWeights::default();
    }
    let forward = local_move.y.max(0.0);
    let back = (-local_move.y).max(0.0);
    let right = local_move.x.max(0.0);
    let left = (-local_move.x).max(0.0);
    let sum = forward + back + left + right;
    if sum <= DIR_EPSILON {
        return DirectionWeights::default();
    }
    let inv = 1.0 / sum;
    DirectionWeights {
        forward: forward * inv,
        back: back * inv,
        left: left * inv,
        right: right * inv,
    }
}

/// Converts world velocity to body-local velocity (`x` = right, `y` = forward).
///
/// Uses Godot yaw convention: forward = `(-sin yaw, 0, -cos yaw)`, right = `(cos yaw, 0, -sin yaw)`.
pub fn local_velocity(velocity: Vec3, yaw: f32) -> Vec2 {
    if !velocity.is_finite() || !yaw.is_finite() {
        return Vec2::ZERO;
    }
    let (s, c) = yaw.sin_cos();
    let right = velocity.x * c - velocity.z * s;
    let forward = -velocity.x * s - velocity.z * c;
    Vec2::new(right, forward)
}

pub(super) fn exp_alpha(rate: f32, dt: f32) -> f32 {
    if rate <= 0.0 || dt <= 0.0 {
        return 0.0;
    }
    1.0 - (-rate * dt).exp()
}

pub(super) fn wrap_angle(angle: f32) -> f32 {
    if !angle.is_finite() {
        return 0.0;
    }
    (angle + PI).rem_euclid(TAU) - PI
}
