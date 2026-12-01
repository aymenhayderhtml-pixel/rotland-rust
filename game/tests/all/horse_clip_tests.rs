//! R51-05: the horse clips, read straight from the exported .glb files.
//! Hooves are checked on the skinned mesh (every vertex skinned to the paw bone), not on the bone alone.
//! glTF is Y-up: height = y, horse forward = -z.

use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

const GLB_DIR: &str = "assets/models/animals";
const COATS: [&str; 4] = ["bay", "chestnut", "black", "dapple"];
const CLIPS: [(&str, f32, bool); 8] = [
    ("idle", 2.0, true),
    ("graze", 3.0, true),
    ("walk", 1.0, true),
    ("trot", 0.7, true),
    ("gallop", 0.5, true),
    ("rear", 0.9, false),
    ("hurt", 0.5, false),
    ("die", 1.2, false),
];
const FPS: f32 = 60.0;
const DUR_TOL_S: f32 = 0.02; // new: DECISIONS 2026-12-01 (R51-05: GLB length within 0.02 s of the table)
const LOOP_TOL: f32 = 2e-3; // new: DECISIONS 2026-12-01 (R51-05: first and last pose match)
const SPINE_CHEST_MAX_DEG: f32 = 3.0; // new: DECISIONS 2026-12-01 (R51-01 spine bend limit, 3 deg per joint)
const HOOF_LOW_M: f32 = -0.02; // new: DECISIONS 2026-12-01 (R51-05 mesh tolerance under the ground)
const HOOF_HIGH_M: f32 = 0.03; // new: DECISIONS 2026-12-01 (R51-05 planted hoof tolerance above the ground)
const TOUCH_M: f32 = 0.005; // new: DECISIONS 2026-12-01 (R51-05: a hoof within 5 mm of the ground is in stance)
const SLIDE_MAX_M: f32 = 0.10; // new: DECISIONS 2026-12-01 (R51-05: slide less than 0.10 m per stance)
const GRAZE_MUZZLE_MAX_M: f32 = 0.05; // new: DECISIONS 2026-12-01 (R51-05: muzzle within about 5 cm of the grass)
const WALK_SPEED: f32 = 1.6; // data: horse.json walkSpeedMps
const TROT_SPEED: f32 = 4.0; // data: horse.json trotSpeedMps
const HIND: [&str; 2] = ["paw_BL", "paw_BR"];
const LEGS: [&str; 4] = ["paw_FL", "paw_FR", "paw_BL", "paw_BR"];

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

struct Track {
    node: usize,
    path: String,
    linear: bool,
    times: Vec<f32>,
    values: Vec<f32>,
    comps: usize,
}

