use glam::Vec2;

/// Linear interpolation between `from` and `to` by `weight`.
/// Matches Godot's `Mathf.Lerp`.
#[inline]
pub fn lerp(from: f32, to: f32, weight: f32) -> f32 {
    from + (to - from) * weight
}

/// Hermite interpolation between `from` and `to`.
/// Matches Godot's `Mathf.SmoothStep` behavior, including when `from > to`.
#[inline]
pub fn smooth_step(from: f32, to: f32, s: f32) -> f32 {
    if (from - to).abs() <= f32::EPSILON {
        return if from <= to {
            if s <= from {
                0.0
            } else {
                1.0
            }
        } else if s <= to {
            1.0
        } else {
            0.0
        };
    }
    let t = ((s - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Godot yaw angle in radians whose horizontal forward vector faces `dir` (x, z).
///
/// Inverse of `yaw_forward_xz`: `(-dir.x).atan2(-dir.y)`.
#[inline]
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// Flat XZ forward unit vector for a given Godot yaw angle in radians.
///
/// Under Godot coordinates (`forward = (-sin yaw, 0, -cos yaw)`):
/// - yaw 0 faces `-Z`: `(0, -1)`
/// - yaw `-PI/2` faces `+X`: `(1, 0)`
#[inline]
pub fn yaw_forward_xz(yaw: f32) -> Vec2 {
    let (sy, cy) = yaw.sin_cos();
    Vec2::new(-sy, -cy)
}

/// Godot yaw in radians that turns model `+X` onto `dir` in world XZ.
#[inline]
pub fn yaw_for_x(dir: Vec2) -> f32 {
    (-dir.y).atan2(dir.x)
}

/// Right-hand perpendicular vector on the XZ plane (`Vec2.y` is world Z).
#[inline]
pub fn right_of(d: Vec2) -> Vec2 {
    Vec2::new(-d.y, d.x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{FRAC_PI_2, PI};

    #[test]
    fn smooth_step_matches_endpoints_and_midpoint() {
        assert_eq!(smooth_step(0.0, 1.0, 0.0), 0.0);
        assert_eq!(smooth_step(0.0, 1.0, 1.0), 1.0);
        assert!((smooth_step(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((smooth_step(2.0, 6.0, 2.0) - 0.0).abs() < 1e-6);
        assert!((smooth_step(2.0, 6.0, 6.0) - 1.0).abs() < 1e-6);
        assert!((smooth_step(2.0, 6.0, 4.0) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn lerp_matches_endpoints_and_midpoint() {
        assert_eq!(lerp(10.0, 20.0, 0.0), 10.0);
        assert_eq!(lerp(10.0, 20.0, 1.0), 20.0);
        assert!((lerp(10.0, 20.0, 0.5) - 15.0).abs() < 1e-6);
    }

    #[test]
    fn yaw_facing_cardinals() {
        assert!(yaw_facing(Vec2::new(0.0, -1.0)).abs() < 1e-6);
        assert!((yaw_facing(Vec2::X) + FRAC_PI_2).abs() < 1e-6);
        assert!((yaw_facing(Vec2::NEG_X) - FRAC_PI_2).abs() < 1e-6);
        assert!((yaw_facing(Vec2::Y).abs() - PI).abs() < 1e-6);
    }

    #[test]
    fn yaw_forward_xz_matches_godot_cardinals() {
        let f_fwd = yaw_forward_xz(0.0);
        assert!((f_fwd - Vec2::new(0.0, -1.0)).length() < 1e-6);
        let f_east = yaw_forward_xz(-FRAC_PI_2);
        assert!((f_east - Vec2::X).length() < 1e-6);
        let f_west = yaw_forward_xz(FRAC_PI_2);
        assert!((f_west - Vec2::NEG_X).length() < 1e-6);
        let f_back = yaw_forward_xz(PI);
        assert!((f_back - Vec2::Y).length() < 1e-6);
    }

    #[test]
    fn yaw_for_x_turns_plus_x_onto_dir() {
        assert!(yaw_for_x(Vec2::X).abs() < 1e-6);
        assert!((yaw_for_x(Vec2::NEG_Y) - FRAC_PI_2).abs() < 1e-6);
        assert!((yaw_for_x(Vec2::Y) + FRAC_PI_2).abs() < 1e-6);
        assert!((yaw_for_x(Vec2::NEG_X).abs() - PI).abs() < 1e-6);
    }

    #[test]
    fn right_of_is_perpendicular_and_unit() {
        for (dir, want) in [
            (Vec2::NEG_Y, Vec2::X),
            (Vec2::X, Vec2::Y),
            (Vec2::Y, Vec2::NEG_X),
            (Vec2::NEG_X, Vec2::NEG_Y),
        ] {
            let r = right_of(dir);
            assert!((r - want).length() < 1e-6);
            assert!((r.length() - 1.0).abs() < 1e-6);
            assert!(dir.dot(r).abs() < 1e-6);
        }
    }
}
