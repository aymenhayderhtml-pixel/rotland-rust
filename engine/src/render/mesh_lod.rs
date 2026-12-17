//! Automatic far versions (LODs) of a mesh (V22-T2). Every level is an index list over the same
//! vertices, so skinning, bones and colours stay valid. Numbers come from `data/mesh_lod.json`.

use std::sync::OnceLock;

use meshopt::{SimplifyOptions, VertexDataAdapter};
use serde::Deserialize;

use super::mesh::ColorVertex;

/// The settings of `data/mesh_lod.json` that the mesh builder reads (other keys are for the game).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshLodConfig {
    /// Triangle count of level 1 as a fraction of level 0.
    pub lod1_ratio: f32,
    /// Triangle count of level 2 as a fraction of level 0.
    pub lod2_ratio: f32,
    /// Simplify error limit (relative to the mesh size).
    pub target_error: f32,
    /// Meshes with fewer triangles get no far versions.
    pub min_triangles: usize,
    /// A level is kept only if it has at least this fraction fewer indices than the level before it.
    pub min_saving: f32,
}

/// The settings from `data/mesh_lod.json`, read once.
pub fn config() -> &'static MeshLodConfig {
    static CFG: OnceLock<MeshLodConfig> = OnceLock::new();
    CFG.get_or_init(|| load_config().unwrap_or_else(|e| panic!("data/mesh_lod.json: {e}")))
}

