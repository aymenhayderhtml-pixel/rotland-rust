//! GPU side of the boat lid (R50-11): a depth-only draw of the lid triangles, run after the solid
//! objects and before the water. One small draw call, no colour written.

use std::sync::Mutex;

use engine::render::Camera;
use engine::{FrameTarget, Gpu};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt;

const SHADER: &str = include_str!("boat_lid.wgsl");

struct LidPass {
    pipeline: wgpu::RenderPipeline,
    uniform_buf: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

static LID_PASS: Mutex<Option<LidPass>> = Mutex::new(None);

impl LidPass {
    fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("boat lid"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let uniform_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("boat lid uniforms"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("boat lid layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("boat lid bind group"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buf.as_entire_binding(),
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("boat lid pipeline layout"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("boat lid pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 12,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x3,
                        offset: 0,
                        shader_location: 0,
                    }],
                })],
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
            // Reverse-Z like the rest of the scene: the lid is written where it is nearer than what is behind it.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: engine::gpu::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            uniform_buf,
            bind_group,
        }
    }
}

fn f32_bytes(values: impl Iterator<Item = f32>) -> Vec<u8> {
    values.flat_map(|v| v.to_ne_bytes()).collect()
}

/// Draws the lid triangles (three positions each) as depth only. Does nothing for an empty list.
pub fn draw(gpu: &Gpu, target: &FrameTarget, encoder: &mut wgpu::CommandEncoder, camera: &Camera, tris: &[Vec3]) {
    if tris.is_empty() {
        return;
    }
    let mut guard = match LID_PASS.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };
    let pass = guard.get_or_insert_with(|| LidPass::new(gpu));
    let view_proj: Mat4 = camera.view_proj(target.aspect());
    gpu.queue
        .write_buffer(&pass.uniform_buf, 0, &f32_bytes(view_proj.to_cols_array().into_iter()));
    let vertices = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("boat lid vertices"),
        contents: &f32_bytes(tris.iter().flat_map(|p| [p.x, p.y, p.z])),
        usage: wgpu::BufferUsages::VERTEX,
    });

    let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("boat lid"),
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &target.depth,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    rp.set_pipeline(&pass.pipeline);
    rp.set_bind_group(0, &pass.bind_group, &[]);
    rp.set_vertex_buffer(0, vertices.slice(..));
    rp.draw(0..tris.len() as u32, 0..1);
}
