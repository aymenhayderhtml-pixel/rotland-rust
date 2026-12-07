//! Ground normals for scatter placement.

use glam::Vec3;

use crate::generator::WorldGenerator;

use super::placement::ScatterPlacer;

impl ScatterPlacer {
    pub fn ground_normal(generator: &WorldGenerator, x: f32, z: f32) -> Vec3 {
        Self::normal_from(|px, pz| generator.height(px, pz), x, z)
    }

    /// Same as `ground_normal` but without the POI cabin pads (used by POI placement).
    pub fn ground_normal_unpadded(generator: &WorldGenerator, x: f32, z: f32) -> Vec3 {
        Self::normal_from(|px, pz| generator.height_unpadded(px, pz), x, z)
    }

    fn normal_from(height: impl Fn(f32, f32) -> f32, x: f32, z: f32) -> Vec3 {
        let dhdx = (height(x + Self::SLOPE_STEP, z) - height(x - Self::SLOPE_STEP, z))
            / (2.0 * Self::SLOPE_STEP);
        let dhdz = (height(x, z + Self::SLOPE_STEP) - height(x, z - Self::SLOPE_STEP))
            / (2.0 * Self::SLOPE_STEP);
        Vec3::new(-dhdx, 1.0, -dhdz).normalize()
    }
}
