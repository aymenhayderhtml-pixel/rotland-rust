//! Low-poly dark-red ground blood splat mesh and single-batch renderer.

use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use glam::{Mat4, Quat, Vec3};
use pack::PackVertex;

const CENTER_COLOR: [u8; 4] = [96, 10, 10, 255]; // new: DECISIONS 2026-12-03
const OUTER_COLOR: [u8; 4] = [72, 8, 8, 255]; // new: DECISIONS 2026-12-03
const LOBE_RADII: [f32; 10] = [1.0, 0.52, 0.92, 0.56, 0.98, 0.54, 0.88, 0.58, 0.95, 0.52]; // new: DECISIONS 2026-12-03
const MIN_VISIBLE_SCALE: f32 = 0.01; // new: DECISIONS 2026-12-03

/// World-space placement for a single pooled ground blood splat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloodSplatInstance {
    pub pos: Vec3,
    pub normal: Vec3,
    pub yaw: f32,
    pub radius: f32,
}

/// Owns the shared blood splat GPU mesh and builds one instanced batch per frame.
pub struct BloodSplatRenderer {
    mesh: Option<GpuMesh>,
}

impl Default for BloodSplatRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl BloodSplatRenderer {
    pub fn new() -> Self {
        Self { mesh: None }
    }

    /// Builds the shared low-poly blood splat GPU mesh once lazily.
    pub fn init(&mut self, device: &wgpu::Device) {
        if self.mesh.is_none() {
            let verts = build_splat_vertices();
            self.mesh = Some(GpuMesh::new(device, "blood_splat", &verts));
        }
    }

    /// Emits a single instanced `SkinnedBatch` for all active blood splats, or `None` when empty.
    pub fn build_batch<'a>(
        &'a mut self,
        device: &wgpu::Device,
        splats: &[BloodSplatInstance],
        y_offset: f32,
    ) -> Option<SkinnedBatch<'a>> {
        if splats.is_empty() {
            return None;
        }
        self.init(device);
        let mesh = self.mesh.as_ref()?;
        let instances = splats
            .iter()
            .map(|s| SkinInstance::new(splat_matrix(s, y_offset), 0))
            .collect();
        Some(SkinnedBatch { lod: 0, mesh, instances })
    }
}

/// Converts active pooled blood marks into renderable instances, skipping nearly faded marks.
pub fn fill_splat_instances(
    marks: &[game::BloodMark],
    fade_sec: f32,
    out: &mut Vec<BloodSplatInstance>,
) {
    out.clear();
    for m in marks {
        let scale = game::BloodPool::scale_factor(m, fade_sec);
        if scale <= MIN_VISIBLE_SCALE {
            continue;
        }
        out.push(BloodSplatInstance {
            pos: m.pos,
            normal: m.normal,
            yaw: m.yaw,
            radius: m.radius * scale,
        });
    }
}

/// Builds a flat irregular 10-lobe dark-red splat on the XZ plane (30 vertices, CCW +Y).
pub(crate) fn build_splat_vertices() -> Vec<PackVertex> {
    let lobes = LOBE_RADII.len();
    let mut verts = Vec::with_capacity(lobes * 3);
    let normal = [0.0, 1.0, 0.0];
    let center = [0.0, 0.0, 0.0];
    for (i, &r0) in LOBE_RADII.iter().enumerate() {
        let next = (i + 1) % lobes;
        let a0 = -std::f32::consts::TAU * i as f32 / lobes as f32;
        let a1 = -std::f32::consts::TAU * next as f32 / lobes as f32;
        let r1 = LOBE_RADII[next];
        let p1 = [a0.cos() * r0, 0.0, a0.sin() * r0];
        let p2 = [a1.cos() * r1, 0.0, a1.sin() * r1];
        verts.push(PackVertex { position: center, normal, color: CENTER_COLOR, ..PackVertex::ZERO });
        verts.push(PackVertex { position: p1, normal, color: OUTER_COLOR, ..PackVertex::ZERO });
        verts.push(PackVertex { position: p2, normal, color: OUTER_COLOR, ..PackVertex::ZERO });
    }
    verts
}

