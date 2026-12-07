use super::*;

/// Renders water surfaces with alpha blending and depth testing (depth write disabled).
pub struct WaterRenderer {
    pub(super) pipeline: wgpu::RenderPipeline,
    pub(super) bind_group_layout: wgpu::BindGroupLayout,
    pub(super) uniform_buf: wgpu::Buffer,
    pub(super) depth_copy: Option<DepthCopy>,
    pub(super) cache: HashMap<PatchKey, CachedMesh>,
    pub(super) custom_cache: HashMap<u64, CachedMesh>,
    pub style: WaterStyle,
}

impl WaterRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        Self::with_style(gpu, WaterStyle::default())
    }

    pub fn with_style(gpu: &Gpu, style: WaterStyle) -> Self {
        crate::timing::count_new_pipeline();
        let device = &gpu.device;
        let module = create_shader_module(device);
        let uniform_buf = create_uniform_buffer(device);
        let bind_group_layout = create_bind_group_layout(device);
        let pipeline_layout = create_pipeline_layout(device, &bind_group_layout);
        let pipeline = create_pipeline(device, &module, &pipeline_layout);

        Self {
            pipeline,
            bind_group_layout,
            uniform_buf,
            depth_copy: None,
            cache: HashMap::new(),
            custom_cache: HashMap::new(),
            style,
        }
    }

    /// Draws all visible water patches in a separate pass after the opaque scene.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        light: &Lighting,
        time: f32,
        patches: &[WaterPatch],
    ) {
        self.draw_all(gpu, target, encoder, camera, light, time, patches, None);
    }

    /// Draws all visible water patches and an optional custom water mesh (still water) in a single pass.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_all(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        light: &Lighting,
        time: f32,
        patches: &[WaterPatch],
        custom_mesh: Option<(u64, (Vec3, Vec3), &[Vec3])>,
    ) {
        let converted: Option<(u64, (Vec3, Vec3), Vec<WaterVertex>)> = custom_mesh.map(|(k, aabb, verts)| {
            let v = verts.iter().map(|&p| WaterVertex::still(p)).collect();
            (k, aabb, v)
        });
        let custom_ref = converted.as_ref().map(|(k, aabb, v)| (*k, *aabb, v.as_slice()));
        self.draw_all_with_flow(gpu, target, encoder, camera, light, time, patches, custom_ref);
    }

    /// Draws all visible water patches and an optional custom water mesh with per-vertex flow vectors.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_all_with_flow(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        light: &Lighting,
        time: f32,
        patches: &[WaterPatch],
        custom_mesh: Option<(u64, (Vec3, Vec3), &[WaterVertex])>,
    ) {
        let view_proj = camera.view_proj(target.aspect());
        let frustum = Frustum::from_view_proj(&view_proj);
        let visible_indices = self.visible_patch_indices(&frustum, patches);
        let custom_visible = self.custom_mesh_visible(&frustum, custom_mesh);

        if visible_indices.is_empty() && !custom_visible {
            return;
        }

        self.write_uniforms(gpu, camera, light, view_proj, time);
        self.ensure_depth_copy(gpu, target);
        if let Some(dc) = &self.depth_copy {
            encoder.copy_texture_to_texture(
                target.depth_texture.as_image_copy(),
                dc.texture.as_image_copy(),
                wgpu::Extent3d {
                    width: target.width,
                    height: target.height,
                    depth_or_array_layers: 1,
                },
            );
        }

        self.cache_visible_patches(gpu, patches, &visible_indices);
        self.cache_custom_mesh(gpu, custom_mesh, custom_visible);

        let Some(dc) = &self.depth_copy else {
            return;
        };

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("water"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.scene,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &dc.bind_group, &[]);
        self.draw_cached_meshes(&mut pass, patches, &visible_indices, custom_mesh, custom_visible);
    }

    /// Indices of the water patches inside the camera frustum.
    fn visible_patch_indices(&self, frustum: &Frustum, patches: &[WaterPatch]) -> Vec<usize> {
        (0..patches.len())
            .filter(|&i| water_patch_visible(frustum, &patches[i], self.style.wave_amplitude))
            .collect()
    }

    /// Whether the optional custom water mesh is non-empty and inside the frustum.
    fn custom_mesh_visible(
        &self,
        frustum: &Frustum,
        custom_mesh: Option<(u64, (Vec3, Vec3), &[WaterVertex])>,
    ) -> bool {
        if let Some((_, aabb, verts)) = custom_mesh {
            let margin = self.style.wave_amplitude.max(0.1);
            let aabb_min = Vec3::new(aabb.0.x, aabb.0.y - margin, aabb.0.z);
            let aabb_max = Vec3::new(aabb.1.x, aabb.1.y + margin, aabb.1.z);
            !verts.is_empty() && frustum.intersects_aabb(aabb_min, aabb_max)
        } else {
            false
        }
    }

    /// Ensures meshes for all visible patches are cached on GPU.
    fn cache_visible_patches(&mut self, gpu: &Gpu, patches: &[WaterPatch], visible_indices: &[usize]) {
        for &i in visible_indices {
            let p = &patches[i];
            let key = PatchKey::from_patch(p);
            if let std::collections::hash_map::Entry::Vacant(slot) = self.cache.entry(key) {
                let verts = build_water_grid(p);
                let raw: Vec<WaterVertex> = verts.iter().map(|&v| WaterVertex::still(v)).collect();
                let buf = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("water patch"),
                    contents: bytemuck::cast_slice(&raw),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                slot.insert(CachedMesh {
                    buffer: buf,
                    vertex_count: verts.len() as u32,
                });
            }
        }
    }

    /// Ensures the optional custom mesh is cached on GPU.
    fn cache_custom_mesh(
        &mut self,
        gpu: &Gpu,
        custom_mesh: Option<(u64, (Vec3, Vec3), &[WaterVertex])>,
        custom_visible: bool,
    ) {
        if custom_visible
            && let Some((mesh_key, _, verts)) = custom_mesh
            && let std::collections::hash_map::Entry::Vacant(slot) = self.custom_cache.entry(mesh_key)
        {
            let buf = gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("custom water mesh"),
                contents: bytemuck::cast_slice(verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
            slot.insert(CachedMesh {
                buffer: buf,
                vertex_count: verts.len() as u32,
            });
        }
    }

    /// Draws every cached visible patch and the optional custom mesh.
    fn draw_cached_meshes(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        patches: &[WaterPatch],
        visible_indices: &[usize],
        custom_mesh: Option<(u64, (Vec3, Vec3), &[WaterVertex])>,
        custom_visible: bool,
    ) {
        for &i in visible_indices {
            let key = PatchKey::from_patch(&patches[i]);
            if let Some(mesh) = self.cache.get(&key) {
                pass.set_vertex_buffer(0, mesh.buffer.slice(..));
                pass.draw(0..mesh.vertex_count, 0..1);
            }
        }
        if custom_visible
            && let Some((mesh_key, _, _)) = custom_mesh
            && let Some(mesh) = self.custom_cache.get(&mesh_key)
        {
            pass.set_vertex_buffer(0, mesh.buffer.slice(..));
            pass.draw(0..mesh.vertex_count, 0..1);
        }
    }
}

fn create_shader_module(device: &wgpu::Device) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("water"),
        source: wgpu::ShaderSource::Wgsl(include_str!("../water.wgsl").into()),
    })
}

fn create_uniform_buffer(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("water uniforms"),
        size: std::mem::size_of::<WaterUniforms>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("water layout"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
        ],
    })
}

fn create_pipeline_layout(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> wgpu::PipelineLayout {
    device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("water pipeline layout"),
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    })
}

fn create_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    pipeline_layout: &wgpu::PipelineLayout,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("water pipeline"),
        layout: Some(pipeline_layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[Some(VERTEX_LAYOUT)],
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
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: SCENE_FORMAT,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
