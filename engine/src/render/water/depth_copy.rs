use super::*;

impl WaterRenderer {
    pub(super) fn ensure_depth_copy(&mut self, gpu: &Gpu, target: &FrameTarget) {
        let needs_new = self
            .depth_copy
            .as_ref()
            .is_none_or(|dc| dc.width != target.width || dc.height != target.height);
        if !needs_new {
            return;
        }
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("water depth copy"),
            size: wgpu::Extent3d {
                width: target.width,
                height: target.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bind_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        self.depth_copy = Some(DepthCopy {
            width: target.width,
            height: target.height,
            texture,
            bind_group,
        });
    }

    pub(super) fn write_uniforms(&self, gpu: &Gpu, camera: &Camera, light: &Lighting, view_proj: Mat4, time: f32) {
        let lin = srgb_to_linear;
        let v4 = |v: Vec3, w: f32| Vec4::from((v, w)).to_array();

        let shallow_rgb = lin(Vec3::from_slice(&self.style.shallow_color[..3]));
        let deep_rgb = lin(Vec3::from_slice(&self.style.deep_color[..3]));

        let uniforms = WaterUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: v4(camera.position, 1.0),
            sun_dir: v4(light.sun_toward.normalize_or_zero(), light.sun_energy),
            sun_color: v4(lin(light.sun_color), 1.0),
            fog: [light.fog_begin, light.fog_end, light.fog_density, light.ambient_energy],
            fog_color: v4(lin(light.fog_color), 1.0),
            shallow_color: [shallow_rgb.x, shallow_rgb.y, shallow_rgb.z, self.style.shallow_color[3]],
            deep_color: [deep_rgb.x, deep_rgb.y, deep_rgb.z, self.style.deep_color[3]],
            params: [time, self.style.wave_amplitude, self.style.wave_frequency, self.style.wave_speed],
            lighting_params: [
                self.style.specular_strength,
                self.style.specular_power,
                self.style.fresnel_power,
                camera.near,
            ],
        };
        gpu.queue.write_buffer(&self.uniform_buf, 0, bytemuck::bytes_of(&uniforms));
    }
}
