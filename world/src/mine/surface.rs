//! Cave meshes in the world: triangles above the ground are dropped, then each block is moved from
//! mine-local metres to world metres (a rotation, so the triangle winding is kept).

use glam::Vec3;

use super::config::MineConfig;
use super::mesh::{blocks_near_mine, build_block, MineBlockMesh};
use super::site::MineSite;

/// Drops the triangles whose centroid is above the ground minus `trimSinkM`, so the cave does not
/// poke out of the hillside. `mesh` is in mine-local metres (as `build_block` returns it).
/// Vertices are kept as they are; only the triangle list shrinks.
pub fn trim_above_ground(
    mesh: &mut MineBlockMesh,
    cfg: &MineConfig,
    site: &MineSite,
    height: &dyn Fn(f32, f32) -> f32,
) {
    let sink = cfg.site.trim_sink_m;
    let kept: Vec<u32> = {
        let pos = &mesh.positions;
        mesh.indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|t| {
                let c = (pos[t[0] as usize] + pos[t[1] as usize] + pos[t[2] as usize]) / 3.0;
                let w = site.to_world(c);
                w.y <= height(w.x, w.z) - sink
            })
            .flat_map(|t| t.iter().copied())
            .collect()
    };
    mesh.indices = kept;
}

/// Every cave block that has a surface, as world-space meshes: built, trimmed by `trim_above_ground`,
/// then moved into the world with `to_world`.
pub fn world_blocks(
    cfg: &MineConfig,
    seed: i32,
    site: &MineSite,
    height: &dyn Fn(f32, f32) -> f32,
) -> Vec<MineBlockMesh> {
    blocks_near_mine(cfg)
        .into_iter()
        .filter_map(|block| {
            let mut m = build_block(cfg, seed, block, cfg.voxel_m);
            trim_above_ground(&mut m, cfg, site, height);
            if m.indices.is_empty() {
                return None;
            }
            Some(to_world_mesh(m, site))
        })
        .collect()
}

fn to_world_mesh(m: MineBlockMesh, site: &MineSite) -> MineBlockMesh {
    let positions = m.positions.iter().map(|&p| site.to_world(p)).collect();
    let (lo, hi) = m.bounds;
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for i in 0..8 {
        let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
        let corner = Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z));
        let w = site.to_world(corner);
        min = min.min(w);
        max = max.max(w);
    }
    MineBlockMesh { positions, indices: m.indices, colors: m.colors, bounds: (min, max), parts: m.parts }
}
