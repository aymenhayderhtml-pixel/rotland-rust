// Smooth edges (R74): a small edge filter written for this game (not the NVIDIA/Lottes FXAA code,
// whose licence is not on the allowed list). It looks at 5 neighbour pixels, finds the direction of
// a contrast edge, and mixes the pixel with its two neighbours across that edge. Numbers come from
// data/post_look.json (fxaa section).

struct Fxaa {
    params: vec4<f32>,         // x: absolute edge threshold, y: relative edge threshold, z: blend 0..1
};
@group(0) @binding(0) var<uniform> fx: Fxaa;
@group(0) @binding(1) var src: texture_2d<f32>;

struct VsOut { @builtin(position) pos: vec4<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VsOut;
    o.pos = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    return o;
}

fn load_at(p: vec2<i32>, dims: vec2<i32>) -> vec3<f32> {
    return textureLoad(src, clamp(p, vec2(0), dims - vec2(1)), 0).rgb;
}

// Perceived brightness (square root of linear luma: closer to how eyes see contrast).
fn luma(c: vec3<f32>) -> f32 {
    return sqrt(dot(c, vec3(0.299, 0.587, 0.114)));
}

@fragment
fn fs(i: VsOut) -> @location(0) vec4<f32> {
    let dims = vec2<i32>(textureDimensions(src));
    let p = vec2<i32>(i.pos.xy);
    let c = load_at(p, dims);
    let up = load_at(p + vec2(0, -1), dims);
    let down = load_at(p + vec2(0, 1), dims);
    let left = load_at(p + vec2(-1, 0), dims);
    let right = load_at(p + vec2(1, 0), dims);
    let lm = luma(c);
    let lu = luma(up);
    let ld = luma(down);
    let ll = luma(left);
    let lr = luma(right);
    let lmin = min(lm, min(min(lu, ld), min(ll, lr)));
    let lmax = max(lm, max(max(lu, ld), max(ll, lr)));
    let range = lmax - lmin;
    if (range < max(fx.params.x, lmax * fx.params.y)) {
        return vec4(c, 1.0);
    }
    // Along an edge the two neighbours on the edge line agree; across it they differ.
    let vertical_change = abs(lu + ld - 2.0 * lm);
    let horizontal_change = abs(ll + lr - 2.0 * lm);
    var across: vec3<f32>;
    if (vertical_change >= horizontal_change) {
        across = (up + down) * 0.5;
    } else {
        across = (left + right) * 0.5;
    }
    return vec4(mix(c, across, fx.params.z), 1.0);
}
