//! Bunker blocks on the GPU: each block becomes one triangle-list mesh, uploaded a few per frame
//! (nearest first), and drawn while the player is within the draw range and the block is visible
//! this frame (see `inside.rs`).

use engine::render::{ColorVertex, DrawItem, GpuMesh};
use glam::Vec3;
use world::bunker::BunkerBlockMesh;

use super::inside::BunkerFrameInfo;
use super::{dist_to_box, BunkerBlock, BunkerWorld};

impl BunkerWorld {
    /// The blocks drawn this frame: visible by `info`, uploaded and within range, nearest first.
    pub(super) fn drawn<'a>(&'a self, info: &BunkerFrameInfo, player: Vec3) -> Vec<&'a BunkerBlock> {
        let range = self.inside().def.draw.range_m;
        let mut out: Vec<(f32, &BunkerBlock)> = info
            .visible
            .iter()
            .filter_map(|&i| self.blocks().get(i))
            .filter(|b| b.gpu.is_some() && dist_to_box(player, b.bounds) <= range)
            .map(|b| (dist_to_box(info.camera, b.bounds), b))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, b)| b).collect()
    }

    /// Draw items for the blocks drawn this frame (plain vertex colours, lit by the bunker lamps).
    pub fn draw_items(&self, info: &BunkerFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> {
        self.drawn(info, player)
            .into_iter()
            .filter_map(|b| {
                let mesh = b.gpu.as_ref()?;
                Some(DrawItem { mesh, lod: 0, offset: Vec3::ZERO, fog_scale: 1.0, baked: None })
            })
            .collect()
    }
}

/// Uploads up to `per_frame` blocks that have a render mesh and lie within `range` of the player,
/// nearest first (ties by block order, so the same picture every run).
pub(super) fn upload_near(
    device: &wgpu::Device,
    blocks: &mut [BunkerBlock],
    player: Vec3,
    range: f32,
    per_frame: usize,
) {
    let mut order: Vec<(f32, usize)> = blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| b.gpu.is_none() && b.render.is_some())
        .map(|(i, b)| (dist_to_box(player, b.bounds), i))
        .filter(|(d, _)| *d <= range)
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    for (_, i) in order.into_iter().take(per_frame) {
        let block = &mut blocks[i];
        if let Some(mesh) = block.render.take() {
            block.gpu = Some(GpuMesh::new(device, "bunker_block", &to_vertices(&mesh)));
        }
    }
}

/// Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal
/// of its triangle, its colour and bone 0. Each triangle is written as (0, 2, 1): the world mesh is
/// counter-clockwise seen from the air, the terrain pipeline wants it clockwise.
pub fn to_vertices(m: &BunkerBlockMesh) -> Vec<ColorVertex> {
    m.indices
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|t| {
            let p = [m.positions[t[0] as usize], m.positions[t[1] as usize], m.positions[t[2] as usize]];
            let normal = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero().to_array();
            [0, 2, 1].into_iter().map(move |k| ColorVertex {
                position: p[k].to_array(),
                normal,
                color: m.colors[t[k] as usize],
                bone: 0,
                _pad: [0; 3],
            })
        })
        .collect()
}
