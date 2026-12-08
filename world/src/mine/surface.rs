//! Cave meshes in the world. The ground the cave is cut against (`Ground`) and the cut-cell rule
//! (`cell_is_cut`, shared with the ground's hole mask in chunk.rs) decide which cave triangles stay:
//! inside cut cells the cave is the only surface, outside them only what lies under the ground.
//! Each block is then moved from mine-local metres to world metres (a rotation, so the winding is kept).

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use super::config::MineConfig;
use super::mesh::{blocks_near_mine, build_block, MineBlockMesh};
use super::sdf::CarvedShape;
use super::site::MineSite;

/// The ground the cave is cut against: the final ground height in world metres (`height(x, z)`),
/// the mine's placement, and the size of the ground cells that can get holes.
pub struct Ground<'a> {
    pub site: &'a MineSite,
    pub height: &'a dyn Fn(f32, f32) -> f32,
    pub cell_m: f32,
}

impl Ground<'_> {
    /// World xz box of a mine-local box.
    fn world_xz_box(&self, min: Vec3, max: Vec3) -> (Vec2, Vec2) {
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        for i in 0..8 {
            let pick = |bit: usize, a: f32, b: f32| if i & bit == 0 { a } else { b };
            let c = Vec3::new(pick(1, min.x, max.x), pick(2, min.y, max.y), pick(4, min.z, max.z));
            let w = self.site.to_world(c);
            lo = lo.min(Vec2::new(w.x, w.z));
            hi = hi.max(Vec2::new(w.x, w.z));
        }
        (lo, hi)
    }

    /// True when the ground is between the box's lowest and highest world y somewhere over the box
    /// (sampled on a 5 x 5 grid of its world xz box). Only such blocks get the ground cut.
    pub fn touches(&self, min: Vec3, max: Vec3) -> bool {
        let (lo, hi) = self.world_xz_box(min, max);
        let (y0, y1) = (self.site.origin.y + min.y, self.site.origin.y + max.y);
        let (mut h0, mut h1) = (f32::MAX, f32::MIN);
        for i in 0..=4 {
            for j in 0..=4 {
                let x = lo.x + (hi.x - lo.x) * i as f32 / 4.0;
                let z = lo.y + (hi.y - lo.y) * j as f32 / 4.0;
                let h = (self.height)(x, z);
                h0 = h0.min(h);
                h1 = h1.max(h);
            }
        }
        h0 <= y1 && h1 >= y0
    }

    /// True for a vertex that is part of the ground piece of a cut block: it sits on the ground
    /// (within `groundPieceM`) and faces up. Such vertices take the pad colour (MINE-2D).
    pub fn is_piece(&self, cfg: &MineConfig, local: Vec3, grad: Vec3) -> bool {
        let w = self.site.to_world(local);
        let up = (-grad.normalize_or_zero()).y;
        ((self.height)(w.x, w.z) - w.y).abs() <= cfg.site.ground_piece_m && up > cfg.colors.floor_up_dot
    }
}

/// Ground cut rule, shared by the chunk hole mask and the cave's keep rule. The cell whose min
/// corner is `min` (world xz, `ground.cell_m` wide) is cut when the ground at its centre or at one
/// of its corners lies inside the mine's air.
pub fn cell_is_cut(shape: &CarvedShape, ground: &Ground, min: Vec2) -> bool {
    let s = ground.cell_m;
    let air = |x: f32, z: f32| {
        let y = (ground.height)(x, z);
        shape.distance(ground.site.to_local(Vec3::new(x, y, z))) < 0.0
    };
    let c = min + Vec2::splat(s * 0.5);
    if air(c.x, c.y) {
        return true;
    }
    [min, min + Vec2::new(s, 0.0), min + Vec2::new(0.0, s), min + Vec2::splat(s)]
        .iter()
        .any(|p| air(p.x, p.y))
}

/// Keeps a cave triangle when its centroid lies in a cut cell, or under the ground by `trimSinkM`.
/// `mesh` is in mine-local metres (as `build_block` returns it). Vertices are kept as they are;
/// only the triangle list shrinks.
pub fn trim_above_ground(mesh: &mut MineBlockMesh, cfg: &MineConfig, seed: i32, ground: &Ground) {
    let shape = CarvedShape::new(cfg, seed);
    let sink = cfg.site.trim_sink_m;
    let mut cut: HashMap<(i32, i32), bool> = HashMap::new();
    let pos = &mesh.positions;
    let kept: Vec<u32> = mesh
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|t| {
            let c = (pos[t[0] as usize] + pos[t[1] as usize] + pos[t[2] as usize]) / 3.0;
            let w = ground.site.to_world(c);
            let key = ((w.x / ground.cell_m).floor() as i32, (w.z / ground.cell_m).floor() as i32);
            let is_cut = *cut.entry(key).or_insert_with(|| {
                let min = Vec2::new(key.0 as f32, key.1 as f32) * ground.cell_m;
                cell_is_cut(&shape, ground, min)
            });
            is_cut || w.y <= (ground.height)(w.x, w.z) - sink
        })
        .flat_map(|t| t.iter().copied())
        .collect();
    mesh.indices = kept;
}

/// Every cave block that has a surface, as world-space meshes: built, trimmed by `trim_above_ground`,
/// then moved into the world.
pub fn world_blocks(cfg: &MineConfig, seed: i32, ground: &Ground) -> Vec<MineBlockMesh> {
    blocks_near_mine(cfg)
        .into_iter()
        .filter_map(|block| {
            let mut m = build_block(cfg, seed, ground, block, cfg.voxel_m);
            trim_above_ground(&mut m, cfg, seed, ground);
            if m.indices.is_empty() {
                return None;
            }
            Some(to_world_mesh(m, ground.site))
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
