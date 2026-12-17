// One cheap lighting model for the whole world: sun (Lambert) + sky ambient + depth fog. Linear output; the post pass (post.wgsl) applies the filmic curve.
// Matches the look of the Godot version (DayNightVisuals + World.tscn environment) at a fraction of the cost.

struct SpotLightUniform {
    pos: vec4<f32>,       // xyz: position, w: range (0 = no spot light)
    dir: vec4<f32>,       // xyz: direction it points, w: cos of the cone half angle
    color: vec4<f32>,     // rgb: linear colour, w: energy
};

struct Scene {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    shadow: vec4<f32>,         // x: 1 when sun shadows are on, y: shadow-map texel size, z: fade start, w: fade end
    camera_pos: vec4<f32>,
    sun_dir: vec4<f32>,        // xyz: toward the sun, w: energy
    sun_color: vec4<f32>,
    sky_top: vec4<f32>,        // w: background sky strength (0 underground)
    sky_horizon: vec4<f32>,
    ground_horizon: vec4<f32>,
    ground_bottom: vec4<f32>,
    fog: vec4<f32>,            // begin, end, density, ambient energy
    fog_color: vec4<f32>,
    moon_dir: vec4<f32>,       // xyz: toward the moon, w: energy
    moon_color: vec4<f32>,
    spots: array<SpotLightUniform, 3>,
    wind: vec4<f32>,           // R75: x: time (s), y: sway amplitude (m), zw: wind direction (x, z)
    wind2: vec4<f32>,          // R75: x: angular speed (rad/s), y: phase per metre, z: full-bend height (m)
    lamp_info: vec4<f32>,      // R76: x: number of small lights in the `lamps` buffer
    snow: vec4<f32>,          // V10 W1: x: snow cover 0..1 (whitens up-facing ground and foliage)
};
@group(0) @binding(0) var<uniform> scene: Scene;
// R76: small lights (campfires, street lamps, burning cars), nearest first. Up to 32 (MAX_LAMPS in Rust).
@group(0) @binding(3) var<storage, read> lamps: array<SpotLightUniform, 32>;

// v3.2: which lamps reach which patch of ground (built in lit/lamp_grid.rs), one bit per lamp.
const LAMP_GRID_SIDE = 64u;
struct LampGrid {
    info: vec4<f32>,       // xy: world x and z of the grid corner, zw: cells per metre
    cells: array<u32, LAMP_GRID_SIDE * LAMP_GRID_SIDE>,
};
@group(0) @binding(4) var<storage, read> lamp_grid: LampGrid;

// R76: a point light per small light: same range window and distance falloff as the spots above, no cone.
fn small_lights(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var total = vec3(0.0);
    if (scene.lamp_info.x < 0.5) {
        return total;
    }
    let cell = (world.xz - lamp_grid.info.xy) * lamp_grid.info.zw;
    if (any(cell < vec2(0.0)) || any(cell >= vec2(f32(LAMP_GRID_SIDE)))) {
        return total; // outside the grid no lamp reaches
    }
    var mask = lamp_grid.cells[u32(cell.y) * LAMP_GRID_SIDE + u32(cell.x)];
    while (mask != 0u) {
        let lp = lamps[firstTrailingBit(mask)];
        mask = mask & (mask - 1u);
        let range = lp.pos.w;
        let to_light = lp.pos.xyz - world;
        let d2 = dot(to_light, to_light);
        if (range <= 0.0 || d2 >= range * range) {
            continue;
        }
        let d = sqrt(d2);
        let l = to_light / max(d, 0.0001);
        var nd = d / range;
        nd = nd * nd;
        nd = nd * nd;
        nd = max(1.0 - nd, 0.0);
        let dist_att = nd * nd / max(d, 1.0);
        total = total + lp.color.rgb * lp.color.w * dist_att * max(dot(n, l), 0.0);
    }
    return total;
}

