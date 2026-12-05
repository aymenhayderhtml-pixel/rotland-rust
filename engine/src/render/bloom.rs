//! Glow (R74): bright parts of the HDR scene, blurred at a quarter of the frame size. The result
//! stays in `target.bloom_a`; the post pass adds it before the tone curve. Off on the Low preset.

use bytemuck::{Pod, Zeroable};

use super::fullscreen;
use crate::gpu::Gpu;
use crate::target::{FrameTarget, SCENE_FORMAT};

const BLOOM_SHADER: &str = include_str!("bloom.wgsl");

/// The threshold uniform (only `x` is used).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
struct BloomUniform {
    threshold: [f32; 4],
}

/// The three glow passes: bright cut, horizontal blur, vertical blur.
pub struct BloomPass {
    down: wgpu::RenderPipeline,
    blur_h: wgpu::RenderPipeline,
    blur_v: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
}

impl BloomPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bloom"),
            entries: &[fullscreen::uniform_entry(0), fullscreen::texture_entry(1, true), fullscreen::sampler_entry(2)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bloom"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = fullscreen::module(device, "bloom", BLOOM_SHADER);
        let make = |entry: &str| fullscreen::pipeline(device, "bloom", &pipeline_layout, &module, entry, SCENE_FORMAT);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bloom params"),
            size: std::mem::size_of::<BloomUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            down: make("down"),
            blur_h: make("blur_h"),
            blur_v: make("blur_v"),
            layout,
            sampler: fullscreen::linear_sampler(device),
            uniform,
        }
    }

    /// Runs the three passes: scene -> bloom_a (bright part), -> bloom_b (blur across), -> bloom_a (blur down).
    pub fn run(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, threshold: f32) {
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&BloomUniform { threshold: [threshold, 0.0, 0.0, 0.0] }));
        let steps = [
            (&self.down, &target.scene, &target.bloom_a, "bloom bright"),
            (&self.blur_h, &target.bloom_a, &target.bloom_b, "bloom blur across"),
            (&self.blur_v, &target.bloom_b, &target.bloom_a, "bloom blur down"),
        ];
        for (pipeline, source, dest, label) in steps {
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bloom"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(source) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            });
            let mut pass = fullscreen::begin(encoder, label, dest);
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threshold_uniform_is_one_vec4() {
        assert_eq!(std::mem::size_of::<BloomUniform>(), 16);
    }

    #[test]
    fn bloom_shader_has_the_three_entry_points() {
        for entry in ["fn down(", "fn blur_h(", "fn blur_v("] {
            assert!(BLOOM_SHADER.contains(entry), "missing {entry}");
        }
    }
}
