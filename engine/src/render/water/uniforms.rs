use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct WaterUniforms {
    pub(super) view_proj: [[f32; 4]; 4],
    pub(super) camera_pos: [f32; 4],
    pub(super) sun_dir: [f32; 4],
    pub(super) sun_color: [f32; 4],
    pub(super) fog: [f32; 4],
    pub(super) fog_color: [f32; 4],
    pub(super) shallow_color: [f32; 4],
    pub(super) deep_color: [f32; 4],
    pub(super) params: [f32; 4],          // x: time, y: wave_amplitude, z: wave_frequency, w: wave_speed
    pub(super) lighting_params: [f32; 4], // x: specular_strength, y: specular_power, z: fresnel_power, w: camera_near
}

pub(super) const VERTEX_LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<WaterVertex>() as u64,
    step_mode: wgpu::VertexStepMode::Vertex,
    attributes: &[
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x3,
            offset: 0,
            shader_location: 0,
        },
        wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x2,
            offset: std::mem::size_of::<[f32; 3]>() as u64,
            shader_location: 1,
        },
    ],
};
