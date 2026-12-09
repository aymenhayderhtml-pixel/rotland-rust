//! Meshes for visible wounds (R87): a flat unit disc for wound marks and stumps (one colour each),
//! and a short box for a loose limb piece. Both are built once and drawn instanced.

use pack::PackVertex;

pub const FRESH_COLOR: [u8; 4] = [92, 8, 8, 255]; // new: DECISIONS 2026-12-06 (R87 fresh wound, dark red)
pub const DRIED_COLOR: [u8; 4] = [26, 18, 16, 255]; // new: DECISIONS 2026-12-06 (R87 dried wound, near black)
pub const STUMP_COLOR: [u8; 4] = [40, 10, 10, 255]; // new: DECISIONS 2026-12-06 (R87 stump cap, dark)
pub const PIECE_COLOR: [u8; 4] = [70, 46, 42, 255]; // new: DECISIONS 2026-12-06 (R87 limb piece, dark sleeve)
pub const ACID_COLOR: [u8; 4] = [96, 190, 70, 255]; // new: DECISIONS 2026-12-09 (V10 Z1 acid puddle, sickly green)
const DISC_SIDES: usize = 8; // new: DECISIONS 2026-12-06 (R87 wound disc, 8 sides)

fn vertex(p: [f32; 3], normal: [f32; 3], color: [u8; 4]) -> PackVertex {
    PackVertex { position: p, normal, color, ..PackVertex::ZERO }
}

/// A flat disc of radius 1 on the XZ plane, counter-clockwise seen from +Y (scaled per instance).
pub(super) fn disc_vertices(color: [u8; 4]) -> Vec<PackVertex> {
    let normal = [0.0, 1.0, 0.0];
    let mut v = Vec::with_capacity(DISC_SIDES * 3);
    for i in 0..DISC_SIDES {
        let a0 = -std::f32::consts::TAU * i as f32 / DISC_SIDES as f32;
        let a1 = -std::f32::consts::TAU * (i + 1) as f32 / DISC_SIDES as f32;
        v.push(vertex([0.0; 3], normal, color));
        v.push(vertex([a0.cos(), 0.0, a0.sin()], normal, color));
        v.push(vertex([a1.cos(), 0.0, a1.sin()], normal, color));
    }
    v
}

/// Adds one triangle, turned so its front faces `normal`.
fn tri(out: &mut Vec<PackVertex>, a: [f32; 3], b: [f32; 3], c: [f32; 3], normal: [f32; 3], color: [u8; 4]) {
    let n = glam::Vec3::from(normal);
    let (pa, pb, pc) = (glam::Vec3::from(a), glam::Vec3::from(b), glam::Vec3::from(c));
    let (b, c) = if (pb - pa).cross(pc - pa).dot(n) < 0.0 { (c, b) } else { (b, c) };
    for p in [a, b, c] {
        out.push(vertex(p, normal, color));
    }
}

/// A box of length `len` (along X), height and depth `thick`, standing on y = 0 and centred on Z.
pub(super) fn box_vertices(len: f32, thick: f32, color: [u8; 4]) -> Vec<PackVertex> {
    let (x0, x1) = (-len * 0.5, len * 0.5);
    let (z0, z1) = (-thick * 0.5, thick * 0.5);
    let (y0, y1) = (0.0, thick);
    let c = [
        [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1],
        [x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1],
    ];
    let mut v = Vec::with_capacity(36);
    let faces: [([usize; 4], [f32; 3]); 6] = [
        ([4, 5, 6, 7], [0.0, 1.0, 0.0]),
        ([0, 3, 2, 1], [0.0, -1.0, 0.0]),
        ([3, 7, 6, 2], [0.0, 0.0, 1.0]),
        ([0, 1, 5, 4], [0.0, 0.0, -1.0]),
        ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ([0, 4, 7, 3], [-1.0, 0.0, 0.0]),
    ];
    for (q, n) in faces {
        tri(&mut v, c[q[0]], c[q[1]], c[q[2]], n, color);
        tri(&mut v, c[q[0]], c[q[2]], c[q[3]], n, color);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disc_is_flat_and_faces_up() {
        let verts = disc_vertices(FRESH_COLOR);
        assert_eq!(verts.len(), DISC_SIDES * 3);
        for tri in verts.chunks(3) {
            let p0 = glam::Vec3::from(tri[0].position);
            let p1 = glam::Vec3::from(tri[1].position);
            let p2 = glam::Vec3::from(tri[2].position);
            assert!((p1 - p0).cross(p2 - p0).y > 0.0);
        }
    }

    #[test]
    fn box_has_twelve_triangles_facing_out() {
        let verts = box_vertices(0.36, 0.09, PIECE_COLOR);
        assert_eq!(verts.len(), 36);
        for t in verts.chunks(3) {
            let p0 = glam::Vec3::from(t[0].position);
            let p1 = glam::Vec3::from(t[1].position);
            let p2 = glam::Vec3::from(t[2].position);
            let n = glam::Vec3::from(t[0].normal);
            assert!((p1 - p0).cross(p2 - p0).dot(n) > 0.0, "front faces the stored normal");
        }
        let top = verts.iter().map(|v| v.position[1]).fold(0.0f32, f32::max);
        assert!((top - 0.09).abs() < 1e-6, "the box stands on y = 0");
    }
}