// Godot 4's spot light: range window times 1/d (attenuation 1), and a soft cone edge (spot attenuation 1).
// Loops over up to 3 spot lights (flashlight + 2 vehicle headlights).
fn spot_lights(world: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var total = vec3(0.0);
    for (var i = 0u; i < 3u; i = i + 1u) {
        let sp = scene.spots[i];
        let range = sp.pos.w;
        if (range <= 0.0) {
            continue;
        }
        let to_light = sp.pos.xyz - world;
        let d = length(to_light);
        if (d >= range) {
            continue;
        }
        let l = to_light / max(d, 0.0001);
        var nd = d / range;
        nd = nd * nd;
        nd = nd * nd;
        nd = max(1.0 - nd, 0.0);
        // R46b: no brighter than at 1 m, so a wall right in front of the camera (narrow tunnels)
        // is not a white disc. new: DECISIONS 2026-11-28
        let dist_att = nd * nd / max(d, 1.0);
        let cos_cut = sp.dir.w;
        let scos = max(dot(-l, normalize(sp.dir.xyz)), cos_cut);
        let rim = max(0.0001, (1.0 - scos) / (1.0 - cos_cut));
        let cone = 1.0 - rim;
        total = total + sp.color.rgb * sp.color.w * dist_att * cone * max(dot(n, l), 0.0);
    }
    return total;
}
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

// Sun shadow: 1 = lit, 0 = shadowed. 1 hardware-filtered 2x2 PCF tap.
// Fades out toward the shadow distance like Godot.
fn sun_shadow(world: vec3<f32>, n: vec3<f32>, dist: f32) -> f32 {
    if (scene.shadow.x < 0.5 || dist >= scene.shadow.w) { // new: PERF R34
        return 1.0;
    }
    // Normal offset: push the lookup off the surface a little, which removes most shadow acne
    let p = scene.light_view_proj * vec4(world + n * 0.06, 1.0);
    let ndc = p.xyz / p.w;
    let uv = vec2(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    if (any(uv < vec2(0.0)) || any(uv > vec2(1.0)) || ndc.z > 1.0) {
        return 1.0;
    }
    // new: PERF R30.5
    let lit = textureSampleCompareLevel(shadow_map, shadow_sampler, uv, ndc.z);
    let fade = smoothstep(scene.shadow.z, scene.shadow.w, dist);
    return mix(lit, 1.0, fade);
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let lo = c / 12.92;
    let hi = pow((c + 0.055) / 1.055, vec3(2.4));
    return select(hi, lo, c <= vec3(0.04045));
}


fn sky_color(dir: vec3<f32>) -> vec3<f32> {
    let PI = 3.14159265;
    let v_angle = acos(clamp(dir.y, -1.0, 1.0));
    let c_sky = 1.0 - v_angle / (PI * 0.5);
    let sky = mix(scene.sky_horizon.rgb, scene.sky_top.rgb, clamp(1.0 - pow(max(1.0 - c_sky, 0.0), 1.0 / 0.3), 0.0, 1.0));
    let c_ground = (v_angle - PI * 0.5) / (PI * 0.5);
    let ground = mix(scene.ground_horizon.rgb, scene.ground_bottom.rgb, clamp(1.0 - pow(max(1.0 - c_ground, 0.0), 1.0 / 0.02), 0.0, 1.0));
    return select(ground, sky, dir.y >= 0.0);
}

// ---- sky: one full-screen triangle drawn behind everything (depth 0 = infinitely far in reverse-Z)
struct SkyOut { @builtin(position) pos: vec4<f32>, @location(0) ndc: vec2<f32> };

@vertex
fn sky_vs(@builtin(vertex_index) i: u32) -> SkyOut {
    let uv = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    let ndc = uv * 2.0 - 1.0;
    var o: SkyOut;
    o.pos = vec4(ndc, 0.0, 1.0);
    o.ndc = ndc;
    return o;
}

@fragment
fn sky_fs(i: SkyOut) -> @location(0) vec4<f32> {
    let far = scene.inv_view_proj * vec4(i.ndc, 0.0001, 1.0);
    let dir = normalize(far.xyz / far.w - scene.camera_pos.xyz);
    return vec4(sky_color(dir) * scene.sky_top.w, 1.0);
}

// ---- lit coloured meshes
struct VsIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
};
struct VsOut {
    // Invariant: the depth-first pass and the colour pass must land on exactly the same depth
    @invariant @builtin(position) pos: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) albedo: vec3<f32>,
    // Self-lit amount (flames): a vertex alpha below 1 glows by (1 - alpha); every baked model has alpha 1
    @location(3) glow: f32,
    @location(4) @interpolate(flat) lod_fade: f32,
    // Far items (skyline): fog distance is divided by this (1.0 = normal)
    @location(5) @interpolate(flat) fog_scale: f32,
    @location(6) clip_xyw: vec3<f32>,
    @location(7) @interpolate(flat) hit_flash: f32,
    // MINE-3B: baked cave light. `bake` is the vertex alpha (sqrt-encoded intensity, smooth);
    // `baked_light` (flat) x = 1 when baked, yzw = the linear lamp colour times bakedMax.
    @location(8) bake: f32,
    @location(9) @interpolate(flat) baked_light: vec4<f32>,
};