fn load_glb(coat: &str) -> Glb {
    let rel = format!("{GLB_DIR}/horse_{coat}.glb");
    let bytes = std::fs::read(paths::repo_path(&rel)).expect("read horse glb");
    assert_eq!(&bytes[0..4], b"glTF", "not a glb file");
    let total = (u32_at(&bytes, 8) as usize).min(bytes.len());
    let mut json = None;
    let mut bin = Vec::new();
    let mut off = 12;
    while off + 8 <= total {
        let len = u32_at(&bytes, off) as usize;
        let kind = u32_at(&bytes, off + 4);
        let body = &bytes[off + 8..off + 8 + len];
        match kind {
            0x4E4F_534A => json = Some(serde_json::from_slice(body).expect("glb JSON chunk")),
            0x004E_4942 => bin = body.to_vec(),
            _ => {}
        }
        off += 8 + len;
    }
    Glb { json: json.expect("glb JSON chunk"), bin }
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

/// Accessor as f32 values (floats) plus the number of components per element.
fn floats(glb: &Glb, index: usize) -> (Vec<f32>, usize) {
    let acc = &glb.json["accessors"][index];
    let view = &glb.json["bufferViews"][acc["bufferView"].as_u64().expect("view") as usize];
    let count = acc["count"].as_u64().expect("count") as usize;
    let comps = match acc["type"].as_str().expect("type") {
        "SCALAR" => 1,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT4" => 16,
        other => panic!("unexpected accessor type {other}"),
    };
    let start = (view["byteOffset"].as_u64().unwrap_or(0) + acc["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let stride = view["byteStride"].as_u64().map_or(comps * 4, |s| s as usize);
    let mut out = Vec::with_capacity(count * comps);
    for i in 0..count {
        for c in 0..comps {
            out.push(f32::from_bits(u32_at(&glb.bin, start + i * stride + c * 4)));
        }
    }
    (out, comps)
}

/// Joint indices of a skinned accessor (UNSIGNED_BYTE or UNSIGNED_SHORT), one per vertex.
fn joint_indices(glb: &Glb, index: usize) -> Vec<usize> {
    let acc = &glb.json["accessors"][index];
    let view = &glb.json["bufferViews"][acc["bufferView"].as_u64().expect("view") as usize];
    let count = acc["count"].as_u64().expect("count") as usize;
    let start = (view["byteOffset"].as_u64().unwrap_or(0) + acc["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let comp = acc["componentType"].as_u64().expect("componentType");
    let stride = view["byteStride"].as_u64().map_or(if comp == 5121 { 4 } else { 8 }, |s| s as usize);
    (0..count)
        .map(|i| {
            let at = start + i * stride;
            match comp {
                5121 => glb.bin[at] as usize,
                5123 => u16::from_le_bytes([glb.bin[at], glb.bin[at + 1]]) as usize,
                other => panic!("joint componentType {other}"),
            }
        })
        .collect()
}

fn tracks(glb: &Glb, clip: &str) -> Vec<Track> {
    let anims = glb.json["animations"].as_array().expect("animations");
    let anim = anims.iter().find(|a| a["name"] == clip).unwrap_or_else(|| panic!("no clip {clip}"));
    anim["channels"]
        .as_array()
        .expect("channels")
        .iter()
        .map(|ch| {
            let sampler = &anim["samplers"][ch["sampler"].as_u64().expect("sampler") as usize];
            let (times, _) = floats(glb, sampler["input"].as_u64().expect("input") as usize);
            let (values, comps) = floats(glb, sampler["output"].as_u64().expect("output") as usize);
            Track {
                node: ch["target"]["node"].as_u64().expect("node") as usize,
                path: ch["target"]["path"].as_str().expect("path").to_string(),
                linear: sampler["interpolation"].as_str().unwrap_or("LINEAR") == "LINEAR",
                times,
                values,
                comps,
            }
        })
        .collect()
}

fn node_index(glb: &Glb, name: &str) -> usize {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
    nodes.iter().position(|n| n["name"] == name).unwrap_or_else(|| panic!("node {name} missing"))
}

fn track_value(tr: &Track, t: f32) -> Vec<f32> {
    let row = |i: usize| tr.values[i * tr.comps..(i + 1) * tr.comps].to_vec();
    let last = tr.times.iter().rposition(|&x| x <= t + 1e-6).unwrap_or(0);
    if !tr.linear || last + 1 >= tr.times.len() {
        return row(last);
    }
    let (t0, t1) = (tr.times[last], tr.times[last + 1]);
    let a = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
    let (a0, a1) = (row(last), row(last + 1));
    if tr.comps == 4 {
        let q = Quat::from_slice(&a0).slerp(Quat::from_slice(&a1), a);
        vec![q.x, q.y, q.z, q.w]
    } else {
        a0.iter().zip(&a1).map(|(x, y)| x + (y - x) * a).collect()
    }
}

fn rest_trs(node: &Value) -> (Vec3, Quat) {
    let v3 = |key: &str, d: Vec3| {
        node[key].as_array().map_or(d, |a| Vec3::new(num(&a[0]), num(&a[1]), num(&a[2])))
    };
    let q = node["rotation"]
        .as_array()
        .map_or(Quat::IDENTITY, |a| Quat::from_xyzw(num(&a[0]), num(&a[1]), num(&a[2]), num(&a[3])));
    (v3("translation", Vec3::ZERO), q)
}

fn num(v: &Value) -> f32 {
    v.as_f64().expect("number") as f32
}

fn parent_of(nodes: &[Value]) -> Vec<Option<usize>> {
    let mut parent = vec![None; nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        for c in n["children"].as_array().into_iter().flatten() {
            parent[c.as_u64().expect("child") as usize] = Some(i);
        }
    }
    parent
}

/// Local (translation, rotation) of every node at time t, with the clip's tracks applied.
fn locals_at(glb: &Glb, tr: &[Track], t: f32) -> Vec<(Vec3, Quat)> {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
    let mut trs: Vec<(Vec3, Quat)> = nodes.iter().map(rest_trs).collect();
    for x in tr {
        let v = track_value(x, t);
        match x.path.as_str() {
            "translation" => trs[x.node].0 = Vec3::from_slice(&v),
            "rotation" => trs[x.node].1 = Quat::from_slice(&v),
            _ => {}
        }
    }
    trs
}

fn world_mats(glb: &Glb, locals: &[(Vec3, Quat)]) -> Vec<Mat4> {
    let parents = parent_of(glb.json["nodes"].as_array().expect("nodes"));
    fn world(i: usize, locals: &[(Vec3, Quat)], parents: &[Option<usize>]) -> Mat4 {
        let (t, r) = locals[i];
        let local = Mat4::from_rotation_translation(r, t);
        match parents[i] {
            Some(p) => world(p, locals, parents) * local,
            None => local,
        }
    }
    (0..locals.len()).map(|i| world(i, locals, &parents)).collect()
}

/// Skinned vertices (scene space, Y-up) of every mesh, tagged with the joint name they follow.
fn skinned_points(glb: &Glb, locals: &[(Vec3, Quat)]) -> Vec<(String, Vec3)> {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
    let world = world_mats(glb, locals);
    let skin = &glb.json["skins"][0];
    let joints: Vec<usize> = skin["joints"].as_array().expect("joints").iter().map(|j| j.as_u64().expect("j") as usize).collect();
    let (ibm, _) = floats(glb, skin["inverseBindMatrices"].as_u64().expect("ibm") as usize);
    let ibms: Vec<Mat4> = ibm.chunks(16).map(Mat4::from_cols_slice).collect();
    let mut out = Vec::new();
    for node in nodes.iter().filter(|n| n.get("skin").is_some() && n.get("mesh").is_some()) {
        let mesh = &glb.json["meshes"][node["mesh"].as_u64().expect("mesh") as usize];
        for prim in mesh["primitives"].as_array().expect("primitives") {
            let attrs = &prim["attributes"];
            let (pos, _) = floats(glb, attrs["POSITION"].as_u64().expect("pos") as usize);
            let jids = joint_indices(glb, attrs["JOINTS_0"].as_u64().expect("joints0") as usize);
            for (i, j) in jids.iter().enumerate() {
                let p = Vec3::new(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
                let m = world[joints[*j]] * ibms[*j];
                let name = nodes[joints[*j]]["name"].as_str().expect("joint name").to_string();
                out.push((name, m.transform_point3(p)));
            }
        }
    }
    out
}

/// Frame times of a clip: one per 60 fps frame, the last one is the clip length.
fn frame_times(len: f32) -> Vec<f32> {
    (0..=(len * FPS).round() as usize).map(|i| i as f32 / FPS).collect()
}

/// Lowest height of the hoof joint's mesh and its forward point (mean of the sole points within 2 cm).
fn hoof_at(points: &[(String, Vec3)], joint: &str) -> (f32, f32) {
    let v: Vec<Vec3> = points.iter().filter(|(n, _)| n == joint).map(|(_, p)| *p).collect();
    let low = v.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let sole: Vec<f32> = v.iter().filter(|p| p.y <= low + 0.02).map(|p| -p.z).collect();
    (low, sole.iter().sum::<f32>() / sole.len() as f32)
}

fn max_pitch_deg(glb: &Glb, joint: &str, clip: &str, len: f32) -> f32 {
    let node = node_index(glb, joint);
    let rest = rest_trs(&glb.json["nodes"][node]).1;
    let tr = tracks(glb, clip);
    frame_times(len)
        .iter()
        .map(|&t| {
            let q = locals_at(glb, &tr, t)[node].1;
            (rest.conjugate() * q).normalize().w.abs().min(1.0).acos().to_degrees() * 2.0
        })
        .fold(0.0, f32::max)
}

#[test]
fn horse_clip_every_glb_has_all_clips_and_saddle() {
    for coat in COATS {
        let glb = load_glb(coat);
        let names: Vec<&str> = glb.json["animations"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str()).collect();
        for (clip, _, _) in CLIPS {
            assert!(names.contains(&clip), "horse_{coat}.glb has no {clip} clip");
        }
        let joints: Vec<&str> = glb.json["skins"][0]["joints"].as_array().unwrap().iter().map(|j| glb.json["nodes"][j.as_u64().unwrap() as usize]["name"].as_str().unwrap()).collect();
        assert!(joints.contains(&"saddle"), "horse_{coat}.glb has no saddle joint");
    }
}

#[test]
fn horse_clip_lengths_are_not_scaled() {
    for coat in COATS {
        let glb = load_glb(coat);
        for (clip, len, _) in CLIPS {
            let tr = tracks(&glb, clip);
            let end = tr.iter().flat_map(|t| t.times.last().copied()).fold(0.0, f32::max);
            assert!((end - len).abs() <= DUR_TOL_S, "horse_{coat} {clip}: {end:.3} s, table {len} s");
        }
    }
}

#[test]
fn horse_clip_loops_close_on_the_same_pose() {
    for coat in COATS {
        let glb = load_glb(coat);
        for (clip, len, looping) in CLIPS {
            if !looping {
                continue;
            }
            let tr = tracks(&glb, clip);
            let a = world_mats(&glb, &locals_at(&glb, &tr, 0.0));
            let b = world_mats(&glb, &locals_at(&glb, &tr, len));
            for (i, (x, y)) in a.iter().zip(&b).enumerate() {
                let diff = (x.to_cols_array().iter().zip(y.to_cols_array()).map(|(p, q)| (p - q).abs())).fold(0.0, f32::max);
                assert!(diff <= LOOP_TOL, "horse_{coat} {clip} node {i} first/last differ by {diff}");
            }
        }
    }
}

#[test]
fn horse_clip_spine_and_chest_pitch_within_limit() {
    for coat in COATS {
        let glb = load_glb(coat);
        for (clip, len, _) in CLIPS {
            for joint in ["spine", "chest"] {
                let p = max_pitch_deg(&glb, joint, clip, len);
                assert!(p <= SPINE_CHEST_MAX_DEG + 0.05, "horse_{coat} {clip} {joint} pitches {p:.2} deg");
            }
        }
    }
}

#[test]
fn horse_clip_walk_and_trot_hooves_stand_and_do_not_slide() {
    let glb = load_glb("bay");
    for (clip, speed) in [("walk", WALK_SPEED), ("trot", TROT_SPEED)] {
        let len = CLIPS.iter().find(|c| c.0 == clip).unwrap().1;
        let tr = tracks(&glb, clip);
        let times = frame_times(len);
        let seq: Vec<Vec<(String, Vec3)>> = times.iter().map(|&t| skinned_points(&glb, &locals_at(&glb, &tr, t))).collect();
        for joint in LEGS {
            let hoof: Vec<(f32, f32)> = seq.iter().map(|p| hoof_at(p, joint)).collect();
            let planted: Vec<bool> = hoof.iter().map(|h| h.0 <= TOUCH_M).collect();
            for (i, &(low, _)) in hoof.iter().enumerate() {
                if planted[i] {
                    assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "{clip} {joint} frame {i}: planted at {low:.3} m");
                }
            }
            // each stance: forward point moves back at the gait speed (the body is still)
            let mut i = 0;
            while i < times.len() {
                if !planted[i] {
                    i += 1;
                    continue;
                }
                let start = i;
                while i + 1 < times.len() && planted[i + 1] {
                    i += 1;
                }
                if i > start {
                    let dt = times[i] - times[start];
                    let moved = hoof[i].1 - hoof[start].1;
                    let slide = (moved + speed * dt).abs();
                    assert!(slide < SLIDE_MAX_M, "{clip} {joint}: stance {:.2}-{:.2} s slides {slide:.3} m", times[start], times[i]);
                }
                i += 1;
            }
        }
    }
}

#[test]
fn horse_clip_gallop_hooves_touch_once_per_stride_and_never_sink() {
    let glb = load_glb("bay");
    let tr = tracks(&glb, "gallop");
    let times = frame_times(0.5);
    let seq: Vec<Vec<(String, Vec3)>> = times.iter().map(|&t| skinned_points(&glb, &locals_at(&glb, &tr, t))).collect();
    for joint in LEGS {
        let low: Vec<f32> = seq.iter().map(|p| hoof_at(p, joint).0).collect();
        assert!(low.iter().all(|&h| h >= HOOF_LOW_M), "gallop {joint} sinks below the ground");
        // one stride = frames 0..n-1 (the last frame repeats frame 0); count touchdowns around the loop
        let stride = &low[..low.len() - 1];
        let touches = (0..stride.len())
            .filter(|&i| stride[i] > HOOF_HIGH_M && stride[(i + 1) % stride.len()] <= HOOF_HIGH_M)
            .count();
        assert_eq!(touches, 1, "gallop {joint} touches the ground {touches} times per stride");
    }
}

#[test]
fn horse_clip_rear_keeps_both_hind_hooves_planted() {
    let glb = load_glb("bay");
    let tr = tracks(&glb, "rear");
    for t in frame_times(0.9) {
        let p = skinned_points(&glb, &locals_at(&glb, &tr, t));
        for joint in HIND {
            let (low, _) = hoof_at(&p, joint);
            assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "rear {joint} at {low:.3} m at {t:.2} s");
        }
    }
}

#[test]
fn horse_clip_graze_muzzle_reaches_the_grass_and_never_below() {
    let glb = load_glb("bay");
    let tr = tracks(&glb, "graze");
    let mut lowest = f32::INFINITY;
    for t in frame_times(3.0) {
        let p = skinned_points(&glb, &locals_at(&glb, &tr, t));
        let muzzle = p.iter().filter(|(n, _)| n == "head" || n == "jaw").map(|(_, v)| v.y).fold(f32::INFINITY, f32::min);
        lowest = lowest.min(muzzle);
    }
    assert!(lowest >= HOOF_LOW_M, "graze muzzle sinks to {lowest:.3} m");
    assert!(lowest <= GRAZE_MUZZLE_MAX_M, "graze muzzle stays {lowest:.3} m above the grass");
}

#[test]
fn horse_clip_die_lies_on_the_ground_and_never_sinks() {
    let glb = load_glb("bay");
    let tr = tracks(&glb, "die");
    let mut last_low = 0.0;
    for t in frame_times(1.2) {
        let p = skinned_points(&glb, &locals_at(&glb, &tr, t));
        let low = p.iter().map(|(_, v)| v.y).fold(f32::INFINITY, f32::min);
        assert!(low >= HOOF_LOW_M, "die sinks to {low:.3} m at {t:.2} s");
        last_low = low;
    }
    assert!(last_low <= HOOF_HIGH_M, "die ends {last_low:.3} m above the ground");
}
