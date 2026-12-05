// The post pass (R73, R74): linear HDR scene + glow -> one of three tone curves (filmic, ACES fitted,
// AgX maths only), then the night-vision tint. Output is linear; the 8-bit target does the sRGB step.
// The CPU copies of these curves are in `curves.rs` (unit tests). Numbers come from data/post_look.json.

struct Post {
    nvg: vec4<f32>,            // x: strength (0 = off), y: gain, z: noise, w: time
    nvg_tint: vec4<f32>,       // rgb: linear tint
    look: vec4<f32>,           // x: curve (0 filmic, 1 aces, 2 agx), y: exposure, z: glow strength (0 = off)
    inset: mat3x3<f32>,        // AgX inset (linear sRGB -> AgX space)
    outset: mat3x3<f32>,       // AgX outset (inverse of inset, computed on the CPU)
};
@group(0) @binding(0) var<uniform> post: Post;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var glow: texture_2d<f32>;
@group(0) @binding(3) var samp: sampler;

// ACES input and output colour matrices (Stephen Hill's fit), stored by column.
const ACES_IN = mat3x3<f32>(vec3(0.59719, 0.07600, 0.02840), vec3(0.35458, 0.90834, 0.13383), vec3(0.04823, 0.01566, 0.83777));
const ACES_OUT = mat3x3<f32>(vec3(1.60475, -0.10208, -0.00327), vec3(-0.53108, 1.10813, -0.07276), vec3(-0.07367, -0.00605, 1.07602));

struct VsOut { @builtin(position) pos: vec4<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VsOut;
    o.pos = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    return o;
}

// Godot 4 tonemap_filmic with white = 1 (today's look).
fn filmic(c: vec3<f32>) -> vec3<f32> {
    let A = 0.22 * 4.0; let B = 0.30 * 2.0; let C = 0.10; let D = 0.20; let E = 0.01; let F = 0.30;
    let t = ((c * (A * c + C * B) + D * E) / (c * (A * c + B) + D * F)) - E / F;
    let w = 1.0;
    let wt = ((w * (A * w + C * B) + D * E) / (w * (A * w + B) + D * F)) - E / F;
    return t / wt;
}

// ACES fitted: input matrix, fitted RRT+ODT curve, output matrix, clamp.
fn rrt_odt(v: vec3<f32>) -> vec3<f32> {
    return (v * (v + 0.0245786) - 0.000090537) / (v * (0.983729 * v + 0.4329510) + 0.238081);
}

fn aces(c: vec3<f32>) -> vec3<f32> {
    let v = rrt_odt(ACES_IN * max(c, vec3(0.0)));
    return clamp(ACES_OUT * v, vec3(0.0), vec3(1.0));
}

// AgX (maths only): inset, log2 encode, 6th-order sigmoid, outset, clamp, power 2.2 to linear.
fn agx_sigmoid(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    let x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

fn agx(c: vec3<f32>) -> vec3<f32> {
    let v = post.inset * max(c, vec3(0.0));
    let log_v = log2(max(v, vec3(1e-10)));
    let t = clamp((log_v + 12.47393) / (12.47393 + 4.026069), vec3(0.0), vec3(1.0));
    let o = clamp(post.outset * agx_sigmoid(t), vec3(0.0), vec3(1.0));
    return pow(o, vec3(2.2));
}

// Picks the curve from data (post.look.x); exposure comes from the same file (post.look.y).
fn tone(c: vec3<f32>) -> vec3<f32> {
    let e = c * post.look.y;
    if (post.look.x < 0.5) {
        return clamp(filmic(e), vec3(0.0), vec3(1.0));
    }
    if (post.look.x < 1.5) {
        return aces(e);
    }
    return agx(e);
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
    let uv = i.pos.xy / size;
    let halo = textureSampleLevel(glow, samp, uv, 0.0).rgb * post.look.z;
    let ndc = vec2(i.pos.x / size.x * 2.0 - 1.0, 1.0 - i.pos.y / size.y * 2.0);
    return vec4(apply_nvg(tone(hdr + halo), i.pos.xy, ndc), 1.0);
}