/// Computes the world transform placing a blood splat above a sloped surface.
pub(crate) fn splat_matrix(inst: &BloodSplatInstance, y_offset: f32) -> Mat4 {
    let n = if inst.normal.length_squared() > 1e-4 {
        inst.normal.normalize()
    } else {
        Vec3::Y
    };
    let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(inst.yaw);
    Mat4::from_translation(inst.pos + n * y_offset)
        * Mat4::from_quat(rot)
        * Mat4::from_scale(Vec3::new(inst.radius, 1.0, inst.radius))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blood_splat_mesh_is_flat_dark_red_ccw_and_non_glowing() {
        let verts = build_splat_vertices();
        assert_eq!(verts.len(), 30);
        for v in &verts {
            assert_eq!(v.normal, [0.0, 1.0, 0.0]);
            assert_eq!(v.position[1], 0.0);
            assert_eq!(v.color[3], 255);
            assert!(v.color[0] > 0 && v.color[0] <= 120);
            assert!(v.color[0] > v.color[1] && v.color[0] > v.color[2]);
        }
        let (tris, rest) = verts.as_chunks::<3>();
        assert!(rest.is_empty());
        for tri in tris {
            let p0 = Vec3::from(tri[0].position);
            let p1 = Vec3::from(tri[1].position);
            let p2 = Vec3::from(tri[2].position);
            assert!((p1 - p0).cross(p2 - p0).y > 0.0);
        }
    }

    #[test]
    fn blood_splat_matrix_places_above_sloped_surface() {
        let _sig: for<'a> fn(
            &'a mut BloodSplatRenderer,
            &wgpu::Device,
            &[BloodSplatInstance],
            f32,
        ) -> Option<SkinnedBatch<'a>> = BloodSplatRenderer::build_batch;

        let normal = Vec3::new(0.3, 0.9, -0.2).normalize();
        let pos = Vec3::new(12.0, 4.0, -7.5);
        let y_offset = 0.025;
        let radius = 0.62;
        let inst = BloodSplatInstance { pos, normal, yaw: 1.1, radius };

        let mat = splat_matrix(&inst, y_offset);
        let origin = mat.transform_point3(Vec3::ZERO);
        assert!((origin - (pos + normal * y_offset)).length() < 1e-5);

        let local_x = mat.transform_vector3(Vec3::X);
        let local_z = mat.transform_vector3(Vec3::Z);
        assert!((local_x.length() - radius).abs() < 1e-5);
        assert!((local_z.length() - radius).abs() < 1e-5);
        assert!(local_x.dot(normal).abs() < 1e-5);
        assert!(local_z.dot(normal).abs() < 1e-5);

        let fallback = splat_matrix(
            &BloodSplatInstance { pos, normal: Vec3::ZERO, yaw: 0.0, radius },
            y_offset,
        );
        assert!((fallback.transform_point3(Vec3::ZERO) - (pos + Vec3::Y * y_offset)).length() < 1e-5);
    }

    #[test]
    fn wire_hit_feel_blood_splat_conversion() {
        let mut out = vec![BloodSplatInstance {
            pos: Vec3::ONE,
            normal: Vec3::Y,
            yaw: 0.0,
            radius: 1.0,
        }];
        fill_splat_instances(&[], 4.0, &mut out);
        assert!(out.is_empty());

        let marks = [
            // Fresh mark: full scale 1.0
            game::BloodMark {
                pos: Vec3::new(1.0, 0.0, 2.0),
                normal: Vec3::Y,
                yaw: 0.5,
                radius: 0.6,
                age: 5.0,
                lifetime: 25.0,
            },
            // Fading mark: 2.0s remaining out of 4.0s fade => scale 0.5
            game::BloodMark {
                pos: Vec3::new(3.0, 1.0, 4.0),
                normal: Vec3::new(0.0, 0.8, 0.6).normalize(),
                yaw: 1.2,
                radius: 0.4,
                age: 23.0,
                lifetime: 25.0,
            },
            // Nearly faded mark: 0.02s remaining out of 4.0s fade => scale 0.005 <= 0.01 -> skipped
            game::BloodMark {
                pos: Vec3::new(5.0, 0.0, 6.0),
                normal: Vec3::Y,
                yaw: 2.0,
                radius: 0.5,
                age: 24.98,
                lifetime: 25.0,
            },
        ];

        fill_splat_instances(&marks, 4.0, &mut out);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].pos, marks[0].pos);
        assert!((out[0].radius - 0.6).abs() < 1e-6);
        assert_eq!(out[1].pos, marks[1].pos);
        assert_eq!(out[1].normal, marks[1].normal);
        assert!((out[1].radius - 0.2).abs() < 1e-6);
    }
}