// Per-draw offset (chunk origin), so chunk meshes keep small local coordinates. info: MINE-3B baked
// lamp light (x = 1 when baked, yzw = linear colour times bakedMax); the vertex shader reads it.
struct Draw { offset: vec4<f32>, info: vec4<f32> };
@group(1) @binding(0) var<uniform> draw: Draw;

@vertex
fn mesh_vs(v: VsIn) -> VsOut {
    let world = v.position + draw.offset.xyz;
    let clip = scene.view_proj * vec4(world, 1.0);
    var o: VsOut;
    o.pos = clip;
    o.world = world;
    o.normal = v.normal;
    o.albedo = srgb_to_linear(v.color.rgb);
    // Baked cave vertices keep their alpha for the light, so they carry no self-light
    o.glow = select(1.0 - v.color.a, 0.0, draw.info.x > 0.5);
    o.lod_fade = 1.0;
    o.fog_scale = max(draw.offset.w, 1.0);
    o.clip_xyw = vec3(clip.x, clip.y, clip.w);
    o.hit_flash = 0.0;
    o.bake = v.color.a;
    o.baked_light = draw.info;
    return o;
}

// Flat face normal from the screen derivatives of the world position. Meshes are indexed (corners shared
// by position, colour and bone), so the vertex normal is no longer per face. Each triangle's position is
// linear, so this is exact. The normal is turned to face the camera: a front-facing (visible) face's outward
// side is the one that faces the camera. Must be called before any discard (derivatives need uniform flow).
fn flat_normal(world: vec3<f32>) -> vec3<f32> {
    let c = cross(dpdx(world), dpdy(world));
    let len = length(c);
    if (len < 1e-20) {
        return vec3(0.0, 1.0, 0.0);
    }
    var n = c / len;
    if (dot(n, scene.camera_pos.xyz - world) < 0.0) {
        n = -n;
    }
    return n;
}

fn shade_fragment(i: VsOut, n: vec3<f32>) -> vec4<f32> {
    let dist = distance(i.world, scene.camera_pos.xyz);
    let ndl = max(dot(n, scene.sun_dir.xyz), 0.0);
    var shade = 1.0;
    // new: PERF R30.5
    if (ndl > 0.0 && scene.sun_dir.w > 0.001 && i.fog_scale <= 1.0) {
        shade = sun_shadow(i.world, n, dist);
    }
    let sun = scene.sun_color.rgb * scene.sun_dir.w * ndl * shade;
    // Sky ambient: lerp ground to sky by how much the surface faces up
    let up = n.y * 0.5 + 0.5;
    let ambient = mix(scene.ground_horizon.rgb, scene.sky_top.rgb * 0.5 + scene.sky_horizon.rgb * 0.5, up) * scene.fog.w;
    // The moon lights the night without shadows (like Godot's moon light), the spots light the dark (flashlight + car headlights)
    let moon = scene.moon_color.rgb * scene.moon_dir.w * max(dot(n, scene.moon_dir.xyz), 0.0);
    // R88: wet ground is a little darker (flat up-facing surfaces only; the hue stays the same).
    var albedo = i.albedo * (1.0 - scene.lamp_info.y * smoothstep(0.6, 0.95, n.y));
    // V10 W1: winter snow whitens up-facing ground and foliage. Snow is 0 in the other seasons,
    // so they keep their colours (the ground stays green).
    let snow = clamp(scene.snow.x, 0.0, 1.0) * smoothstep(0.35, 0.75, n.y);
    albedo = mix(albedo, vec3(0.92, 0.94, 0.98), snow);
    // MINE-3B: a baked cave vertex has its mine lamp light in the alpha (decoded: squared), the small lights are skipped
    var lamp_light = vec3(0.0);
    if (i.baked_light.x > 0.5) {
        lamp_light = i.baked_light.yzw * i.bake * i.bake;
    } else {
        lamp_light = small_lights(i.world, n);
    }
    var color = albedo * (sun + moon + ambient + spot_lights(i.world, n) + lamp_light) + albedo * i.glow * 3.0;
    let fog = smoothstep(scene.fog.x, scene.fog.y, dist / i.fog_scale) * scene.fog.z;
    color = mix(color, scene.fog_color.rgb, fog);
    color = mix(color, vec3(1.0), clamp(i.hit_flash, 0.0, 1.0));
    return vec4(color, 1.0);
}

