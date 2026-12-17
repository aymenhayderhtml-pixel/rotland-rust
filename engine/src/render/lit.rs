use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};

use super::camera::Camera;
use super::frustum::Frustum;
use super::mesh::GpuMesh;
use super::pipelines::{Layouts, Pipelines};
use super::shadow::{light_view_proj, ShadowMap, ShadowSettings};
use super::skinned::{GrowBuffer, SkinInstance, SkinnedBatch};
use crate::gpu::Gpu;
use crate::target::FrameTarget;

mod lamp_grid;
mod record;
mod types;
mod uniforms;

use uniforms::SceneUniforms;

pub use types::{Lighting, SpotLight, SpotLightUniform};

pub fn srgb_to_linear(c: Vec3) -> Vec3 {
    let f = |x: f32| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) };
    Vec3::new(f(c.x), f(c.y), f(c.z))
}

/// Dynamic uniform offsets must be 256-byte aligned.
const DRAW_STRIDE: u64 = 256;
/// Bytes of one item's `Draw` uniform: offset + fog scale (16) and the baked light info (16).
const DRAW_BYTES: u64 = 32;
const MAX_DRAWS: usize = 4096;
/// R76: most small lights the shader reads (campfires, street lamps, burning cars).
/// The graphics preset chooses how many of them are filled (data/graphics_presets.json lampCount).
pub const MAX_LAMPS: usize = 32; // new: DECISIONS 2026-12-05 (R76 small lights: 32 slots in the storage buffer)

/// Scenes with at most this many triangles get a depth-first pass: hidden pixels are then never lit.
/// Measured on the owner laptop: city (0.26 M) -20% GPU time, forest (1 M) and camp (0.7 M) +15%.
const DEPTH_FIRST_MAX_TRIANGLES: u64 = 400_000; // new: DECISIONS 2026-12-17 (v3.2 measurements)

/// One mesh to draw this frame, placed at `offset` (for chunks: the chunk origin).
pub struct DrawItem<'a> {
    pub mesh: &'a GpuMesh,
    /// Level of the mesh to draw (0 = full detail, see `GpuMesh::lod_range`).
    pub lod: u8,
    pub offset: Vec3,
    /// 1.0 = normal. Above 1.0 = a far item (the city skyline): its fog distance is divided by this
    /// and it casts no sun shadow.
    pub fog_scale: f32,
    /// Mine cave (MINE-3B): the lamp light is baked into the vertex alpha, so the small lights are
    /// skipped for this item. The value is the LINEAR lamp colour times the bake scale (`bakedMax`).
    /// None for everything else (small lights as usual).
    pub baked: Option<[f32; 3]>,
}

/// Counts of the last frame, for the stats JSON.
#[derive(Default, Clone, Copy, Debug)]
pub struct FrameCounts {
    pub draws: u32,
    pub triangles: u64,
    pub shadow_draws: u32,
    pub shadow_triangles: u64,
}

/// Draws the world into the frame target: sun shadow map, lit meshes, skinned instances, sky.
pub struct LitRenderer {
    layouts: Layouts,
    pipes: Pipelines,
    scene_buf: wgpu::Buffer,
    lamp_buf: wgpu::Buffer,
    lamp_grid_buf: wgpu::Buffer,
    scene_bind: wgpu::BindGroup,
    scene_shadow_bind: wgpu::BindGroup,
    draw_buf: wgpu::Buffer,
    draw_bind: wgpu::BindGroup,
    bones: GrowBuffer,
    bones_bind: wgpu::BindGroup,
    instances: GrowBuffer,
    shadow: ShadowMap,
    offsets_scratch: Vec<u8>,       // new: PERF R30.5
    visible_scratch: Vec<usize>,    // new: PERF R30.5
    instances_scratch: Vec<SkinInstance>, // new: PERF R30.5
    normal_ranges: Vec<(usize, u32, u32)>, // new: PERF R34
    fade_ranges: Vec<(usize, u32, u32)>,   // new: PERF R34
    pub shadows: ShadowSettings,
    pub last: FrameCounts,
}

