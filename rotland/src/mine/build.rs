//! Background build of the mine's blocks (MINE-2B). One thread walks the blocks of the layout, builds
//! each block's render mesh and collider mesh in world metres, and sends them one by one.

use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::Instant;

use glam::{IVec3, Vec3};
use rayon::prelude::*;
use world::mine::{
    blocks_near_mine, build_block, build_collider_block, trim_above_ground, Ground, MineBlockMesh, MineConfig,
    MineSite,
};
use world::WorldGenerator;

use super::MineBlock;

/// What the build thread sends: one finished block, or the end with the build time in ms.
pub enum BuildMsg {
    Block(Box<MineBlock>),
    Done(f32),
}

/// Starts the build thread for one world's mine and returns the channel it reports on. Blocks are
/// built in small groups on the rayon pool (MINE-3B: the lamp bake is the slow part); each group is
/// sent in block order, so the blocks arrive in the same order every run.
pub fn spawn(world_gen: Arc<WorldGenerator>, cfg: MineConfig, site: MineSite, seed: i32) -> Receiver<BuildMsg> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let started = Instant::now();
        let blocks = blocks_near_mine(&cfg);
        let group = rayon::current_num_threads().max(1) * 2;
        for chunk in blocks.chunks(group) {
            let built: Vec<Option<MineBlock>> = chunk
                .par_iter()
                .map(|&block| {
                    let height = |x: f32, z: f32| world_gen.height(x, z);
                    build_one(&cfg, seed, &site, &height, block)
                })
                .collect();
            for b in built.into_iter().flatten() {
                if tx.send(BuildMsg::Block(Box::new(b))).is_err() {
                    return;
                }
            }
        }
        let _ = tx.send(BuildMsg::Done(started.elapsed().as_secs_f32() * 1000.0));
    });
    rx
}

/// Builds one block in world metres (render mesh and collider mesh, both trimmed above the ground).
/// None when nothing of the block is left above or below the ground.
pub fn build_one(
    cfg: &MineConfig,
    seed: i32,
    site: &MineSite,
    height: &dyn Fn(f32, f32) -> f32,
    block: IVec3,
) -> Option<MineBlock> {
    let ground = Ground { site, height, cell_m: WorldGenerator::CELL };
    let mut m = build_block(cfg, seed, &ground, block, cfg.voxel_m);
    trim_above_ground(&mut m, cfg, seed, &ground);
    if m.indices.is_empty() {
        return None;
    }
    let bounds = world_bounds(site, m.bounds);
    let render = to_world(m, site);
    let parts = render.parts.clone();
    let col = build_collider_block(cfg, seed, &ground, block);
    let mut cm = MineBlockMesh { positions: col.positions, indices: col.indices, ..Default::default() };
    trim_above_ground(&mut cm, cfg, seed, &ground);
    let collider_pos = cm.positions.iter().map(|&p| site.to_world(p).to_array()).collect();
    let collider_tris = cm.indices.as_chunks::<3>().0.to_vec();
    Some(MineBlock { bounds, parts, render: Some(render), gpu: None, collider_pos, collider_tris, handle: None })
}

/// Moves a block mesh from mine-local metres to world metres (positions, box and parts).
fn to_world(m: MineBlockMesh, site: &MineSite) -> MineBlockMesh {
    let positions = m.positions.iter().map(|&p| site.to_world(p)).collect();
    MineBlockMesh {
        positions,
        indices: m.indices,
        colors: m.colors,
        bounds: world_bounds(site, m.bounds),
        parts: m.parts,
    }
}

/// The world-space box around a mine-local box (its eight corners moved and re-boxed).
fn world_bounds(site: &MineSite, (lo, hi): (Vec3, Vec3)) -> (Vec3, Vec3) {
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
