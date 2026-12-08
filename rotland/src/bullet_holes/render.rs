//! Drawing for bullet holes (R85): one dark disc mesh, one instanced batch per frame.

use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use game::marks::BulletHole;
use pack::PackVertex;

use crate::blood_marks::{splat_matrix, BloodSplatInstance};

const HOLE_COLOR: [u8; 4] = [20, 18, 16, 255]; // new: DECISIONS 2026-12-06 (R85 bullet hole, near black)
const DISC_SIDES: usize = 8; // new: DECISIONS 2026-12-06 (R85 hole disc, 8 sides)

/// Owns the shared hole disc mesh.
pub struct HoleRenderer {
    mesh: Option<GpuMesh>,
}

impl HoleRenderer {
    pub fn new() -> Self {
        Self { mesh: None }
    }

    /// One batch of instances for the visible holes (scaled by their fade), or None when empty.
    pub fn build_batch<'a>(
        &'a mut self,
        device: &wgpu::Device,
        holes: impl Iterator<Item = (BulletHole, f32)>,
        lift_m: f32,
        radius_m: f32,
    ) -> Option<SkinnedBatch<'a>> {
        let instances: Vec<SkinInstance> = holes
            .map(|(h, scale)| {
                let inst = BloodSplatInstance { pos: h.pos, normal: h.normal, yaw: 0.0, radius: radius_m * scale };
                SkinInstance::new(splat_matrix(&inst, lift_m), 0)
            })
            .collect();
        if instances.is_empty() {
            return None;
        }
        let mesh = self.mesh.get_or_insert_with(|| GpuMesh::new(device, "bullet_hole", &disc_vertices()));
        Some(SkinnedBatch { lod: 0, mesh, instances })
    }
}

impl Default for HoleRenderer {
    fn default() -> Self {
        Self::new()
    }
}

/// A flat dark disc on the XZ plane, counter-clockwise seen from +Y (triangle fan of `DISC_SIDES`).
pub fn disc_vertices() -> Vec<PackVertex> {
    let normal = [0.0, 1.0, 0.0];
    let mut v = Vec::with_capacity(DISC_SIDES * 3);
    for i in 0..DISC_SIDES {
        let a0 = -std::f32::consts::TAU * i as f32 / DISC_SIDES as f32;
        let a1 = -std::f32::consts::TAU * (i + 1) as f32 / DISC_SIDES as f32;
        v.push(PackVertex { position: [0.0, 0.0, 0.0], normal, color: HOLE_COLOR, ..PackVertex::ZERO });
        v.push(PackVertex { position: [a0.cos(), 0.0, a0.sin()], normal, color: HOLE_COLOR, ..PackVertex::ZERO });
        v.push(PackVertex { position: [a1.cos(), 0.0, a1.sin()], normal, color: HOLE_COLOR, ..PackVertex::ZERO });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    #[test]
    fn disc_is_flat_dark_and_counter_clockwise() {
        let verts = disc_vertices();
        assert_eq!(verts.len(), DISC_SIDES * 3);
        for tri in verts.chunks(3) {
            let p0 = Vec3::from(tri[0].position);
            let p1 = Vec3::from(tri[1].position);
            let p2 = Vec3::from(tri[2].position);
            assert!((p1 - p0).cross(p2 - p0).y > 0.0);
            assert!(tri.iter().all(|x| x.position[1] == 0.0 && x.color[0] < 40));
        }
    }
}
