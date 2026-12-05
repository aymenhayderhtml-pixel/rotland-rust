// The one post pass (R73): turns the linear HDR scene into the 8-bit frame with Godot 4's
// tonemap_filmic (white = 1), then the night-vision tint on top.

struct Post {
    nvg: vec4<f32>,            // x: strength (0 = off), y: gain, z: noise, w: time
    nvg_tint: vec4<f32>,       // rgb: linear tint
};
@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var scene: texture_2d<f32>;

struct VsOut { @builtin(position) pos: vec4<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VsOut;
    o.pos = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    return o;
}

// Godot 4 tonemap_filmic with white = 1
fn filmic(c: vec3<f32>) -> vec3<f32> {
    let A = 0.22 * 4.0; let B = 0.30 * 2.0; let C = 0.10; let D = 0.20; let E = 0.01; let F = 0.30;
    let t = ((c * (A * c + C * B) + D * E) / (c * (A * c + B) + D * F)) - E / F;
    let w = 1.0;
    let wt = ((w * (A * w + C * B) + D * E) / (w * (A * w + B) + D * F)) - E / F;
    return t / wt;
}

fn apply_nvg(rgb: vec3<f32>, pixel: vec2<f32>, ndc: vec2<f32>) -> vec3<f32> {
    if (post.nvg.x <= 0.0) {
        return rgb;
    }
    let luma = dot(rgb, vec3(0.2126, 0.7152, 0.0722)) * post.nvg.y;
    var col = post.nvg_tint.rgb * clamp(luma, 0.0, 1.0);
    let h = fract(sin(dot(pixel + vec2(post.nvg.w * 60.0), vec2(12.9898, 78.233))) * 43758.5453);
    col = col + (h - 0.5) * post.nvg.z;
    let r = length(ndc);
    let vig = 1.0 - smoothstep(0.65, 1.25, r) * 0.65;
    col = max(col * vig, vec3(0.0));
    return mix(rgb, col, post.nvg.x);
}

@fragment
fn fs(i: VsOut) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(scene));
    let hdr = textureLoad(scene, vec2<i32>(i.pos.xy), 0).rgb;
    let ndc = vec2(i.pos.x / size.x * 2.0 - 1.0, 1.0 - i.pos.y / size.y * 2.0);
    return vec4(apply_nvg(filmic(hdr), i.pos.xy, ndc), 1.0);
}
