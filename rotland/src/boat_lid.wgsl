// Boat lid (R50-11): positions only, no colour. Writes depth so the water behind it is hidden.

struct LidUniforms {
    view_proj: mat4x4<f32>,
};

@group(0) @binding(0) var<uniform> u: LidUniforms;

@vertex
fn vs_main(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return u.view_proj * vec4(position, 1.0);
}