// Normal fragment entry point: NO discard, keeps early depth test (Early-Z) active on Intel integrated GPUs
@fragment
fn mesh_fs(i: VsOut) -> @location(0) vec4<f32> {
    return shade_fragment(i, flat_normal(i.world));
}

// Fading fragment entry point: dither discard used ONLY for instances inside a fade band
@fragment
fn mesh_fs_fade(i: VsOut) -> @location(0) vec4<f32> {
    let n = flat_normal(i.world);
    let fade_bits = bitcast<u32>(i.lod_fade);
    let is_complementary = (fade_bits & 0x80000000u) != 0u;
    let fade = abs(i.lod_fade);
    if (fade < 1.0 || is_complementary) {
        let bayer = array<f32, 16>(
            0.0,  8.0,  2.0, 10.0,
           12.0,  4.0, 14.0,  6.0,
            3.0, 11.0,  1.0,  9.0,
           15.0,  7.0, 13.0,  5.0,
        );
        let x = u32(i.pos.x) % 4u;
        let y = u32(i.pos.y) % 4u;
        let threshold = (bayer[y * 4u + x] + 0.5) / 16.0;
        if (!is_complementary && fade <= threshold) {
            discard;
        }
        if (is_complementary && fade < 1.0 - threshold) {
            discard;
        }
    }
    return shade_fragment(i, n);
}

// ---- skinned meshes (characters): rigid skinning, many instances per draw.
// Each instance carries its world matrix and where its joints start in the shared bone list.
@group(2) @binding(0) var<storage, read> bones: array<mat4x4<f32>>;

struct SkinIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) bone: vec4<u32>,
    @location(4) m0: vec4<f32>,
    @location(5) m1: vec4<f32>,
    @location(6) m2: vec4<f32>,
    @location(7) m3: vec4<f32>,
    @location(8) bone_base: u32,
    @location(9) lod_fade: f32,
    @location(10) hit_flash: f32,
    @location(11) sway: f32,
};

// Wind sway (R75): a plant bends from its base. `local` is the vertex in the model's own space (the base
// is at y = 0), `origin` the instance's world position (so neighbours do not move in step).
// `sway` is 0 for trunks, buildings and characters: they never move.
fn sway_offset(local: vec3<f32>, origin: vec3<f32>, sway: f32) -> vec3<f32> {
    if (sway <= 0.0 || scene.wind.y <= 0.0) {
        return vec3(0.0);
    }
    let h = clamp(local.y / max(scene.wind2.z, 0.1), 0.0, 1.0);
    let bend = h * h * sway * scene.wind.y;
    let phase = scene.wind.x * scene.wind2.x + scene.wind2.y * (origin.x + 0.6 * origin.z);
    let s = 0.7 * sin(phase) + 0.3 * sin(phase * 1.9 + 1.3);
    return vec3(scene.wind.z, 0.0, scene.wind.w) * (s * bend);
}

@vertex
fn skinned_vs(v: SkinIn) -> VsOut {
    let model = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let skin = model * bones[v.bone_base + v.bone.x];
    let world = (skin * vec4(v.position, 1.0)).xyz + sway_offset(v.position, model[3].xyz, v.sway);
    let clip = scene.view_proj * vec4(world, 1.0);
    var o: VsOut;
    o.pos = clip;
    o.world = world;
    o.normal = (skin * vec4(v.normal, 0.0)).xyz;
    o.albedo = srgb_to_linear(v.color.rgb);
    o.glow = 1.0 - v.color.a;
    o.lod_fade = v.lod_fade;
    o.fog_scale = 1.0;
    o.clip_xyw = vec3(clip.x, clip.y, clip.w);
    o.hit_flash = v.hit_flash;
    o.bake = 0.0;
    o.baked_light = vec4(0.0);
    return o;
}

// ---- shadow pass: depth only, from the sun
@vertex
fn shadow_mesh_vs(v: VsIn) -> @builtin(position) vec4<f32> {
    return scene.light_view_proj * vec4(v.position + draw.offset.xyz, 1.0);
}

@vertex
fn shadow_skinned_vs(v: SkinIn) -> @builtin(position) vec4<f32> {
    let model = mat4x4<f32>(v.m0, v.m1, v.m2, v.m3);
    let world = (model * bones[v.bone_base + v.bone.x] * vec4(v.position, 1.0)).xyz + sway_offset(v.position, model[3].xyz, v.sway);
    return scene.light_view_proj * vec4(world, 1.0);
}
