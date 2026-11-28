//! Raised curb and sidewalk chunk mesh: converts `world::metro::curbs::build_curbs_in_chunk`
//! into one `GpuMesh` per loaded chunk. Drawn with the ground in the main pass.
//!
//! R46a-07: triangles whose centre lies over a subway shaft cell are dropped, so the pavement is
//! open over the stair shafts only (the same cells the terrain cut uses).

use engine::render::{ColorVertex, GpuMesh};
use glam::{IVec2, Vec2};
use physics::{CHUNK_CELL, CHUNK_CELLS};
use world::WorldGenerator;
use world::metro::curbs::{CurbTri, build_curbs_in_chunk};
use world::metro::{MetroLayout, MetroLook};

/// True when the triangle's centre lies in a cut cell of chunk `coord` (`holes` is row-major, `j * CHUNK_CELLS + i`).
pub fn cut_by_holes(tri: &CurbTri, holes: &[bool], coord: IVec2) -> bool {
    let centre = (tri.positions[0] + tri.positions[1] + tri.positions[2]) / 3.0;
    let origin = Vec2::new(coord.x as f32, coord.y as f32) * WorldGenerator::CHUNK_SIZE;
    let i = ((centre.x - origin.x) / CHUNK_CELL).floor() as i64;
    let j = ((centre.z - origin.y) / CHUNK_CELL).floor() as i64;
    let cells = CHUNK_CELLS as i64;
    if i < 0 || j < 0 || i >= cells || j >= cells {
        return false;
    }
    holes.get((j * cells + i) as usize).copied().unwrap_or(false)
}

/// The curb triangles of chunk `coord` that are not over a cut cell.
fn kept_triangles(tris: Vec<CurbTri>, holes: Option<&[bool]>, coord: IVec2) -> Vec<CurbTri> {
    match holes {
        Some(mask) => tris.into_iter().filter(|t| !cut_by_holes(t, mask, coord)).collect(),
        None => tris,
    }
}

/// World-space curb vertices for chunk `coord`, or None if the chunk has no sidewalks.
pub fn curb_chunk_vertices(
    layout: &MetroLayout,
    look: &MetroLook,
    coord: IVec2,
    holes: Option<&[bool]>,
) -> Option<Vec<ColorVertex>> {
    let tris = kept_triangles(build_curbs_in_chunk(layout, look, coord, WorldGenerator::CHUNK_SIZE), holes, coord);
    if tris.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(tris.len() * 3);
    for t in &tris {
        let color = [t.color[0], t.color[1], t.color[2], 255];
        let normal = t.normal.to_array();
        for p in t.positions {
            out.push(ColorVertex {
                position: p.to_array(),
                normal,
                color,
                bone: 0,
                _pad: [0; 3],
            });
        }
    }
    Some(out)
}

/// Uploads a chunk's raised curbs as one `GpuMesh`. None when the chunk has no sidewalks.
pub fn curb_chunk_mesh(
    device: &wgpu::Device,
    layout: &MetroLayout,
    look: &MetroLook,
    coord: IVec2,
    holes: Option<&[bool]>,
) -> Option<GpuMesh> {
    let verts = curb_chunk_vertices(layout, look, coord, holes)?;
    Some(GpuMesh::new(device, "metro curbs", &verts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;

    fn tri_at(x: f32, z: f32) -> CurbTri {
        let p = Vec3::new(x, 0.0, z);
        CurbTri {
            positions: [p, p + Vec3::X * 0.5, p + Vec3::Z * 0.5],
            normal: Vec3::Y,
            color: [1, 2, 3],
        }
    }

    #[test]
    fn triangle_over_a_cut_cell_is_dropped_and_others_are_kept() {
        let mut holes = vec![false; CHUNK_CELLS * CHUNK_CELLS];
        holes[3 * CHUNK_CELLS + 5] = true; // cell i=5, j=3 of chunk (0, 0)
        let coord = IVec2::ZERO;
        let inside = tri_at(5.0 * CHUNK_CELL + 0.5, 3.0 * CHUNK_CELL + 0.5);
        let outside = tri_at(6.0 * CHUNK_CELL + 0.5, 3.0 * CHUNK_CELL + 0.5);
        assert!(cut_by_holes(&inside, &holes, coord));
        assert!(!cut_by_holes(&outside, &holes, coord));
        let kept = kept_triangles(vec![inside, outside], Some(&holes), coord);
        assert_eq!(kept, vec![outside]);
    }

    #[test]
    fn no_mask_keeps_every_triangle() {
        let tris = vec![tri_at(1.0, 1.0), tri_at(3.0, 3.0)];
        assert_eq!(kept_triangles(tris.clone(), None, IVec2::ZERO), tris);
    }

    #[test]
    fn triangle_in_another_chunk_is_not_cut() {
        let mut holes = vec![false; CHUNK_CELLS * CHUNK_CELLS];
        holes[0] = true;
        // Chunk (1, 0) starts at x = 64 m, so a triangle at x = 1 m is outside its grid.
        assert!(!cut_by_holes(&tri_at(1.0, 1.0), &holes, IVec2::new(1, 0)));
    }
}
