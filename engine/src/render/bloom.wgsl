// Glow (R74): three cheap passes at a quarter of the frame size.
//   down: average 4x4 HDR pixels, keep only the part above the threshold (soft cut).
//   blur_h / blur_v: separable 5-tap Gaussian (weights below), run once each way.

struct Bloom {
    threshold: vec4<f32>,      // x: threshold on luminance (linear HDR)
};
@group(0) @binding(0) var<uniform> bloom: Bloom;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut { @builtin(position) pos: vec4<f32> };

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VsOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    var o: VsOut;
    o.pos = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    return o;
}

// new: DECISIONS 2026-12-05 (standard 5-tap Gaussian weights for a 9-tap blur)
const W0: f32 = 0.227027;
const W1: f32 = 0.1945946;
const W2: f32 = 0.1216216;
const W3: f32 = 0.054054;
const W4: f32 = 0.016216;

@fragment
fn down(i: VsOut) -> @location(0) vec4<f32> {
    // The output is a quarter of the source: 4 bilinear taps (one source texel out) around the block centre.
    let src_size = vec2<f32>(textureDimensions(src));
    let t = 1.0 / src_size;
    let uv = i.pos.xy * 4.0 / src_size;
    var c = textureSampleLevel(src, samp, uv + vec2(-t.x, -t.y), 0.0).rgb;
    c = c + textureSampleLevel(src, samp, uv + vec2(t.x, -t.y), 0.0).rgb;
    c = c + textureSampleLevel(src, samp, uv + vec2(-t.x, t.y), 0.0).rgb;
    c = c + textureSampleLevel(src, samp, uv + vec2(t.x, t.y), 0.0).rgb;
    c = c * 0.25;
    let lum = dot(c, vec3(0.2126, 0.7152, 0.0722));
    let keep = max(lum - bloom.threshold.x, 0.0) / max(lum, 1e-4);
    return vec4(c * keep, 1.0);
}

fn blur(uv: vec2<f32>, dir: vec2<f32>) -> vec4<f32> {
    let step = dir / vec2<f32>(textureDimensions(src));
    var c = textureSampleLevel(src, samp, uv, 0.0).rgb * W0;
    c = c + textureSampleLevel(src, samp, uv + step * 1.0, 0.0).rgb * W1;
    c = c + textureSampleLevel(src, samp, uv - step * 1.0, 0.0).rgb * W1;
    c = c + textureSampleLevel(src, samp, uv + step * 2.0, 0.0).rgb * W2;
    c = c + textureSampleLevel(src, samp, uv - step * 2.0, 0.0).rgb * W2;
    c = c + textureSampleLevel(src, samp, uv + step * 3.0, 0.0).rgb * W3;
    c = c + textureSampleLevel(src, samp, uv - step * 3.0, 0.0).rgb * W3;
    c = c + textureSampleLevel(src, samp, uv + step * 4.0, 0.0).rgb * W4;
    c = c + textureSampleLevel(src, samp, uv - step * 4.0, 0.0).rgb * W4;
    return vec4(c, 1.0);
}

@fragment
fn blur_h(i: VsOut) -> @location(0) vec4<f32> {
    let uv = i.pos.xy / vec2<f32>(textureDimensions(src));
    return blur(uv, vec2(1.0, 0.0));
}

@fragment
fn blur_v(i: VsOut) -> @location(0) vec4<f32> {
    let uv = i.pos.xy / vec2<f32>(textureDimensions(src));
    return blur(uv, vec2(0.0, 1.0));
}
