//! Builds the bunker's concrete blocks from the layout: one block per space, with its render mesh
//! and collider mesh moved to world metres by the hatch site.

use glam::Vec3;
use world::bunker::{build_space, BunkerBlockMesh, BunkerConfig, BunkerLayout, BunkerSite};

use super::BunkerBlock;

/// One block per space of the layout, in world metres.
pub fn build_blocks(cfg: &BunkerConfig, layout: &BunkerLayout, site: BunkerSite) -> Vec<BunkerBlock> {
    (0..layout.spaces().len())
        .map(|part| {
            let mesh = to_world(build_space(cfg, layout, part), site);
            let collider_pos = mesh.positions.iter().map(|p| p.to_array()).collect();
            let collider_tris = mesh.indices.as_chunks::<3>().0.to_vec();
            BunkerBlock {
                bounds: mesh.bounds,
                parts: mesh.parts.clone(),
                render: (!mesh.indices.is_empty()).then_some(mesh),
                gpu: None,
                collider_pos,
                collider_tris,
                handle: None,
            }
        })
        .collect()
}

/// Moves a space mesh from bunker-local to world metres (positions and world box).
fn to_world(mut m: BunkerBlockMesh, site: BunkerSite) -> BunkerBlockMesh {
    for p in &mut m.positions {
        *p = site.to_world(*p);
    }
    m.bounds = world_bounds(site, m.bounds);
    m
}

/// The world-space box around a bunker-local box (its eight corners moved and re-boxed).
fn world_bounds(site: BunkerSite, (lo, hi): (Vec3, Vec3)) -> (Vec3, Vec3) {
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    for i in 0..8 {
        let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
        let corner = Vec3::new(pick(1, lo.x, hi.x), pick(2, lo.y, hi.y), pick(4, lo.z, hi.z));
        let w = site.to_world(corner);
        min = min.min(w);
        max = max.max(w);
    }
    (min, max)
}
