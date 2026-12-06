use super::*;

/// One horizontal rectangular water surface patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterPatch {
    /// Minimum horizontal coordinates (x, z).
    pub min: Vec2,
    /// Maximum horizontal coordinates (x, z).
    pub max: Vec2,
    /// Vertical surface level (y).
    pub level: f32,
}

impl WaterPatch {
    pub fn new(min: Vec2, max: Vec2, level: f32) -> Self {
        Self { min, max, level }
    }
}

/// Visual and wave parameters for the water surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterStyle {
    /// Shallow water color in sRGB [r, g, b, alpha].
    pub shallow_color: [f32; 4],
    /// Deep water color in sRGB [r, g, b, alpha].
    pub deep_color: [f32; 4],
    /// Maximum wave displacement in meters (amplitude <= 0.08 m).
    pub wave_amplitude: f32,
    /// Wave spatial frequency.
    pub wave_frequency: f32,
    /// Wave animation speed.
    pub wave_speed: f32,
    /// Specular highlight multiplier.
    pub specular_strength: f32,
    /// Specular power (shininess).
    pub specular_power: f32,
    /// Fresnel power for view-dependent color transition.
    pub fresnel_power: f32,
}

impl Default for WaterStyle {
    fn default() -> Self {
        Self {
            shallow_color: [0.15, 0.45, 0.50, 0.75],
            deep_color: [0.05, 0.20, 0.35, 0.90],
            wave_amplitude: 0.05,
            wave_frequency: 0.5,
            wave_speed: 1.2,
            specular_strength: 0.8,
            specular_power: 32.0,
            fresnel_power: 3.0,
        }
    }
}

/// Per-vertex data for water surfaces (`position` + horizontal `flow` direction).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct WaterVertex {
    pub position: [f32; 3],
    pub flow: [f32; 2],
}

impl WaterVertex {
    pub fn still(pos: Vec3) -> Self {
        Self {
            position: pos.to_array(),
            flow: [0.0, 0.0],
        }
    }

    pub fn with_flow(pos: Vec3, flow: Vec2) -> Self {
        Self {
            position: pos.to_array(),
            flow: flow.to_array(),
        }
    }
}

/// Builds a non-indexed triangle list for a 4 m cell grid over the patch.
pub fn build_water_grid(patch: &WaterPatch) -> Vec<Vec3> {
    const CELL_SIZE: f32 = 4.0;
    let min_x = patch.min.x.min(patch.max.x);
    let max_x = patch.min.x.max(patch.max.x);
    let min_z = patch.min.y.min(patch.max.y);
    let max_z = patch.min.y.max(patch.max.y);
    let width = (max_x - min_x).max(CELL_SIZE);
    let height = (max_z - min_z).max(CELL_SIZE);
    let nx = ((width / CELL_SIZE).round() as u32).max(1);
    let nz = ((height / CELL_SIZE).round() as u32).max(1);
    let dx = (max_x - min_x) / nx as f32;
    let dz = (max_z - min_z) / nz as f32;

    let mut vertices = Vec::with_capacity((nx * nz * 6) as usize);
    let y = patch.level;
    for iz in 0..nz {
        let z0 = min_z + iz as f32 * dz;
        let z1 = if iz + 1 == nz { max_z } else { min_z + (iz + 1) as f32 * dz };
        for ix in 0..nx {
            let x0 = min_x + ix as f32 * dx;
            let x1 = if ix + 1 == nx { max_x } else { min_x + (ix + 1) as f32 * dx };

            let v0 = Vec3::new(x0, y, z0);
            let v1 = Vec3::new(x0, y, z1);
            let v2 = Vec3::new(x1, y, z1);
            let v3 = Vec3::new(x1, y, z0);

            // Triangle 1: CCW viewed from +Y
            vertices.push(v0);
            vertices.push(v1);
            vertices.push(v2);

            // Triangle 2: CCW viewed from +Y
            vertices.push(v0);
            vertices.push(v2);
            vertices.push(v3);
        }
    }
    vertices
}

/// Returns true if the water patch intersects the camera frustum.
pub fn water_patch_visible(frustum: &Frustum, patch: &WaterPatch, wave_amplitude: f32) -> bool {
    let margin = wave_amplitude.max(0.1);
    let min_x = patch.min.x.min(patch.max.x);
    let max_x = patch.min.x.max(patch.max.x);
    let min_z = patch.min.y.min(patch.max.y);
    let max_z = patch.min.y.max(patch.max.y);
    let aabb_min = Vec3::new(min_x, patch.level - margin, min_z);
    let aabb_max = Vec3::new(max_x, patch.level + margin, max_z);
    frustum.intersects_aabb(aabb_min, aabb_max)
}
