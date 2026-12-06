use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct PatchKey {
    pub(super) min_x: u32,
    pub(super) min_z: u32,
    pub(super) max_x: u32,
    pub(super) max_z: u32,
    pub(super) level: u32,
}

impl PatchKey {
    pub(super) fn from_patch(p: &WaterPatch) -> Self {
        Self {
            min_x: p.min.x.to_bits(),
            min_z: p.min.y.to_bits(),
            max_x: p.max.x.to_bits(),
            max_z: p.max.y.to_bits(),
            level: p.level.to_bits(),
        }
    }
}

pub(super) struct CachedMesh {
    pub(super) buffer: wgpu::Buffer,
    pub(super) vertex_count: u32,
}

pub(super) struct DepthCopy {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) texture: wgpu::Texture,
    pub(super) bind_group: wgpu::BindGroup,
}
