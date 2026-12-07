//! 2D oriented-box overlap helper for rooftop planks.

use super::*;

/// Separating-axis test between a 2D OBB `(c1, h1, yaw1)` and a square `(c2, h2, yaw2)`.
pub(crate) fn obb_overlaps_square(
    c1: Vec2,
    h1: Vec2,
    yaw1: f32,
    c2: Vec2,
    h2: f32,
    yaw2: f32,
) -> bool {
    let (s1, c1_r) = yaw1.sin_cos();
    let u1 = Vec2::new(c1_r, -s1);
    let v1 = Vec2::new(s1, c1_r);
    let (s2, c2_r) = yaw2.sin_cos();
    let u2 = Vec2::new(c2_r, -s2);
    let v2 = Vec2::new(s2, c2_r);
    let d = c2 - c1;

    for axis in [u1, v1, u2, v2] {
        let r1 = h1.x * u1.dot(axis).abs() + h1.y * v1.dot(axis).abs();
        let r2 = h2 * u2.dot(axis).abs() + h2 * v2.dot(axis).abs();
        if d.dot(axis).abs() >= r1 + r2 {
            return false;
        }
    }
    true
}
