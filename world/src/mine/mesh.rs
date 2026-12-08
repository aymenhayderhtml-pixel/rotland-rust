//! Cave rock meshes: the carved space is sampled on a voxel grid per block (16 m cube) and turned
//! into triangles with surface nets. Blocks join without gaps: each block owns the cells of its own
//! cube and reads one padding sample on each side.

use fast_surface_nets::ndshape::{RuntimeShape, Shape};
use fast_surface_nets::{surface_nets, SurfaceNetsBuffer};
use glam::{IVec3, Vec3};

use super::bake;
use super::config::MineConfig;
use super::layout;
use super::sdf::CarvedShape;
use super::shade;
use super::surface::Ground;

/// One render block: triangles (facing the air), vertex colours and the parts it touches.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MineBlockMesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub colors: Vec<[u8; 4]>,
    pub bounds: (Vec3, Vec3),
    pub parts: Vec<usize>,
}

/// One collider block: positions and triangles only.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MineColliderMesh {
    pub positions: Vec<Vec3>,
    pub indices: Vec<u32>,
}

/// Surface triangles of one block before shading.
pub(super) struct Surface {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub indices: Vec<u32>,
    pub parts: Vec<usize>,
    pub shape: CarvedShape,
    /// True when the block is cut by the ground (its field includes the ground surface).
    pub clipped: bool,
}

/// How far outside a block a part can still change its surface (noise, blend, shading).
fn margin(cfg: &MineConfig, voxel_m: f32) -> f32 {
    let ao_reach = cfg.colors.ao_steps.iter().copied().fold(0.0, f32::max);
    cfg.blend + cfg.rock_noise.amplitude_m + ao_reach + 2.0 * voxel_m
}

fn block_min(cfg: &MineConfig, block: IVec3) -> Vec3 {
    block.as_vec3() * cfg.block_m
}

/// Samples and meshes one block. None when the block has no surface. A block the ground crosses
/// is meshed from `min(carved, ground - y)`: above the ground is air, so the cave ends at the ground.
pub(super) fn extract(cfg: &MineConfig, seed: i32, ground: &Ground, block: IVec3, voxel_m: f32) -> Option<Surface> {
    let min = block_min(cfg, block);
    let max = min + Vec3::splat(cfg.block_m);
    let shape = CarvedShape::near(cfg, seed, min, max, margin(cfg, voxel_m));
    if shape.part_ids().is_empty() {
        return None;
    }
    let clipped = ground.touches(min, max);
    let n = (cfg.block_m / voxel_m).round() as u32 + 2;
    let grid = RuntimeShape::<u32, 3>::new([n, n, n]);
    let origin = min - Vec3::splat(voxel_m);
    // The ground height depends on x and z only: one lookup per column.
    let mut cols = vec![0.0f32; (n * n) as usize];
    if clipped {
        for z in 0..n {
            for x in 0..n {
                let w = ground.site.to_world(origin + Vec3::new(x as f32, 0.0, z as f32) * voxel_m);
                cols[(z * n + x) as usize] = (ground.height)(w.x, w.z);
            }
        }
    }
    let mut sdf = vec![0.0f32; (n * n * n) as usize];
    for z in 0..n {
        for y in 0..n {
            for x in 0..n {
                let p = origin + Vec3::new(x as f32, y as f32, z as f32) * voxel_m;
                let mut d = shape.distance(p);
                if clipped {
                    let world_y = ground.site.origin.y + p.y;
                    d = d.min(cols[(z * n + x) as usize] - world_y);
                }
                sdf[grid.linearize([x, y, z]) as usize] = d;
            }
        }
    }
    if sdf.iter().all(|&d| d < 0.0) || sdf.iter().all(|&d| d >= 0.0) {
        return None;
    }
    let mut buf = SurfaceNetsBuffer::default();
    surface_nets(&sdf, &grid, [0; 3], [n - 1; 3], &mut buf);
    if buf.indices.is_empty() {
        return None;
    }
    let positions: Vec<Vec3> = buf
        .positions
        .iter()
        .map(|p| origin + Vec3::from_array(*p) * voxel_m)
        .collect();
    let normals: Vec<Vec3> = buf.normals.iter().map(|g| Vec3::from_array(*g)).collect();
    let mut indices = buf.indices;
    for tri in indices.as_chunks_mut::<3>().0 {
        let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
        let geom = (positions[b] - positions[a]).cross(positions[c] - positions[a]);
        let grad = normals[a] + normals[b] + normals[c];
        // The gradient points into the rock: flip any triangle whose front faces the rock.
        if geom.dot(grad) > 0.0 {
            tri.swap(1, 2);
        }
    }
    let parts = shape.part_ids().to_vec();
    Some(Surface { positions, normals, indices, parts, shape, clipped })
}

/// Full render mesh of one block (positions, triangles, colours) at `voxel_m`.
pub fn build_block(cfg: &MineConfig, seed: i32, ground: &Ground, block: IVec3, voxel_m: f32) -> MineBlockMesh {
    let min = block_min(cfg, block);
    let bounds = (min, min + Vec3::splat(cfg.block_m));
    let Some(s) = extract(cfg, seed, ground, block, voxel_m) else {
        return MineBlockMesh { bounds, ..Default::default() };
    };
    let ores = super::ore_spot_positions(cfg, seed);
    let mut colors = shade::vertex_colors(cfg, &s.shape, &s.positions, &s.normals, &ores);
    if s.clipped {
        paint_ground_piece(cfg, ground, &s, &mut colors);
    }
    bake::apply(cfg, seed, bounds, &s.positions, &s.normals, &mut colors);
    MineBlockMesh { positions: s.positions, indices: s.indices, colors, bounds, parts: s.parts }
}

/// The ground piece (the cave floor that lies on the ground surface) takes the pad dirt colour.
fn paint_ground_piece(cfg: &MineConfig, ground: &Ground, s: &Surface, colors: &mut [[u8; 4]]) {
    let [r, g, b] = cfg.colors.pad_rgb;
    for ((c, &p), &n) in colors.iter_mut().zip(&s.positions).zip(&s.normals) {
        if ground.is_piece(cfg, p, n) {
            *c = [r, g, b, u8::MAX];
        }
    }
}

/// Collider mesh of one block (same shape at `colliderVoxelM`, no colours).
pub fn build_collider_block(cfg: &MineConfig, seed: i32, ground: &Ground, block: IVec3) -> MineColliderMesh {
    match extract(cfg, seed, ground, block, cfg.collider_voxel_m) {
        Some(s) => MineColliderMesh { positions: s.positions, indices: s.indices },
        None => MineColliderMesh::default(),
    }
}

/// Blocks (cubes of `blockM`) that touch the carved space. Empty blocks are not listed.
pub fn blocks_near_mine(cfg: &MineConfig) -> Vec<IVec3> {
    let (lo, hi) = layout::all_bounds(cfg);
    let m = margin(cfg, cfg.voxel_m);
    let first = ((lo - Vec3::splat(m)) / cfg.block_m).floor().as_ivec3();
    let last = ((hi + Vec3::splat(m)) / cfg.block_m).floor().as_ivec3();
    let mut out = Vec::new();
    for z in first.z..=last.z {
        for y in first.y..=last.y {
            for x in first.x..=last.x {
                let block = IVec3::new(x, y, z);
                let min = block_min(cfg, block);
                let touching = layout::parts_touching(cfg, min, min + Vec3::splat(cfg.block_m), m);
                if !touching.is_empty() {
                    out.push(block);
                }
            }
        }
    }
    out
}