impl LitRenderer {
    pub fn new(gpu: &Gpu) -> Self {
        Self::with_shadows(gpu, ShadowSettings::default())
    }

    pub fn with_shadows(gpu: &Gpu, shadows: ShadowSettings) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("lit"),
            source: wgpu::ShaderSource::Wgsl(include_str!("lit.wgsl").into()),
        });
        let layouts = Layouts::new(device);
        let pipes = Pipelines::new(device, &module, &layouts);
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        let scene_buf = buffer("scene", std::mem::size_of::<SceneUniforms>() as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let lamp_buf = buffer("lamps", (MAX_LAMPS * std::mem::size_of::<SpotLightUniform>()) as u64, wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST);
        let lamp_grid_buf = buffer("lamp grid", std::mem::size_of::<lamp_grid::LampGrid>() as u64, wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST);
        let draw_buf = buffer("draws", DRAW_STRIDE * MAX_DRAWS as u64, wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let shadow = ShadowMap::new(device, shadows.size);
        let scene_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene"),
            layout: &layouts.scene,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: scene_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&shadow.view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&shadow.sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: lamp_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 4, resource: lamp_grid_buf.as_entire_binding() },
            ],
        });
        let scene_shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene (shadow pass)"),
            layout: &layouts.scene_uniform,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: scene_buf.as_entire_binding() }],
        });
        let draw_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("draws"),
            layout: &layouts.draw,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: &draw_buf, offset: 0, size: wgpu::BufferSize::new(DRAW_BYTES) }),
            }],
        });
        let bones = GrowBuffer::new(device, "bones", wgpu::BufferUsages::STORAGE, 64 * 64 * 64);
        let bones_bind = Self::bones_bind(device, &layouts.bones, &bones.buffer);
        let instances = GrowBuffer::new(device, "instances", wgpu::BufferUsages::VERTEX, 64 * 1024);
        Self {
            layouts,
            pipes,
            scene_buf,
            lamp_buf,
            lamp_grid_buf,
            scene_bind,
            scene_shadow_bind,
            draw_buf,
            draw_bind,
            bones,
            bones_bind,
            instances,
            shadow,
            offsets_scratch: Vec::new(),
            visible_scratch: Vec::new(),
            instances_scratch: Vec::new(),
            normal_ranges: Vec::new(),
            fade_ranges: Vec::new(),
            shadows,
            last: FrameCounts::default(),
        }
    }

    fn bones_bind(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bones"),
            layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: buffer.as_entire_binding() }],
        })
    }

    /// Draws one frame of the world. `items` are static meshes (culled here). `instanced` are the batches
    /// for the camera and `shadow_instanced` the batches for the sun's shadow (they differ: things behind
    /// the camera still cast shadows into view). Skin matrices for all of them are in `bones`; index 0
    /// must be the identity, used by static instanced models (trees, rocks).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        encoder: &mut wgpu::CommandEncoder,
        camera: &Camera,
        light: &Lighting,
        items: &[DrawItem],
        instanced: &[SkinnedBatch],
        shadow_instanced: &[SkinnedBatch],
        bones: &[Mat4],
    ) {
        crate::timing::mark_render_draw();
        let t_draw_start = std::time::Instant::now();
        let items = &items[..items.len().min(MAX_DRAWS)];
        let view_proj = camera.view_proj(target.aspect());
        let shadows_on = self.shadows.enabled && light.sun_energy > 0.01;
        let light_vp = light_view_proj(camera, light.sun_toward, &self.shadows);
        self.write_scene(gpu, camera, light, view_proj, light_vp, shadows_on);

        self.write_item_offsets(gpu, items);
        self.update_bones(gpu, bones);
        self.gather_instance_ranges(instanced);
        let main_count = self.instances_scratch.len() as u32;
        self.append_shadow_instances(shadow_instanced, shadows_on);
        self.instances.write(&gpu.device, &gpu.queue, bytemuck::cast_slice(&self.instances_scratch));

        let mut counts = FrameCounts::default();
        if shadows_on {
            #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
            let mark = crate::gpu_timing::begin(encoder, "sun shadow");
            let (shadow_draws, shadow_triangles) =
                self.record_shadow_pass(encoder, items, shadow_instanced, main_count, light_vp);
            crate::gpu_timing::end(encoder, mark);
            counts.shadow_draws = shadow_draws;
            counts.shadow_triangles = shadow_triangles;
        }

        self.record_main_pass(encoder, target, items, instanced, view_proj, &mut counts);
        self.last = counts;
        crate::timing::record_phase("render", t_draw_start.elapsed().as_secs_f64() * 1000.0);
    }

    /// Every item's offset at its own slot, shared by the shadow and main passes.
    fn write_item_offsets(&mut self, gpu: &Gpu, items: &[DrawItem]) {
        self.offsets_scratch.clear();
        self.offsets_scratch.resize(items.len() * DRAW_STRIDE as usize, 0);
        for (i, d) in items.iter().enumerate() {
            let at = i * DRAW_STRIDE as usize;
            // info: x = 1 when the lamp light is baked (colour in yzw, already linear and scaled)
            let info = match d.baked {
                Some([r, g, b]) => [1.0, r, g, b],
                None => [0.0; 4],
            };
            self.offsets_scratch[at..at + 16].copy_from_slice(bytemuck::bytes_of(&[d.offset.x, d.offset.y, d.offset.z, d.fog_scale]));
            self.offsets_scratch[at + 16..at + 32].copy_from_slice(bytemuck::bytes_of(&info));
        }
        if !self.offsets_scratch.is_empty() {
            gpu.queue.write_buffer(&self.draw_buf, 0, &self.offsets_scratch);
        }
    }

    /// Uploads skin matrices and rebuilds the bone bind group when they changed.
    fn update_bones(&mut self, gpu: &Gpu, bones: &[Mat4]) {
        if self.bones.write(&gpu.device, &gpu.queue, bytemuck::cast_slice(bones)) {
            self.bones_bind = Self::bones_bind(&gpu.device, &self.layouts.bones, &self.bones.buffer);
        }
    }

    /// Collects the normal and fading instance ranges for this frame.
    fn gather_instance_ranges(&mut self, instanced: &[SkinnedBatch]) {
        self.instances_scratch.clear();
        self.normal_ranges.clear();
        self.fade_ranges.clear();
        for (idx, b) in instanced.iter().enumerate() {
            let first = self.instances_scratch.len() as u32;
            self.instances_scratch.extend(b.instances.iter().copied().filter(|inst| !inst.is_fading()));
            let count = self.instances_scratch.len() as u32 - first;
            if count > 0 {
                self.normal_ranges.push((idx, first, count));
            }
        }
        for (idx, b) in instanced.iter().enumerate() {
            let first = self.instances_scratch.len() as u32;
            self.instances_scratch.extend(b.instances.iter().copied().filter(|inst| inst.is_fading()));
            let count = self.instances_scratch.len() as u32 - first;
            if count > 0 {
                self.fade_ranges.push((idx, first, count));
            }
        }
    }

    /// Appends the shadow batches after the camera batches when shadows are on.
    fn append_shadow_instances(&mut self, shadow_instanced: &[SkinnedBatch], shadows_on: bool) {
        if shadows_on {
            self.instances_scratch.extend(
                shadow_instanced
                    .iter()
                    .flat_map(|b| b.instances.iter().copied()),
            );
        }
    }

    /// Records the sun shadow pass; returns its draw and triangle counts.
    fn record_shadow_pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        items: &[DrawItem],
        shadow_instanced: &[SkinnedBatch],
        main_count: u32,
        light_vp: Mat4,
    ) -> (u32, u64) {
        let sun_frustum = Frustum::from_view_proj(&light_vp);
        self.visible_scratch.clear();
        self.visible_scratch.extend((0..items.len()).filter(|&i| items[i].fog_scale <= 1.0 && in_view(&sun_frustum, &items[i])));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sun shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.shadow.view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let (d0, t0) = self.record_items(&mut pass, items, &self.visible_scratch, &self.pipes.shadow_mesh, &self.scene_shadow_bind);
        let (d1, t1) = self.record_skinned(&mut pass, shadow_instanced, main_count, &self.pipes.shadow_skinned, &self.scene_shadow_bind);
        (d0 + d1, t0 + t1)
    }

    /// Fills the depth image with everything solid (no colour), so the world pass lights only visible pixels.
    fn record_depth_pass(&self, encoder: &mut wgpu::CommandEncoder, target: &FrameTarget, items: &[DrawItem], instanced: &[SkinnedBatch]) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("world depth"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.record_skinned_ranges(&mut pass, instanced, &self.normal_ranges, &self.pipes.depth_skinned, &self.scene_bind);
        self.record_items(&mut pass, items, &self.visible_scratch, &self.pipes.depth_mesh, &self.scene_bind);
    }

    /// Records the main world pass and fills its draw and triangle counts.
    fn record_main_pass(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        target: &FrameTarget,
        items: &[DrawItem],
        instanced: &[SkinnedBatch],
        view_proj: Mat4,
        counts: &mut FrameCounts,
    ) {
        let frustum = Frustum::from_view_proj(&view_proj);
        self.visible_scratch.clear();
        self.visible_scratch.extend((0..items.len()).filter(|&i| in_view(&frustum, &items[i])));
        // Last frame's count decides: it changes slowly, and the picture is the same either way
        let depth_first = self.last.triangles <= DEPTH_FIRST_MAX_TRIANGLES;
        if depth_first {
            self.record_depth_pass(encoder, target, items, instanced);
        }
        let depth_load = if depth_first { wgpu::LoadOp::Load } else { wgpu::LoadOp::Clear(0.0) };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("world"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.scene,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                // Reverse-Z: 0 is infinitely far. Stored: the water pass after this one tests against it
                // (with Discard the water saw garbage depth and drew over hills and the player).
                depth_ops: Some(wgpu::Operations { load: depth_load, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        // Objects before the ground: they hide a lot of it, and hidden pixels are skipped
        let (d1, t1) = self.record_skinned_ranges(&mut pass, instanced, &self.normal_ranges, &self.pipes.skinned, &self.scene_bind);
        let (d0, t0) = self.record_items(&mut pass, items, &self.visible_scratch, &self.pipes.mesh, &self.scene_bind);
        let (d2, t2) = self.record_skinned_ranges(&mut pass, instanced, &self.fade_ranges, &self.pipes.skinned_fade, &self.scene_bind);
        // Sky last: it only fills pixels nothing else covered
        pass.set_pipeline(&self.pipes.sky);
        pass.set_bind_group(0, &self.scene_bind, &[]);
        pass.draw(0..3, 0..1);
        counts.draws = d0 + d1 + d2 + 1;
        counts.triangles = t0 + t1 + t2;
    }
}

fn in_view(frustum: &Frustum, d: &DrawItem) -> bool {
    frustum.intersects_aabb(d.mesh.min + d.offset, d.mesh.max + d.offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draw_uniform_is_two_vec4s_per_item() {
        assert_eq!(DRAW_BYTES, 32);
        let src = include_str!("lit.wgsl");
        assert!(src.contains("struct Draw { offset: vec4<f32>, info: vec4<f32> };"), "the shader reads the same two vec4s");
        assert!(src.contains("o.glow = select(1.0 - v.color.a, 0.0, draw.info.x > 0.5);"), "baked vertices carry no self-light");
    }

    #[test]
    fn wind_sway_is_in_both_skinned_paths_and_keeps_trunks_still() {
        let src = include_str!("lit.wgsl");
        assert!(src.contains("@location(11) sway: f32"));
        assert_eq!(src.matches("sway_offset(v.position, model[3].xyz, v.sway)").count(), 2, "main pass and shadow pass use the same offset");
        assert!(src.contains("if (sway <= 0.0 || scene.wind.y <= 0.0)"), "still when the sway is 0");
        assert!(src.contains("fn mesh_vs(v: VsIn) -> VsOut {\n    let world = v.position + draw.offset.xyz;"), "chunk meshes (ground, trunks) take no sway");
    }
}
