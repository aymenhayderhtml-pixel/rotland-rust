//! The post pass (R73, R74): linear HDR scene + glow -> tone curve -> night vision -> 8-bit frame.
//! The curves live in `post.wgsl` (CPU copies in `curves.rs`). Glow (`bloom.rs`) and smooth edges
//! (`fxaa.rs`) run before and after this pass when the settings ask for them.

use bytemuck::{Pod, Zeroable};

use super::bloom::BloomPass;
use super::curves::{self, Curve};
use super::fullscreen;
use super::fxaa::{FxaaPass, FxaaUniform};
use crate::gpu::Gpu;
use crate::target::{FrameTarget, COLOR_FORMAT};

const POST_SHADER: &str = include_str!("post.wgsl");

/// Per-frame settings for the post pass. Night vision is off when `nvg[0]` is 0.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct PostParams {
    /// x: strength 0..1, y: gain, z: noise, w: time (noise seed).
    pub nvg: [f32; 4],
    /// rgb: linear night-vision tint.
    pub nvg_tint: [f32; 4],
    /// x: curve (0 filmic, 1 ACES, 2 AgX), y: exposure, z: glow strength (set by `PostPass::draw`).
    pub look: [f32; 4],
    /// AgX inset matrix as WGSL `mat3x3` columns (each column is 3 floats + 1 pad).
    pub inset: [[f32; 4]; 3],
    /// AgX outset matrix (the inverse of the inset), same layout.
    pub outset: [[f32; 4]; 3],
}

/// Turns a row-major 3x3 matrix into the padded column layout the shader reads.
fn columns(m: &[[f32; 3]; 3]) -> [[f32; 4]; 3] {
    std::array::from_fn(|c| [m[0][c], m[1][c], m[2][c], 0.0])
}

impl Default for PostParams {
    /// Night vision off, filmic curve at exposure 1, AgX matrices (used only by the AgX curve).
    fn default() -> Self {
        Self {
            nvg: [0.0; 4],
            nvg_tint: [0.0; 4],
            look: [Curve::Filmic.index(), 1.0, 0.0, 0.0],
            inset: columns(&curves::AGX_INSET),
            outset: columns(&curves::agx_outset()),
        }
    }
}

impl PostParams {
    /// Night vision on at `strength` (0..1). Other values come from the boosts data file.
    pub fn night_vision(strength: f32, gain: f32, noise: f32, time: f32, tint: [f32; 3]) -> Self {
        Self {
            nvg: [strength, gain, noise, time],
            nvg_tint: [tint[0], tint[1], tint[2], 1.0],
            ..Self::default()
        }
    }

    /// The same parameters with the tone curve and its exposure set (from `data/post_look.json`).
    pub fn with_curve(mut self, curve: Curve, exposure: f32) -> Self {
        self.look[0] = curve.index();
        self.look[1] = exposure;
        self
    }
}

/// The glow settings for one frame: bright cut and strength (both from `data/post_look.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub threshold: f32,
    pub strength: f32,
}

/// What the frame's post work includes. `glow: None` skips the glow passes (Low preset);
/// `fxaa: None` skips the edge filter (setting off).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PostOptions {
    pub glow: Option<Glow>,
    pub fxaa: Option<FxaaUniform>,
}

fn build_pipeline(device: &wgpu::Device, layout: &wgpu::PipelineLayout, source: &str) -> wgpu::RenderPipeline {
    let module = fullscreen::module(device, "post", source);
    fullscreen::pipeline(device, "post", layout, &module, "fs", COLOR_FORMAT)
}

/// The pass itself: one pipeline, one uniform buffer, plus the glow and edge passes. Build it once.
pub struct PostPass {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    glow: BloomPass,
    fxaa: FxaaPass,
}

impl PostPass {
    pub fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("post"),
            entries: &[
                fullscreen::uniform_entry(0),
                fullscreen::texture_entry(1, false),
                fullscreen::texture_entry(2, true),
                fullscreen::sampler_entry(3),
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
        Self {
            pipeline,
            layout,
            pipeline_layout,
            uniform,
            sampler: fullscreen::linear_sampler(device),
            glow: BloomPass::new(device),
            fxaa: FxaaPass::new(device),
        }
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

    /// Runs the frame's post work: glow (if on), the curve into `target.color` (or `target.ldr` when
    /// FXAA runs), then FXAA into `target.color`. Runs once per frame.
    pub fn draw(&self, gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, params: &PostParams, options: &PostOptions) {
        let mut p = *params;
        p.look[2] = 0.0;
        if let Some(glow) = options.glow {
            p.look[2] = glow.strength;
            self.glow.run(gpu, target, encoder, glow.threshold);
        }
        gpu.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&p));
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("post"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&target.scene) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&target.bloom_a) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        let dest = if options.fxaa.is_some() { &target.ldr } else { &target.color };
        let mut pass = fullscreen::begin(encoder, "post", dest);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &bind, &[]);
        pass.draw(0..3, 0..1);
        drop(pass);
        if let Some(fxaa) = options.fxaa {
            self.fxaa.draw(gpu, target, encoder, fxaa);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_vision_params_keep_their_order() {
        let p = PostParams::night_vision(0.5, 2.0, 0.1, 3.0, [0.35, 1.0, 0.45]);
        assert_eq!(p.nvg, [0.5, 2.0, 0.1, 3.0]);
        assert_eq!(p.nvg_tint[1], 1.0);
        assert_eq!(PostParams::default().nvg[0], 0.0, "night vision is off by default");
    }

    #[test]
    fn with_curve_sets_the_index_and_exposure() {
        let p = PostParams::default().with_curve(Curve::Aces, 1.675);
        assert_eq!(p.look[0], 1.0);
        assert_eq!(p.look[1], 1.675);
        assert_eq!(PostParams::default().with_curve(Curve::Agx, 1.0).look[0], 2.0);
    }

    #[test]
    fn default_matrices_are_inverse_of_each_other() {
        let p = PostParams::default();
        // inset * outset = identity (column layout: column c, row r is at [c][r]).
        for c in 0..3 {
            for r in 0..3 {
                let mut dot = 0.0;
                for k in 0..3 {
                    dot += p.inset[k][r] * p.outset[c][k];
                }
                let want = if r == c { 1.0 } else { 0.0 };
                assert!((dot - want).abs() < 1e-4, "inset*outset[{r}][{c}] = {dot}");
            }
        }
    }

    #[test]
    fn the_shader_has_one_filmic_and_no_other_tonemap() {
        assert_eq!(POST_SHADER.matches("fn filmic(").count(), 1);
        assert!(POST_SHADER.contains("textureLoad"));
        assert!(POST_SHADER.contains("fn agx("));
        assert!(POST_SHADER.contains("fn aces("));
    }
}
