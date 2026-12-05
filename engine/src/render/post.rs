//! The one post pass (R73): linear HDR scene -> 8-bit frame with the filmic curve and night vision.
//! The curve lives only in `post.wgsl`; `filmic` below is a CPU copy for the unit tests.

use bytemuck::{Pod, Zeroable};

use crate::gpu::Gpu;
use crate::target::{FrameTarget, COLOR_FORMAT};

const POST_SHADER: &str = include_str!("post.wgsl");

/// Per-frame settings for the post pass. Night vision is off when `nvg[0]` is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct PostParams {
    /// x: strength 0..1, y: gain, z: noise, w: time (noise seed).
    pub nvg: [f32; 4],
    /// rgb: linear night-vision tint.
    pub nvg_tint: [f32; 4],
}

impl PostParams {
    /// Night vision on at `strength` (0..1). Other values come from the boosts data file.
    pub fn night_vision(strength: f32, gain: f32, noise: f32, time: f32, tint: [f32; 3]) -> Self {
        Self {
            nvg: [strength, gain, noise, time],
            nvg_tint: [tint[0], tint[1], tint[2], 1.0],
        }
    }
}

/// The filmic curve's shoulder value at `c` before normalising (Godot 4 `tonemap_filmic`).
fn filmic_curve(c: f32) -> f32 {
    let (a, b, cc, d, e, f) = (0.22 * 4.0, 0.30 * 2.0, 0.10, 0.20, 0.01, 0.30);
    ((c * (a * c + cc * b) + d * e) / (c * (a * c + b) + d * f)) - e / f
}

/// CPU copy of the shader's `filmic` with white = 1 (linear in, linear out, before the sRGB step).
pub fn filmic(c: f32) -> f32 {
    filmic_curve(c) / filmic_curve(1.0)
}

fn build_pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, source: &str) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("post"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("post"),
        layout: Some(layout),
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(COLOR_FORMAT.into())],
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// The pass itself: one pipeline, one uniform buffer. Build it once (it does not depend on the window size).
pub struct PostPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    uniform: wgpu::Buffer,
}

impl PostPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("post"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = build_pipeline(device, &pipeline_layout, POST_SHADER);
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("post params"),
            size: std::mem::size_of::<PostParams>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { pipeline, layout, pipeline_layout, uniform }
    }

    /// Hot reload (R73): builds the pass again from `source` (the shader text). If the new text does
    /// not compile, returns the error and keeps the current pass.
    pub fn reload(&mut self, device: &wgpu::Device, source: &str) -> Result<(), String> {
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let pipeline = build_pipeline(device, &self.pipeline_layout, source);
        match pollster::block_on(scope.pop()) {
            Some(err) => Err(err.to_string()),
            None => {
                self.pipeline = pipeline;
                Ok(())
            }
        }
    }

    /// Reads `target.scene` (HDR) and writes `target.color` (the 8-bit frame). Runs once per frame.
    pub fn draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, params: &PostParams) {
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(params));
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&target.scene) },
            ],
        });
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.color,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filmic_is_zero_at_zero_and_one_at_white() {
        assert!(filmic(0.0).abs() < 1e-6);
        assert!((filmic(1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn filmic_rises_and_stays_below_a_big_value() {
        let mut last = -1.0;
        for i in 0..=40 {
            let v = filmic(i as f32 * 0.1);
            assert!(v >= last, "filmic must not fall at {}", i);
            last = v;
        }
        // Today's curve is not capped at 1 (the 8-bit target clamps): 4.0 maps to about 1.44.
        assert!((filmic(4.0) - 1.4395).abs() < 0.01, "bright value moved: {}", filmic(4.0));
    }

    #[test]
    fn filmic_matches_a_known_mid_grey() {
        // Today's curve lifts mid grey (0.18) to about 0.306; this pins it so a change shows up.
        let v = filmic(0.18);
        assert!((v - 0.3059).abs() < 0.001, "mid grey moved: {}", v);
    }

    #[test]
    fn night_vision_params_keep_their_order() {
        let p = PostParams::night_vision(0.5, 2.0, 0.1, 3.0, [0.35, 1.0, 0.45]);
        assert_eq!(p.nvg, [0.5, 2.0, 0.1, 3.0]);
        assert_eq!(p.nvg_tint[1], 1.0);
        assert_eq!(PostParams::default().nvg[0], 0.0, "night vision is off by default");
    }

    #[test]
    fn the_shader_has_one_filmic_and_no_other_tonemap() {
        assert_eq!(POST_SHADER.matches("fn filmic(").count(), 1);
        assert!(POST_SHADER.contains("textureLoad"));
    }
}
