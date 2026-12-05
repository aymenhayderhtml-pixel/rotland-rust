//! Records the draw calls of the sun shadow pass and the world pass: static items and instanced batches.

use super::*;

impl LitRenderer {
    /// Records static items into a pass. Returns (draw calls, triangles).
    pub(super) fn record_items(
        &self,
        pass: &mut wgpu::RenderPass,
        items: &[DrawItem],
        visible: &[usize],
        mesh_pipe: &wgpu::RenderPipeline,
        scene: &wgpu::BindGroup,
    ) -> (u32, u64) {
        let (mut draws, mut triangles) = (0u32, 0u64);
        pass.set_pipeline(mesh_pipe);
        pass.set_bind_group(0, scene, &[]);
        for &i in visible {
            let d = &items[i];
            pass.set_bind_group(1, &self.draw_bind, &[(i as u64 * DRAW_STRIDE) as u32]);
            pass.set_vertex_buffer(0, d.mesh.vertices.slice(..));
            pass.draw(0..d.mesh.vertex_count, 0..1);
            draws += 1;
            triangles += d.mesh.vertex_count as u64 / 3;
        }
        (draws, triangles)
    }

    /// Records instanced ranges into a pass without per-frame batch splitting allocations.
    pub(super) fn record_skinned_ranges(
        &self,
        pass: &mut wgpu::RenderPass,
        instanced: &[SkinnedBatch],
        ranges: &[(usize, u32, u32)],
        skin_pipe: &wgpu::RenderPipeline,
        scene: &wgpu::BindGroup,
    ) -> (u32, u64) {
        let (mut draws, mut triangles) = (0u32, 0u64);
        if !ranges.is_empty() {
            pass.set_pipeline(skin_pipe);
            pass.set_bind_group(0, scene, &[]);
            pass.set_bind_group(2, &self.bones_bind, &[]);
            pass.set_vertex_buffer(1, self.instances.buffer.slice(..));
            for &(idx, first, count) in ranges {
                let b = &instanced[idx];
                pass.set_vertex_buffer(0, b.mesh.vertices.slice(..));
                pass.draw(0..b.mesh.vertex_count, first..first + count);
                draws += 1;
                triangles += (b.mesh.vertex_count / 3) as u64 * count as u64;
            }
        }
        (draws, triangles)
    }

    /// Records instanced batches into a pass. Returns (draw calls, triangles).
    pub(super) fn record_skinned(
        &self,
        pass: &mut wgpu::RenderPass,
        skinned: &[SkinnedBatch],
        first_instance: u32,
        skin_pipe: &wgpu::RenderPipeline,
        scene: &wgpu::BindGroup,
    ) -> (u32, u64) {
        let (mut draws, mut triangles) = (0u32, 0u64);
        if skinned.iter().any(|b| !b.instances.is_empty()) {
            pass.set_pipeline(skin_pipe);
            pass.set_bind_group(0, scene, &[]);
            pass.set_bind_group(2, &self.bones_bind, &[]);
            pass.set_vertex_buffer(1, self.instances.buffer.slice(..));
            let mut first = first_instance;
            for b in skinned {
                let count = b.instances.len() as u32;
                if count > 0 {
                    pass.set_vertex_buffer(0, b.mesh.vertices.slice(..));
                    pass.draw(0..b.mesh.vertex_count, first..first + count);
                    draws += 1;
                    triangles += (b.mesh.vertex_count / 3) as u64 * count as u64;
                }
                first += count;
            }
        }
        (draws, triangles)
    }
}
