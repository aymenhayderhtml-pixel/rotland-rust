//! Mine blocks on the GPU (MINE-2B): each block becomes one triangle-list mesh, uploaded a few per
//! frame (nearest first), and is drawn while the player is within `drawRangeM` of its box and the
//! block is visible this frame (MINE-3, see `inside.rs`).

use engine::render::lit::srgb_to_linear;
use engine::render::{ColorVertex, DrawItem, GpuMesh};
use glam::Vec3;
use world::mine::MineBlockMesh;

use super::inside::MineFrameInfo;
use super::{dist_to_box, MineBlock, MineWorld};

impl MineWorld {
    /// The blocks drawn this frame: visible by `info` (see `frame_info`), uploaded, within range.
    /// Nearest to the camera first (MINE-3B: the front blocks write depth first, so the blocks behind
    /// fail the early depth test and are not shaded).
    pub(super) fn drawn<'a>(&'a self, info: &MineFrameInfo, player: Vec3) -> Vec<&'a MineBlock> {
        let range = self.inside().def.draw.range_m;
        let mut out: Vec<(f32, &MineBlock)> = info
            .visible
            .iter()
            .filter_map(|&i| self.blocks().get(i))
            .filter(|b| b.gpu.is_some() && dist_to_box(player, b.bounds) <= range)
            .map(|b| (dist_to_box(info.camera, b.bounds), b))
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.into_iter().map(|(_, b)| b).collect()
    }

    /// Draw items for the blocks drawn this frame. The mine's world positions are used as they are.
    /// Every item carries the baked lamp light (`baked`): the colour is linear, times `bakedMax`.
    pub fn draw_items(&self, info: &MineFrameInfo, player: Vec3) -> Vec<DrawItem<'_>> {
        let [r, g, b] = self.cfg.lamps.rgb;
        let linear = srgb_to_linear(Vec3::new(r, g, b)) * self.cfg.lamps.baked_max;
        self.drawn(info, player)
            .into_iter()
            .filter_map(|b| {
                let mesh = b.gpu.as_ref()?;
                Some(DrawItem { mesh, lod: 0, offset: Vec3::ZERO, fog_scale: 1.0, baked: Some(linear.to_array()) })
            })
            .collect()
    }
}

/// Uploads up to `per_frame` blocks that have a render mesh and lie within `range` of the player,
/// nearest first (ties by block order, so the same picture every run).
pub(super) fn upload_near(
    device: &wgpu::Device,
    blocks: &mut [MineBlock],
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
            block.gpu = Some(GpuMesh::new(device, "mine_block", &to_vertices(&mesh)));
        }
    }
}

/// Expands the indexed block mesh into a plain triangle list. Each vertex gets the flat face normal
/// of its triangle (the shader lights faces with it), its colour and bone 0. Blocks are drawn as
/// static items, the terrain's clockwise pipeline, so each triangle is written as (0, 2, 1): the
/// world mesh is counter-clockwise seen from the air.
pub fn to_vertices(m: &MineBlockMesh) -> Vec<ColorVertex> {
    m.indices
        .as_chunks::<3>()
        .0
        .iter()
        .flat_map(|t| {
            let p = [
                m.positions[t[0] as usize],
                m.positions[t[1] as usize],
                m.positions[t[2] as usize],
            ];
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
