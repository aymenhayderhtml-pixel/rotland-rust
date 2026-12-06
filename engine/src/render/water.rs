//! Water surface rendering: grid generation, wave animation, view-dependent color, and culling.

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3, Vec4};
use wgpu::util::DeviceExt;

use super::camera::Camera;
use super::frustum::Frustum;
use super::lit::{srgb_to_linear, Lighting};
use crate::gpu::{Gpu, DEPTH_FORMAT};
use crate::target::{FrameTarget, SCENE_FORMAT};

mod cache;
mod depth_copy;
mod patch;
mod renderer;
mod uniforms;

pub use patch::{build_water_grid, water_patch_visible, WaterPatch, WaterStyle, WaterVertex};
pub use renderer::WaterRenderer;
use cache::{CachedMesh, DepthCopy, PatchKey};
use uniforms::{VERTEX_LAYOUT, WaterUniforms};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_grid_vertex_count_and_bounds() {
        let patch = WaterPatch::new(Vec2::new(10.0, 20.0), Vec2::new(210.0, 220.0), 5.0);
        let vertices = build_water_grid(&patch);
        // 200m / 4m = 50 cells across X, 50 across Z.
        // 50 * 50 = 2500 quads * 6 vertices = 15000 vertices.
        assert_eq!(vertices.len(), 50 * 50 * 6);
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_z = f32::MAX;
        let mut max_z = f32::MIN;
        for v in &vertices {
            assert_eq!(v.y, 5.0);
            min_x = min_x.min(v.x);
            max_x = max_x.max(v.x);
            min_z = min_z.min(v.z);
            max_z = max_z.max(v.z);
        }
        assert!((min_x - 10.0).abs() < 1e-4);
        assert!((max_x - 210.0).abs() < 1e-4);
        assert!((min_z - 20.0).abs() < 1e-4);
        assert!((max_z - 220.0).abs() < 1e-4);
    }

    #[test]
    fn water_culling_skips_patch_behind_camera() {
        let cam = Camera { position: Vec3::ZERO, ..Default::default() };
        let frustum = Frustum::from_view_proj(&cam.view_proj(16.0 / 9.0));
        // In front of camera (forward is -Z in default view):
        let in_front = WaterPatch::new(Vec2::new(-10.0, -50.0), Vec2::new(10.0, -10.0), 0.0);
        assert!(water_patch_visible(&frustum, &in_front, 0.05));

        // Behind camera (+Z):
        let behind = WaterPatch::new(Vec2::new(-10.0, 10.0), Vec2::new(10.0, 50.0), 0.0);
        assert!(!water_patch_visible(&frustum, &behind, 0.05));
    }

    #[test]
    fn water_style_default_in_range() {
        let s = WaterStyle::default();
        assert!(s.wave_amplitude > 0.0 && s.wave_amplitude <= 0.08, "amplitude must be <= 0.08 m");
        assert!(s.wave_frequency > 0.0);
        assert!(s.wave_speed > 0.0);
        assert!(s.specular_strength >= 0.0 && s.specular_strength <= 10.0);
        assert!(s.specular_power >= 1.0);
        assert!(s.fresnel_power >= 0.5);
        for c in s.shallow_color {
            assert!((0.0..=1.0).contains(&c));
        }
        for c in s.deep_color {
            assert!((0.0..=1.0).contains(&c));
        }
    }

    #[test]
    fn water_vertex_stores_position_and_flow() {
        let still = WaterVertex::still(Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(still.position, [1.0, 2.0, 3.0]);
        assert_eq!(still.flow, [0.0, 0.0]);

        let river = WaterVertex::with_flow(Vec3::new(4.0, 5.0, 6.0), Vec2::new(0.6, -0.8));
        assert_eq!(river.position, [4.0, 5.0, 6.0]);
        assert_eq!(river.flow, [0.6, -0.8]);
    }
}
