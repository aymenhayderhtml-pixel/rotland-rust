//! Smooth edges (R74): one full-screen pass from the 8-bit post output (`target.ldr`) to the frame
//! (`target.color`), so the menus and HUD drawn after it stay sharp. On/off comes from the graphics
//! settings; the numbers come from `data/post_look.json` (fxaa section) through `PostOptions`.

use bytemuck::{Pod, Zeroable};

use super::fullscreen;
use crate::gpu::Gpu;
use crate::target::{FrameTarget, COLOR_FORMAT};

const FXAA_SHADER: &str = include_str!("fxaa.wgsl");

/// The FXAA settings uniform: `x` absolute edge threshold, `y` relative threshold, `z` blend.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct FxaaUniform {
    pub params: [f32; 4],
}

pub struct FxaaPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
}

impl FxaaPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fxaa"),
            entries: &[fullscreen::uniform_entry(0), fullscreen::texture_entry(1, false)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("fxaa"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = fullscreen::module(device, "fxaa", FXAA_SHADER);
        let pipeline = fullscreen::pipeline(device, "fxaa", &pipeline_layout, &module, "fs", COLOR_FORMAT);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("fxaa params"),
            size: std::mem::size_of::<FxaaUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { pipeline, layout, uniform }
    }

    /// Reads `target.ldr` and writes `target.color`.
    pub fn draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, params: FxaaUniform) {
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fxaa"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&target.ldr) },
            ],
        });
        let mut pass = fullscreen::begin(encoder, "fxaa", &target.color);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fxaa_uniform_is_one_vec4() {
        assert_eq!(std::mem::size_of::<FxaaUniform>(), 16);
    }

    #[test]
    fn fxaa_shader_reads_the_settings_it_is_given() {
        assert!(FXAA_SHADER.contains("fx.params.z"));
        assert!(FXAA_SHADER.contains("fn fs("));
    }
}
