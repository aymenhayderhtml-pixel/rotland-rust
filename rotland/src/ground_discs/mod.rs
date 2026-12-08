//! Flat coloured discs on the ground (R88): puddles and footprints. One shared disc mesh per colour,
//! one instanced batch per frame, drawn like the bullet holes.

use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use glam::Vec3;
use pack::PackVertex;

use crate::blood_marks::{splat_matrix, BloodSplatInstance};

const DISC_SIDES: usize = 8; // new: DECISIONS 2026-12-06 (R88 ground disc, 8 sides like the holes)

/// One disc to draw: centre on the ground, radius in metres, and the lift above the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroundDisc {
    pub pos: Vec3,
    pub radius: f32,
}

/// A disc mesh in one colour, built on first use.
pub struct GroundDiscs {
    color: [u8; 4],
    label: &'static str,
    mesh: Option<GpuMesh>,
}

impl GroundDiscs {
    /// A renderer for discs of this colour.
    pub fn new(label: &'static str, color: [u8; 4]) -> Self {
        Self { color, label, mesh: None }
    }

    /// One batch for `discs`, lifted by `lift_m`, or None when there are none.
    pub fn batch<'a>(
        &'a mut self,
        device: &wgpu::Device,
        discs: impl Iterator<Item = GroundDisc>,
        lift_m: f32,
    ) -> Option<SkinnedBatch<'a>> {
        let instances: Vec<SkinInstance> = discs
            .map(|d| {
                let inst = BloodSplatInstance { pos: d.pos, normal: Vec3::Y, yaw: 0.0, radius: d.radius };
                SkinInstance::new(splat_matrix(&inst, lift_m), 0)
            })
            .collect();
        if instances.is_empty() {
            return None;
        }
        let (label, color) = (self.label, self.color);
        let mesh = self.mesh.get_or_insert_with(|| GpuMesh::new(device, label, &disc_vertices(color)));
        Some(SkinnedBatch { lod: 0, mesh, instances })
    }
}

/// A flat disc on the XZ plane, counter-clockwise seen from +Y (a triangle fan of `DISC_SIDES`).
pub fn disc_vertices(color: [u8; 4]) -> Vec<PackVertex> {
    let normal = [0.0, 1.0, 0.0];
    let mut v = Vec::with_capacity(DISC_SIDES * 3);
    for i in 0..DISC_SIDES {
        let a0 = -std::f32::consts::TAU * i as f32 / DISC_SIDES as f32;
        let a1 = -std::f32::consts::TAU * (i + 1) as f32 / DISC_SIDES as f32;
        v.push(PackVertex { position: [0.0, 0.0, 0.0], normal, color, ..PackVertex::ZERO });
        v.push(PackVertex { position: [a0.cos(), 0.0, a0.sin()], normal, color, ..PackVertex::ZERO });
        v.push(PackVertex { position: [a1.cos(), 0.0, a1.sin()], normal, color, ..PackVertex::ZERO });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disc_is_flat_and_counter_clockwise() {
        let verts = disc_vertices([30, 40, 50, 255]);
        assert_eq!(verts.len(), DISC_SIDES * 3);
        for tri in verts.chunks(3) {
            let p0 = Vec3::from(tri[0].position);
            let p1 = Vec3::from(tri[1].position);
            let p2 = Vec3::from(tri[2].position);
            assert!((p1 - p0).cross(p2 - p0).y > 0.0);
            assert!(tri.iter().all(|x| x.position[1] == 0.0 && x.color == [30, 40, 50, 255]));
        }
    }
}
