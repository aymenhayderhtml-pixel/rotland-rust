//! R87 drawing of visible wounds: fresh and dried wound marks, stumps (dark caps) and loose limb
//! pieces. The per-frame matrices come from `zombies::gore_state::GoreDraws`; meshes are in `mesh.rs`.

mod mesh;

use engine::render::{GpuMesh, SkinInstance, SkinnedBatch};
use game::gore::GoreConfig;
use glam::Mat4;

use crate::zombies::gore_state::GoreDraws;

/// Owns the four shared meshes and turns this frame's matrices into instanced batches.
pub(crate) struct GoreView {
    fresh: Option<GpuMesh>,
    dried: Option<GpuMesh>,
    stump: Option<GpuMesh>,
    piece: Option<GpuMesh>,
    acid: Option<GpuMesh>,
    piece_len_m: f32,
    piece_thick_m: f32,
}

impl Default for GoreView {
    fn default() -> Self {
        Self::new()
    }
}

impl GoreView {
    /// Reads the piece size from `data/gore.json` (a broken file panics at start, like the other data).
    pub(crate) fn new() -> Self {
        let cfg = GoreConfig::load().unwrap_or_else(|e| panic!("failed to load data/gore.json: {e}"));
        Self {
            fresh: None,
            dried: None,
            stump: None,
            piece: None,
            acid: None,
            piece_len_m: cfg.loose_limb_length_m,
            piece_thick_m: cfg.loose_limb_thick_m,
        }
    }

    /// One batch per kind that has anything to draw this frame.
    pub(crate) fn batches<'a>(&'a mut self, device: &wgpu::Device, d: &GoreDraws) -> Vec<SkinnedBatch<'a>> {
        let (len, thick) = (self.piece_len_m, self.piece_thick_m);
        let mut out = Vec::new();
        if !d.fresh.is_empty() {
            let mesh = self.fresh.get_or_insert_with(|| GpuMesh::new(device, "wound_fresh", &mesh::disc_vertices(mesh::FRESH_COLOR)));
            out.push(SkinnedBatch { lod: 0, mesh, instances: instances(&d.fresh) });
        }
        if !d.dried.is_empty() {
            let mesh = self.dried.get_or_insert_with(|| GpuMesh::new(device, "wound_dried", &mesh::disc_vertices(mesh::DRIED_COLOR)));
            out.push(SkinnedBatch { lod: 0, mesh, instances: instances(&d.dried) });
        }
        if !d.stumps.is_empty() {
            let mesh = self.stump.get_or_insert_with(|| GpuMesh::new(device, "wound_stump", &mesh::disc_vertices(mesh::STUMP_COLOR)));
            out.push(SkinnedBatch { lod: 0, mesh, instances: instances(&d.stumps) });
        }
        if !d.loose.is_empty() {
            let mesh = self.piece.get_or_insert_with(|| GpuMesh::new(device, "limb_piece", &mesh::box_vertices(len, thick, mesh::PIECE_COLOR)));
            out.push(SkinnedBatch { lod: 0, mesh, instances: instances(&d.loose) });
        }
        // V10 Z1: the spitter acid puddles on the ground.
        if !d.acid.is_empty() {
            let mesh = self.acid.get_or_insert_with(|| GpuMesh::new(device, "acid_puddle", &mesh::disc_vertices(mesh::ACID_COLOR)));
            out.push(SkinnedBatch { lod: 0, mesh, instances: instances(&d.acid) });
        }
        out
    }
}

fn instances(matrices: &[Mat4]) -> Vec<SkinInstance> {
    matrices.iter().map(|m| SkinInstance::new(*m, 0)).collect()
}
