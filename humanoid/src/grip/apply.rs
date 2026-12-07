//! In-place finger and thumb rotation helpers.

use glam::{Quat, Vec3};

use super::{CURL_EPSILON, THUMB_OPPOSE_RATIO};

pub(super) fn apply_fingers(local: &mut [(Vec3, Quat, Vec3)], j1: Option<usize>, j2: Option<usize>, angle_z: f32) {
    if angle_z.abs() <= CURL_EPSILON {
        return;
    }
    let rot = Quat::from_rotation_z(angle_z);
    for idx in [j1, j2].into_iter().flatten() {
        if let Some(t) = local.get_mut(idx) {
            t.1 = (t.1 * rot).normalize();
        }
    }
}

pub(super) fn apply_thumb(local: &mut [(Vec3, Quat, Vec3)], j1: Option<usize>, j2: Option<usize>, angle_z: f32, side_sign: f32) {
    if angle_z.abs() <= CURL_EPSILON {
        return;
    }
    let oppose_x = -angle_z.abs() * THUMB_OPPOSE_RATIO * side_sign;
    let rot = Quat::from_rotation_z(angle_z) * Quat::from_rotation_x(oppose_x);
    for idx in [j1, j2].into_iter().flatten() {
        if let Some(t) = local.get_mut(idx) {
            t.1 = (t.1 * rot).normalize();
        }
    }
}
