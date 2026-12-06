// R85 particles: camera-facing quads, one instance per particle.
// Two pipelines share this file: `fs_alpha` (smoke, dust; normal alpha blending) and
// `fs_add` (sparks, fire; additive). Colours arrive already blended over the particle's life.

struct Uniforms {
    view_proj: mat4x4<f32>,
    cam_right: vec4<f32>,
    cam_up: vec4<f32>,
};

@group(0) @binding(0) var<uniform> u: Uniforms;

struct VsIn {
    @location(0) corner: vec2<f32>,
    @location(1) pos: vec3<f32>,
    @location(2) size: f32,
    @location(3) color: vec4<f32>,
};

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(i: VsIn) -> VsOut {
    let world = i.pos + (u.cam_right.xyz * i.corner.x + u.cam_up.xyz * i.corner.y) * i.size;
    var o: VsOut;
    o.clip = u.view_proj * vec4<f32>(world, 1.0);
    o.corner = i.corner;
    o.color = i.color;
    return o;
}

// Soft round dot: full in the middle, fading to nothing at the quad edge.
fn dot_alpha(i: VsOut) -> f32 {
    return clamp(1.0 - length(i.corner), 0.0, 1.0) * i.color.a;
}

@fragment
fn fs_alpha(i: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(i.color.rgb, dot_alpha(i));
}

@fragment
fn fs_add(i: VsOut) -> @location(0) vec4<f32> {
    return vec4<f32>(i.color.rgb * dot_alpha(i), 1.0);
}
