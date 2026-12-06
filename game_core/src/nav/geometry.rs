//! Geometry inputs collected from terrain heightfields, water zones, and physics colliders.

use glam::Vec3;
use rerecast::{AreaType, TriMesh};

/// Accumulates terrain and collider triangles for rasterizing one navmesh tile.
#[derive(Clone, Debug, Default)]
pub struct NavInputMesh {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// True if triangle is eligible for slope walkability check; false forces `NOT_WALKABLE`.
    pub walkable_candidate: Vec<bool>,
}

impl NavInputMesh {
    /// Appends an already world-transformed triangle mesh.
    pub fn push_mesh(&mut self, vertices: &[[f32; 3]], triangles: &[[u32; 3]], walkable_candidate: bool) {
        if vertices.is_empty() || triangles.is_empty() {
            return;
        }
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(vertices);
        for &[a, b, c] in triangles {
            self.triangles.push([base + a, base + b, base + c]);
            self.walkable_candidate.push(walkable_candidate);
        }
    }

    /// Samples a regular terrain grid over `[min_xz..max_xz]`, marking submerged triangles unwalkable
    /// and optionally skipping triangles inside cutouts such as subway stairs (`hole_fn`).
    pub fn push_terrain_grid(
        &mut self,
        min_xz: [f32; 2],
        max_xz: [f32; 2],
        step_m: f32,
        height_fn: &dyn Fn(f32, f32) -> f32,
        water_fn: &dyn Fn(f32, f32) -> bool,
        hole_fn: Option<&dyn Fn(f32, f32) -> bool>,
    ) {
        let step = step_m.max(0.25);
        let nx = ((max_xz[0] - min_xz[0]) / step).ceil().max(1.0) as usize;
        let nz = ((max_xz[1] - min_xz[1]) / step).ceil().max(1.0) as usize;
        let cols = nx + 1;
        let base = self.vertices.len() as u32;
        let mut wet = Vec::with_capacity(cols * (nz + 1));

        for iz in 0..=nz {
            let z = min_xz[1] + (iz as f32 / nz as f32) * (max_xz[1] - min_xz[1]);
            for ix in 0..cols {
                let x = min_xz[0] + (ix as f32 / nx as f32) * (max_xz[0] - min_xz[0]);
                let y = height_fn(x, z);
                self.vertices.push([x, y, z]);
                wet.push(water_fn(x, z));
            }
        }

        for iz in 0..nz {
            for ix in 0..nx {
                let a = iz * cols + ix;
                let b = a + 1;
                let c = a + cols;
                let d = c + 1;
                self.push_terrain_tri(base, a, c, b, &wet, hole_fn);
                self.push_terrain_tri(base, b, c, d, &wet, hole_fn);
            }
        }
    }

    fn push_terrain_tri(
        &mut self,
        base: u32,
        i0: usize,
        i1: usize,
        i2: usize,
        wet: &[bool],
        hole_fn: Option<&dyn Fn(f32, f32) -> bool>,
    ) {
        let v0 = self.vertices[base as usize + i0];
        let v1 = self.vertices[base as usize + i1];
        let v2 = self.vertices[base as usize + i2];
        // new: DECISIONS 2026-12-06 (three-vertex average for triangle centroid)
        let cx = (v0[0] + v1[0] + v2[0]) / 3.0;
        let cz = (v0[2] + v1[2] + v2[2]) / 3.0;
        if let Some(hole) = hole_fn && hole(cx, cz) {
            return;
        }
        let is_wet = wet[i0] || wet[i1] || wet[i2];
        self.triangles.push([base + i0 as u32, base + i1 as u32, base + i2 as u32]);
        self.walkable_candidate.push(!is_wet);
    }

    /// Converts accumulated geometry into a `rerecast::TriMesh`, keeping non-candidates unwalkable
    /// and filtering candidates by `walkable_slope_rad`.
    pub fn to_rerecast_trimesh(&self, walkable_slope_rad: f32) -> TriMesh {
        let threshold_cos = walkable_slope_rad.cos();
        let mut area_types = vec![AreaType::NOT_WALKABLE; self.triangles.len()];

        for (i, &[a, b, c]) in self.triangles.iter().enumerate() {
            if !self.walkable_candidate[i] {
                continue;
            }
            let v0 = Vec3::from_array(self.vertices[a as usize]);
            let v1 = Vec3::from_array(self.vertices[b as usize]);
            let v2 = Vec3::from_array(self.vertices[c as usize]);
            let normal = (v1 - v0).cross(v2 - v0).normalize_or_zero();
            if normal.y > threshold_cos {
                area_types[i] = AreaType::DEFAULT_WALKABLE;
            }
        }

        TriMesh {
            vertices: self.vertices.iter().copied().map(Into::into).collect(),
            indices: self.triangles.iter().copied().map(Into::into).collect(),
            area_types,
        }
    }
}