fn load_config() -> Result<MeshLodConfig, String> {
    let path = paths::repo_path("data/mesh_lod.json");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Level 0 only: the same triangles, reordered for the GPU vertex cache.
pub fn cache_order(vertices: &[ColorVertex], indices: &[u32]) -> Vec<u32> {
    meshopt::optimize_vertex_cache(indices, vertices.len())
}

/// Builds the index levels of a mesh. Level 0 is the full mesh with its triangles reordered for the
/// GPU vertex cache (same triangles). Levels 1 and 2 are simplified copies, added only when they
/// save enough. Meshes below `min_triangles` return just level 0. Always returns at least one level.
/// `drop_loose` may also remove tiny loose parts (single leaves of a pile), which never happens to characters.
pub fn build_levels(vertices: &[ColorVertex], indices: &[u32], cfg: &MeshLodConfig, drop_loose: bool) -> Vec<Vec<u32>> {
    let level0 = cache_order(vertices, indices);
    let tris = level0.len() / 3;
    let mut levels = vec![level0];
    if tris < cfg.min_triangles || vertices.is_empty() {
        return levels;
    }
    let bytes: &[u8] = bytemuck::cast_slice(vertices);
    let stride = std::mem::size_of::<ColorVertex>();
    let position_offset = std::mem::offset_of!(ColorVertex, position);
    let Ok(adapter) = VertexDataAdapter::new(bytes, stride, position_offset) else {
        return levels;
    };
    for ratio in [cfg.lod1_ratio, cfg.lod2_ratio] {
        let target_tris = ((tris as f32 * ratio) as usize).max(1);
        let simplified = meshopt::simplify(
            &levels[0],
            &adapter,
            target_tris * 3,
            cfg.target_error,
            if drop_loose { SimplifyOptions::Prune } else { SimplifyOptions::None },
            None,
        );
        let previous = levels.last().map_or(0, Vec::len) as f32;
        // Dropping loose parts can overshoot and leave (almost) nothing: the object would vanish
        let enough_left = simplified.len() * 2 >= target_tris * 3;
        if enough_left && (simplified.len() as f32) <= previous * (1.0 - cfg.min_saving) {
            levels.push(simplified);
        }
    }
    levels
}

/// Joins the levels into one index list. Returns the list and `(start, count)` of each level in it.
pub fn pack_levels(levels: &[Vec<u32>]) -> (Vec<u32>, Vec<(u32, u32)>) {
    let mut all = Vec::with_capacity(levels.iter().map(Vec::len).sum());
    let mut ranges = Vec::with_capacity(levels.len());
    for level in levels {
        ranges.push((all.len() as u32, level.len() as u32));
        all.extend_from_slice(level);
    }
    (all, ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vert(x: f32, y: f32, z: f32) -> ColorVertex {
        ColorVertex { position: [x, y, z], normal: [0.0, 1.0, 0.0], color: [90, 120, 60, 255], bone: 0, _pad: [0; 3] }
    }

    /// A flat (n x n) quad grid with a small bump pattern, two triangles per cell.
    fn grid(n: usize) -> (Vec<ColorVertex>, Vec<u32>) {
        let mut verts = Vec::new();
        for z in 0..=n {
            for x in 0..=n {
                let bump = ((x * 7 + z * 3) % 5) as f32 * 0.01;
                verts.push(vert(x as f32, bump, z as f32));
            }
        }
        let mut indices = Vec::new();
        let row = (n + 1) as u32;
        for z in 0..n as u32 {
            for x in 0..n as u32 {
                let a = z * row + x;
                let (b, c, d) = (a + 1, a + row, a + row + 1);
                indices.extend_from_slice(&[a, c, b, b, c, d]);
            }
        }
        (verts, indices)
    }

    fn test_cfg(min_triangles: usize) -> MeshLodConfig {
        MeshLodConfig { lod1_ratio: 0.35, lod2_ratio: 0.12, target_error: 0.02, min_triangles, min_saving: 0.2 }
    }

    /// Each triangle as its three indices rotated so the smallest comes first, then sorted.
    fn triangle_set(indices: &[u32]) -> Vec<[u32; 3]> {
        let mut tris: Vec<[u32; 3]> = indices
            .as_chunks::<3>().0
            .iter()
            .map(|t| {
                let k = (0..3).min_by_key(|&i| t[i]).unwrap();
                [t[k], t[(k + 1) % 3], t[(k + 2) % 3]]
            })
            .collect();
        tris.sort();
        tris
    }

    #[test]
    fn level_zero_keeps_the_same_triangles() {
        let (verts, indices) = grid(20);
        let levels = build_levels(&verts, &indices, &test_cfg(300), false);
        assert_eq!(triangle_set(&levels[0]), triangle_set(&indices));
    }

    #[test]
    fn far_levels_have_fewer_triangles_and_valid_indices() {
        let (verts, indices) = grid(20);
        let levels = build_levels(&verts, &indices, &test_cfg(300), false);
        assert!(levels.len() >= 2, "a 800-triangle grid gets at least one far level");
        for pair in levels.windows(2) {
            assert!(pair[1].len() < pair[0].len(), "each level is smaller than the one before");
        }
        for level in &levels {
            assert_eq!(level.len() % 3, 0);
            assert!(level.iter().all(|&i| (i as usize) < verts.len()), "indices stay in range");
        }
    }

    #[test]
    fn tiny_meshes_get_no_far_levels() {
        let (verts, indices) = grid(2);
        let levels = build_levels(&verts, &indices, &test_cfg(300), false);
        assert_eq!(levels.len(), 1);
        assert_eq!(triangle_set(&levels[0]), triangle_set(&indices));
    }

    #[test]
    fn a_level_that_saves_too_little_is_skipped() {
        // Ratio 1.0 cannot reduce the mesh, so no far level is kept.
        let (verts, indices) = grid(20);
        let cfg = MeshLodConfig { lod1_ratio: 1.0, lod2_ratio: 1.0, ..test_cfg(300) };
        assert_eq!(build_levels(&verts, &indices, &cfg, false).len(), 1);
    }

    #[test]
    fn far_levels_never_make_a_pile_of_loose_parts_vanish() {
        // Separate triangles, all the same size or of mixed sizes, with nothing to merge
        for grow in [0.0, 0.01] {
            let verts: Vec<_> = (0..400)
                .flat_map(|i| {
                    let (x, z, size) = ((i % 20) as f32 * 2.0, (i / 20) as f32 * 2.0, 0.1 + i as f32 * grow);
                    [vert(x, 0.0, z), vert(x, 0.0, z + size), vert(x + size, 0.0, z)]
                })
                .collect();
            let indices: Vec<u32> = (0..1200).collect();
            let levels = build_levels(&verts, &indices, &test_cfg(300), true);
            assert!(levels.iter().all(|l| l.len() >= 3 * 400 * 12 / 100 / 2), "grow {grow}");
        }
    }

    #[test]
    fn pack_levels_gives_each_level_its_range() {
        let levels = vec![vec![0, 1, 2], vec![0, 2, 1, 1, 2, 0]];
        let (all, ranges) = pack_levels(&levels);
        assert_eq!(all, vec![0, 1, 2, 0, 2, 1, 1, 2, 0]);
        assert_eq!(ranges, vec![(0, 3), (3, 6)]);
    }

    #[test]
    fn shipped_config_loads() {
        let cfg = config();
        assert!(cfg.lod1_ratio > cfg.lod2_ratio && cfg.lod2_ratio > 0.0);
        assert!(cfg.min_triangles > 0);
    }
}
