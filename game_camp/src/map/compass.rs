//! Pure compass mathematics: bearings, relative angles, marker strip positioning,
//! and cardinal/ordinal direction naming.
//!
//! Port of Godot C# scripts/UI/CompassMath.cs.
//! Delegates shared calculations to [`game_core::hud_math`].

use glam::Vec3;

pub use game_core::hud_math::{
    HALF_VIEW_DEG, bearing_to_view_deg, direction_name, marker_x,
};

/// Angle from the view direction to a target, on the flat ground. Positive is to the right.
// Godot: CompassMath.cs RelativeAngleDeg
pub fn relative_angle_deg(from: Vec3, target: Vec3, yaw_rad: f32) -> f32 {
    game_core::hud_math::relative_angle_deg(from.x, from.z, target.x, target.z, yaw_rad)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_4;

    #[test]
    fn relative_angle_deg_matches_hud_math() {
        let from = Vec3::new(12.5, 4.0, -7.25);
        let targets = [
            Vec3::new(12.5, 0.0, -20.0),
            Vec3::new(25.0, 10.0, -7.25),
            Vec3::new(-3.0, -2.0, 9.0),
            Vec3::new(19.0, 1.0, -14.0),
        ];
        for yaw in [0.0, FRAC_PI_4, -FRAC_PI_4, 2.1] {
            for target in targets {
                let got = relative_angle_deg(from, target, yaw);
                let expected = game_core::hud_math::relative_angle_deg(
                    from.x, from.z, target.x, target.z, yaw,
                );
                assert!((got - expected).abs() < 1e-6);
            }
        }
    }
}
