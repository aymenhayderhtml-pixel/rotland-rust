// Upscale for render scales below 1 (R75): pass 1 "EASU-style" (16-tap Catmull-Rom from the low
// resolution frame to the window size), pass 2 "RCAS-style" (local contrast sharpen limited by the
// neighbour min/max, so no halo). Written for this game from the published method; not AMD's code.
// Both passes read with textureLoad (no filtering). Values are the sRGB-encoded 8-bit frame (linear in
// the shader), as the post pass writes them.

struct Up {
    src_size: vec4<f32>, // xy: source size in texels, zw: output size in texels
    sharp: vec4<f32>,    // x: sharpness weight (RCAS only), yzw unused
};
@group(0) @binding(0) var<uniform> up: Up;
@group(0) @binding(1) var src: texture_2d<f32>;

struct VsOut { @builtin(position) pos: vec4<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VsOut;
    o.pos = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    return o;
}

// Catmull-Rom weights for the four taps around fraction t (sum to 1).
fn cr_weights(t: f32) -> vec4<f32> {
    let t2 = t * t;
    let t3 = t2 * t;
    return vec4(
        -0.5 * t3 + t2 - 0.5 * t,
        1.5 * t3 - 2.5 * t2 + 1.0,
        -1.5 * t3 + 2.0 * t2 + 0.5 * t,
        0.5 * t3 - 0.5 * t2
    );
}

@fragment
fn easu(i: VsOut) -> @location(0) vec4<f32> {
    let src_dims = vec2<i32>(up.src_size.xy);
    let max_xy = src_dims - vec2(1, 1);
    // Output texel centre mapped into source texel space.
    let s = (i.pos.xy) * up.src_size.xy / up.src_size.zw - vec2(0.5);
    let base = floor(s);
    let f = s - base;
    let wx = cr_weights(f.x);
    let wy = cr_weights(f.y);
    let b = vec2<i32>(base);
    var acc = vec3(0.0);
    for (var y = 0; y < 4; y++) {
        var row = vec3(0.0);
        for (var x = 0; x < 4; x++) {
            let p = clamp(b + vec2(x - 1, y - 1), vec2(0, 0), max_xy);
            row += textureLoad(src, p, 0).rgb * wx[x];
        }
        acc += row * wy[y];
    }
    return vec4(clamp(acc, vec3(0.0), vec3(1.0)), 1.0);
}

@fragment
fn rcas(i: VsOut) -> @location(0) vec4<f32> {
    let p = vec2<i32>(i.pos.xy);
    let dims = vec2<i32>(up.src_size.zw);
    let c = textureLoad(src, p, 0).rgb;
    let n = textureLoad(src, clamp(p + vec2(0, -1), vec2(0, 0), dims - vec2(1, 1)), 0).rgb;
    let s = textureLoad(src, clamp(p + vec2(0, 1), vec2(0, 0), dims - vec2(1, 1)), 0).rgb;
    let w = textureLoad(src, clamp(p + vec2(-1, 0), vec2(0, 0), dims - vec2(1, 1)), 0).rgb;
    let e = textureLoad(src, clamp(p + vec2(1, 0), vec2(0, 0), dims - vec2(1, 1)), 0).rgb;
    let mn = min(c, min(min(n, s), min(w, e)));
    let mx = max(c, max(max(n, s), max(w, e)));
    // Largest negative lobe the local range allows (no overshoot past 0 or 1).
    let hit_min = mn / max(4.0 * mx, vec3(1e-4));
    let hit_max = (vec3(1.0) - mx) / min(4.0 * mn - vec3(4.0), vec3(-1e-4));
    // -0.1875: the sharpen lobe limit of the published RCAS method (method constant, not a game setting).
    let lobe = clamp(max(-hit_min, hit_max), vec3(-0.1875), vec3(0.0)) * up.sharp.x;
    let out = (lobe * (n + s + w + e) + c) / (4.0 * lobe + vec3(1.0));
    return vec4(clamp(out, vec3(0.0), vec3(1.0)), 1.0);
}
