//! Drawing for particles (R85): its own pass after the weather, loading colour and depth.

use engine::gpu::Gpu;
use engine::render::particles::{ParticleCamera, ParticleRenderer};
use engine::render::Camera;
use engine::target::FrameTarget;
use glam::Vec3;

use super::ParticleFx;

impl ParticleFx {
    /// Draws every live particle into the scene target. Nothing is recorded when the pool is empty.
    pub fn draw(&mut self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera) {
        if self.live() == 0 && self.war_alpha.is_empty() && self.war_add.is_empty() {
            return;
        }
        self.fill_lists();
        let renderer: &ParticleRenderer = self.renderer.get_or_insert_with(|| {
            ParticleRenderer::new(gpu, engine::target::SCENE_FORMAT, engine::gpu::DEPTH_FORMAT)
        });
        let forward = camera.forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward).normalize_or_zero();
        let view_proj = camera.view_proj(target.aspect());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("particles"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.scene,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let cam = ParticleCamera { view_proj, right, up };
        renderer.draw(&mut pass, &gpu.queue, cam, &self.alpha, &self.additive);
    }
}
