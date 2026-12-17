//! Scene uniforms (camera, sun, sky, fog, wind, small lights) written once per frame for the lit shader.

use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct SceneUniforms {
    view_proj: [[f32; 4]; 4],
    inv_view_proj: [[f32; 4]; 4],
    light_view_proj: [[f32; 4]; 4],
    shadow: [f32; 4],
    camera_pos: [f32; 4],
    sun_dir: [f32; 4],
    sun_color: [f32; 4],
    sky_top: [f32; 4],
    sky_horizon: [f32; 4],
    ground_horizon: [f32; 4],
    ground_bottom: [f32; 4],
    fog: [f32; 4],
    fog_color: [f32; 4],
    moon_dir: [f32; 4],
    moon_color: [f32; 4],
    spots: [SpotLightUniform; 3],
    wind: [f32; 4],
    wind2: [f32; 4],
    /// R76: x = number of small lights in the storage buffer. R88: y = wet-ground darkening.
    lamp_info: [f32; 4],
    /// V10 W1: x = snow cover 0..1 (whitens up-facing ground and foliage).
    snow: [f32; 4],
}

impl LitRenderer {
    pub(super) fn write_scene(&self, gpu: &Gpu, camera: &Camera, light: &Lighting, view_proj: Mat4, light_vp: Mat4, shadows_on: bool) {
        let lin = srgb_to_linear;
        let v4 = |v: Vec3, w: f32| Vec4::from((v, w)).to_array();
        let s = &self.shadows;
        let mut spots = [SpotLightUniform::ZERO; 3];
        for (dst, src) in spots.iter_mut().zip(light.spots.iter()) {
            if let Some(sp) = src {
                *dst = spot_uniform(sp);
            }
        }
        let mut lamps = [SpotLightUniform::ZERO; MAX_LAMPS];
        let mut lamp_count = 0;
        for (dst, src) in lamps.iter_mut().zip(light.lamps.iter().flatten()) {
            *dst = spot_uniform(src);
            lamp_count += 1;
        }
        if lamp_count > 0 {
            gpu.queue.write_buffer(&self.lamp_buf, 0, bytemuck::cast_slice(&lamps));
            gpu.queue.write_buffer(&self.lamp_grid_buf, 0, bytemuck::bytes_of(&super::lamp_grid::LampGrid::new(&lamps)));
        }
        let scene = SceneUniforms {
            view_proj: view_proj.to_cols_array_2d(),
            inv_view_proj: view_proj.inverse().to_cols_array_2d(),
            light_view_proj: light_vp.to_cols_array_2d(),
            shadow: [if shadows_on { 1.0 } else { 0.0 }, 1.0 / s.size as f32, s.distance * 0.8, s.distance],
            camera_pos: v4(camera.position, 1.0),
            sun_dir: v4(light.sun_toward.normalize_or_zero(), light.sun_energy),
            sun_color: v4(lin(light.sun_color), 1.0),
            sky_top: v4(lin(light.sky_top), light.sky_strength),
            sky_horizon: v4(lin(light.sky_horizon), 1.0),
            ground_horizon: v4(lin(light.ground_horizon), 1.0),
            ground_bottom: v4(lin(light.ground_bottom), 1.0),
            fog: [light.fog_begin, light.fog_end, light.fog_density, light.ambient_energy],
            fog_color: v4(lin(light.fog_color), 1.0),
            moon_dir: v4(light.moon_toward.normalize_or_zero(), light.moon_energy),
            moon_color: v4(lin(light.moon_color), 1.0),
            spots,
            wind: light.wind,
            wind2: light.wind2,
            // R88: y = wet-ground darkening (see `Lighting::wetness`); V10 W1: snow cover in `snow`
            lamp_info: [lamp_count as f32, light.wetness, 0.0, 0.0],
            snow: [light.snow.clamp(0.0, 1.0), 0.0, 0.0, 0.0],
        };
        gpu.queue.write_buffer(&self.scene_buf, 0, bytemuck::bytes_of(&scene));
    }
}


/// One spot light as the shader reads it. Colour goes to linear space here.
fn spot_uniform(sp: &SpotLight) -> SpotLightUniform {
    let v4 = |v: Vec3, w: f32| Vec4::from((v, w)).to_array();
    SpotLightUniform {
        pos: v4(sp.position, sp.range),
        dir: v4(sp.direction.normalize_or_zero(), sp.angle_deg.to_radians().cos()),
        color: v4(srgb_to_linear(sp.color), sp.energy),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniform_size_and_alignment() {
        assert_eq!(std::mem::size_of::<SpotLightUniform>(), 48);
        assert_eq!(std::mem::size_of::<SpotLightUniform>() % 16, 0);

        // R73: the night-vision fields moved to the post pass (two vec4s less).
        // R75: wind (two vec4s) added at the end.
        // V10 W1: snow (one vec4) added at the end.
        assert_eq!(std::mem::size_of::<SceneUniforms>(), 592);
        assert_eq!(std::mem::size_of::<SceneUniforms>() % 16, 0);

        assert_eq!(std::mem::offset_of!(SceneUniforms, spots), 384);
        assert_eq!(std::mem::offset_of!(SceneUniforms, lamp_info), 560);
        assert_eq!(std::mem::offset_of!(SceneUniforms, snow), 576);
    }
}
