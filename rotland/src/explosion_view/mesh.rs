use engine::render::GpuMesh;
use glam::Vec3;
use pack::PackVertex;

// new: DECISIONS 2026-11-25
const SCORCH_SEGMENTS: usize = 12;

// Self-lit orange fireball (`alpha = 0` triggers glow in `lit.wgsl`), dark smoke, charcoal scorch.
const FIREBALL_COLOR: [u8; 4] = [255, 165, 40, 0];
const SMOKE_COLOR: [u8; 4] = [128, 124, 120, 255];
const SCORCH_COLOR: [u8; 4] = [62, 50, 40, 255];

pub(super) struct ExplosionMeshes {
    pub(super) fireball: GpuMesh,
    pub(super) smoke: GpuMesh,
    pub(super) scorch: GpuMesh,
}

impl ExplosionMeshes {
    pub(super) fn new(device: &wgpu::Device) -> Self {
        let mut fb = Vec::with_capacity(24);
        push_octahedron(&mut fb, 1.0, FIREBALL_COLOR);
        let mut sm = Vec::with_capacity(24);
        push_octahedron(&mut sm, 1.0, SMOKE_COLOR);
        let mut sc = Vec::with_capacity(SCORCH_SEGMENTS * 3);
        push_scorch_disc(&mut sc, SCORCH_SEGMENTS, SCORCH_COLOR);
        Self {
            fireball: GpuMesh::new(device, "explosion fireball", &fb),
            smoke: GpuMesh::new(device, "explosion smoke", &sm),
            scorch: GpuMesh::new(device, "explosion scorch", &sc),
        }
    }
}

fn push_tri(out: &mut Vec<PackVertex>, p0: Vec3, p1: Vec3, p2: Vec3, color: [u8; 4]) {
    let n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
    for p in [p0, p1, p2] {
        out.push(PackVertex {
            position: p.to_array(),
            normal: n.to_array(),
            color,
            bone: 0,
            _pad: [0; 3],
        });
    }
}

fn push_octahedron(out: &mut Vec<PackVertex>, scale: f32, color: [u8; 4]) {
    let axis = [
        Vec3::X,
        Vec3::NEG_X,
        Vec3::Y,
        Vec3::NEG_Y,
        Vec3::Z,
        Vec3::NEG_Z,
    ];
    for sx in [0usize, 1] {
        for sy in [2usize, 3] {
            for sz in [4usize, 5] {
                let a = axis[sx] * scale;
                let b = axis[sy] * scale;
                let c = axis[sz] * scale;
                let face_normal = axis[sx] + axis[sy] + axis[sz];
                if (b - a).cross(c - a).dot(face_normal) >= 0.0 {
                    push_tri(out, a, b, c, color);
                } else {
                    push_tri(out, a, c, b, color);
                }
            }
        }
    }
}

fn push_scorch_disc(out: &mut Vec<PackVertex>, segments: usize, color: [u8; 4]) {
    let center = Vec3::ZERO;
    for i in 0..segments {
        let a0 = -std::f32::consts::TAU * i as f32 / segments as f32;
        let a1 = -std::f32::consts::TAU * (i + 1) as f32 / segments as f32;
        let p1 = Vec3::new(a0.cos(), 0.0, a0.sin());
        let p2 = Vec3::new(a1.cos(), 0.0, a1.sin());
        push_tri(out, center, p1, p2, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meshes_have_ccw_outward_winding() {
        let mut verts = Vec::new();
        push_octahedron(&mut verts, 1.0, FIREBALL_COLOR);
        push_scorch_disc(&mut verts, SCORCH_SEGMENTS, SCORCH_COLOR);
        for tri in verts.as_chunks::<3>().0 {
            let p0 = Vec3::from(tri[0].position);
            let p1 = Vec3::from(tri[1].position);
            let p2 = Vec3::from(tri[2].position);
            let n = Vec3::from(tri[0].normal);
            assert!((p1 - p0).cross(p2 - p0).dot(n) > 0.0);
        }
    }
}
