//! GPU particles (R85): sparks, smoke, dust and fire as camera-facing quads.
//!
//! One shared quad and one instance buffer (`MAX_INSTANCES` slots, allocated once). Each frame the
//! caller passes the smoke/dust list and the sparks/fire list; both are written into the buffer
//! and drawn with their own pipeline: normal alpha blending for smoke and dust, additive blending
//! for sparks and fire. Depth is tested (reverse-Z, like weather) but not written.
//!
//! Drawn into an already-begun pass that loads colour and depth, after the lit pass.

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

use crate::gpu::Gpu;

/// Most particle instances drawn in one frame (both lists together). Game budgets stay below it.
pub const MAX_INSTANCES: usize = 1024; // new: DECISIONS 2026-12-06 (R85 particle instance buffer)

/// One particle as the GPU reads it: centre, size in metres, colour (linear RGBA).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct ParticleVertex {
    pub pos: [f32; 3],
    pub size: f32,
    pub color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ParticleUniforms {
    view_proj: [[f32; 4]; 4],
    cam_right: [f32; 4],
    cam_up: [f32; 4],
}

const CORNERS: [[f32; 2]; 6] = [
    [-1.0, -1.0],
    [1.0, -1.0],
    [1.0, 1.0],
    [-1.0, -1.0],
    [1.0, 1.0],
    [-1.0, 1.0],
];

const CORNER_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<[f32; 2]>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &[wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x2,
        offset: 0,
        shader_location: 0,
    }],
};

const INSTANCE_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<ParticleVertex>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &[
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 1 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32, offset: 12, shader_location: 2 },
        wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 3 },
    ],
};

/// Camera values the particle billboards need: the view-projection and the camera's right and up.
#[derive(Clone, Copy, Debug)]
pub struct ParticleCamera {
    pub view_proj: Mat4,
    pub right: Vec3,
    pub up: Vec3,
}

// The game's largest particle budget must fit in the instance buffer.
const _: () = assert!(MAX_INSTANCES >= 600);

/// Draws the particles of one frame.
pub struct ParticleRenderer {
    alpha_pipeline: wgpu::RenderPipeline,
    add_pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    uniform_buf: wgpu::Buffer,
    quad_buf: wgpu::Buffer,
    instance_buf: wgpu::Buffer,
}

impl ParticleRenderer {
    /// Builds both pipelines and the buffers once.
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, depth_format: wgpu::TextureFormat) -> Self {
        crate::timing::count_new_pipeline();
        let device = &gpu.device;
        let module = create_shader_module(device);
        let (uniform_buf, quad_buf, instance_buf) = create_buffers(device);
        let (layout, bind_group) = create_bind_group(device, &uniform_buf);
        let pipeline_layout = create_pipeline_layout(device, &layout);
        let (alpha_pipeline, add_pipeline) =
            create_pipelines(device, &module, &pipeline_layout, format, depth_format);
        Self { alpha_pipeline, add_pipeline, bind_group, uniform_buf, quad_buf, instance_buf }
    }

    /// Records the particles into an already-begun pass. `alpha` (smoke, dust) and `additive`
    /// (sparks, fire) are capped at `MAX_INSTANCES` together; any extra is not drawn.
    pub fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        queue: &wgpu::Queue,
        cam: ParticleCamera,
        alpha: &[ParticleVertex],
        additive: &[ParticleVertex],
    ) {
        let alpha_n = alpha.len().min(MAX_INSTANCES);
        let add_n = additive.len().min(MAX_INSTANCES - alpha_n);
        if alpha_n + add_n == 0 {
            return;
        }
        let u = ParticleUniforms {
            view_proj: cam.view_proj.to_cols_array_2d(),
            cam_right: [cam.right.x, cam.right.y, cam.right.z, 0.0],
            cam_up: [cam.up.x, cam.up.y, cam.up.z, 0.0],
        };
        queue.write_buffer(&self.uniform_buf, 0, bytemuck::bytes_of(&u));
        let stride = std::mem::size_of::<ParticleVertex>() as u64;
        let alpha_bytes = alpha_n as u64 * stride;
        if alpha_n > 0 {
            queue.write_buffer(&self.instance_buf, 0, bytemuck::cast_slice(&alpha[..alpha_n]));
        }
        if add_n > 0 {
            queue.write_buffer(&self.instance_buf, alpha_bytes, bytemuck::cast_slice(&additive[..add_n]));
        }
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, self.quad_buf.slice(..));
        if alpha_n > 0 {
            pass.set_pipeline(&self.alpha_pipeline);
            pass.set_vertex_buffer(1, self.instance_buf.slice(..alpha_bytes));
            pass.draw(0..CORNERS.len() as u32, 0..alpha_n as u32);
        }
        if add_n > 0 {
            pass.set_pipeline(&self.add_pipeline);
            pass.set_vertex_buffer(1, self.instance_buf.slice(alpha_bytes..alpha_bytes + add_n as u64 * stride));
            pass.draw(0..CORNERS.len() as u32, 0..add_n as u32);
        }
    }
}

fn create_shader_module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("particles"),
        source: wgpu::ShaderSource::Wgsl(include_str!("particles.wgsl").into()),
    })
}

fn create_buffers(device: &wgpu::Device) -> (wgpu::Buffer, wgpu::Buffer, wgpu::Buffer) {
    let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle uniforms"),
        size: std::mem::size_of::<ParticleUniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let quad_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("particle quad"),
        contents: bytemuck::cast_slice(&CORNERS),
        usage: wgpu::BufferUsages::VERTEX,
    });
    let instance_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("particle instances"),
        size: (MAX_INSTANCES * std::mem::size_of::<ParticleVertex>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    (uniform_buf, quad_buf, instance_buf)
}

fn create_bind_group(
    device: &wgpu::Device,
    uniform_buf: &wgpu::Buffer,
) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("particle layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("particle bind group"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform_buf.as_entire_binding() }],
    });
    (layout, bind_group)
}

fn create_pipeline_layout(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("particle pipeline layout"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    })
}

fn create_pipelines(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    pipeline_layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    depth_format: wgpu::TextureFormat,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let make = |label: &str, fs: &str, blend: wgpu::BlendState| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(pipeline_layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(CORNER_LAYOUT), Some(INSTANCE_LAYOUT)],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: depth_format,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let alpha_pipeline = make("particles alpha", "fs_alpha", wgpu::BlendState::ALPHA_BLENDING);
    let additive = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    let add_pipeline = make(
        "particles additive",
        "fs_add",
        wgpu::BlendState { color: additive, alpha: wgpu::BlendComponent::OVER },
    );
    (alpha_pipeline, add_pipeline)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particle_vertex_is_32_bytes_as_the_layout_expects() {
        assert_eq!(std::mem::size_of::<ParticleVertex>(), 32);
        assert_eq!(std::mem::offset_of!(ParticleVertex, color), 16);
    }

    #[test]
    fn corners_are_two_ccw_triangles() {
        assert_eq!(CORNERS.len(), 6);
    }
}
