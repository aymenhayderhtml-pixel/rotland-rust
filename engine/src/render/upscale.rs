//! Upscale for render scales below 1 (R75): the frame is drawn at a lower size, then two full-screen
//! passes (`upscale.wgsl`) make it window size: `easu` (Catmull-Rom) into `target.up.easu`, then `rcas`
//! (sharpen) into `target.up.out`. The egui HUD is drawn after this on the window-size image, so it
//! stays sharp. Settings come from `data/upscale.json` (sharpness in stops, passed in by the game).

use bytemuck::{Pod, Zeroable};

use super::fullscreen;
use crate::gpu::Gpu;
use crate::target::{FrameTarget, COLOR_FORMAT};

const UPSCALE_SHADER: &str = include_str!("upscale.wgsl");

/// The uniform both passes read: source and output sizes in texels, and the sharpness weight.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct UpscaleUniform {
    /// xy: source size (texels), zw: output size (texels).
    pub src_size: [f32; 4],
    /// x: sharpness weight (RCAS), yzw unused.
    pub sharp: [f32; 4],
}

impl UpscaleUniform {
    pub fn new(src: (u32, u32), out: (u32, u32), sharpness_stops: f32) -> Self {
        Self {
            src_size: [src.0 as f32, src.1 as f32, out.0 as f32, out.1 as f32],
            sharp: [sharpness_weight(sharpness_stops), 0.0, 0.0, 0.0],
        }
    }
}

/// Sharpness in stops (0 = sharpest, larger = softer) to the weight the sharpen pass multiplies by.
pub fn sharpness_weight(stops: f32) -> f32 {
    2.0_f32.powf(-stops.max(0.0))
}

pub struct Upscaler {
    easu: wgpu::RenderPipeline,
    rcas: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    easu_uniform: wgpu::Buffer,
    rcas_uniform: wgpu::Buffer,
}

impl Upscaler {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("upscale"),
            entries: &[fullscreen::uniform_entry(0), fullscreen::texture_entry(1, false)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("upscale"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let module = fullscreen::module(device, "upscale", UPSCALE_SHADER);
        let easu = fullscreen::pipeline(device, "upscale easu", &pipeline_layout, &module, "easu", COLOR_FORMAT);
        let rcas = fullscreen::pipeline(device, "upscale rcas", &pipeline_layout, &module, "rcas", COLOR_FORMAT);
        let make_buffer = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: std::mem::size_of::<UpscaleUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Self {
            easu,
            rcas,
            layout,
            easu_uniform: make_buffer("upscale easu params"),
            rcas_uniform: make_buffer("upscale rcas params"),
        }
    }

    /// Runs both passes when the frame is smaller than the window; does nothing otherwise.
    pub fn draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, sharpness_stops: f32) {
        let Some(images) = target.upscale.as_ref() else { return };
        let (out_w, out_h) = target.out_size();
        let src = (target.width, target.height);
        let params = UpscaleUniform::new(src, (out_w, out_h), sharpness_stops);
        let sharp_only = UpscaleUniform::new((out_w, out_h), (out_w, out_h), sharpness_stops);
        gpu.queue.write_buffer(&self.easu_uniform, 0, bytemuck::bytes_of(&params));
        gpu.queue.write_buffer(&self.rcas_uniform, 0, bytemuck::bytes_of(&sharp_only));
        let bind = |uniform: &wgpu::Buffer, view: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("upscale"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                ],
            })
        };
        let easu_bind = bind(&self.easu_uniform, &target.color);
        {
            let mut pass = fullscreen::begin(encoder, "upscale easu", &images.easu);
            pass.set_pipeline(&self.easu);
            pass.set_bind_group(0, &easu_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        let rcas_bind = bind(&self.rcas_uniform, &images.easu);
        let mut pass = fullscreen::begin(encoder, "upscale rcas", &images.out);
        pass.set_pipeline(&self.rcas);
        pass.set_bind_group(0, &rcas_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_is_two_vec4() {
        assert_eq!(std::mem::size_of::<UpscaleUniform>(), 32);
    }

    #[test]
    fn sharpness_weight_halves_per_stop() {
        assert!((sharpness_weight(0.0) - 1.0).abs() < 1e-6);
        assert!((sharpness_weight(1.0) - 0.5).abs() < 1e-6);
        assert!((sharpness_weight(-3.0) - 1.0).abs() < 1e-6, "negative stops are treated as 0");
    }

    #[test]
    fn uniform_carries_both_sizes() {
        let u = UpscaleUniform::new((576, 324), (960, 540), 0.2);
        assert_eq!(u.src_size, [576.0, 324.0, 960.0, 540.0]);
        assert!(u.sharp[0] > 0.8 && u.sharp[0] < 1.0);
    }

    #[test]
    fn shader_has_both_passes_and_no_sampler() {
        assert!(UPSCALE_SHADER.contains("fn easu("));
        assert!(UPSCALE_SHADER.contains("fn rcas("));
        assert!(UPSCALE_SHADER.contains("textureLoad"));
        assert!(!UPSCALE_SHADER.contains("sampler"));
    }
}
