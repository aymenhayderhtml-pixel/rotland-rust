//! R51-05: reads the exported horse .glb files: clips, skinned points, node positions and pitches.
//! glTF is Y-up: height = y, horse forward = -z. Only glam and serde_json are used.

use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

pub const COATS: [&str; 4] = ["bay", "chestnut", "black", "dapple"];
pub const FPS: f32 = 60.0;

pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

pub struct Track {
    node: usize,
    path: String,
    linear: bool,
    times: Vec<f32>,
    values: Vec<f32>,
    comps: usize,
}

/// One frame of a clip: every node's local (translation, rotation) and world matrix.
pub struct Pose {
    pub locals: Vec<(Vec3, Quat)>,
    pub world: Vec<Mat4>,
}

pub fn load_glb(coat: &str) -> Glb {
    let rel = format!("assets/models/animals/horse_{coat}.glb");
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

/// Joint index per vertex (UNSIGNED_BYTE or UNSIGNED_SHORT accessor).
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

pub fn tracks(glb: &Glb, clip: &str) -> Vec<Track> {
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

pub fn clip_length(glb: &Glb, clip: &str) -> f32 {
    tracks(glb, clip).iter().flat_map(|t| t.times.last().copied()).fold(0.0, f32::max)
}

pub fn node_index(glb: &Glb, name: &str) -> usize {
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
    let v3 = |key: &str, d: Vec3| node[key].as_array().map_or(d, |a| Vec3::new(num(&a[0]), num(&a[1]), num(&a[2])));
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

/// Frame times of a clip: one per 60 fps frame; the last one is the clip length.
pub fn frame_times(len: f32) -> Vec<f32> {
    (0..=(len * FPS).round() as usize).map(|i| i as f32 / FPS).collect()
}

/// The pose of a clip at time t (tracks applied to the rest pose).
pub fn pose_at(glb: &Glb, tr: &[Track], t: f32) -> Pose {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
    let mut locals: Vec<(Vec3, Quat)> = nodes.iter().map(rest_trs).collect();
    for x in tr {
        let v = track_value(x, t);
        match x.path.as_str() {
            "translation" => locals[x.node].0 = Vec3::from_slice(&v),
            "rotation" => locals[x.node].1 = Quat::from_slice(&v),
            _ => {}
        }
    }
    let parents = parent_of(nodes);
    fn world(i: usize, l: &[(Vec3, Quat)], p: &[Option<usize>]) -> Mat4 {
        let local = Mat4::from_rotation_translation(l[i].1, l[i].0);
        match p[i] {
            Some(k) => world(k, l, p) * local,
            None => local,
        }
    }
    let world = (0..nodes.len()).map(|i| world(i, &locals, &parents)).collect();
    Pose { locals, world }
}

/// Position of a named node in glTF scene space.
pub fn node_pos(glb: &Glb, pose: &Pose, name: &str) -> Vec3 {
    pose.world[node_index(glb, name)].w_axis.truncate()
}

/// Pitch of a named bone about its own X axis, in degrees, positive = nose up for body bones.
/// The root's local X points along world -X, so its sign is flipped.
pub fn pitch_deg(glb: &Glb, pose: &Pose, name: &str) -> f32 {
    let n = node_index(glb, name);
    let rest = rest_trs(&glb.json["nodes"][n]).1;
    let mut rel = (rest.conjugate() * pose.locals[n].1).normalize();
    if rel.w < 0.0 {
        rel = -rel; // q and -q are the same rotation
    }
    let deg = (2.0 * rel.x.atan2(rel.w)).to_degrees();
    if name == "root" { -deg } else { deg }
}

/// Skinned vertices of the horse mesh in scene space, each tagged with its joint's name.
pub fn skinned_points(glb: &Glb, pose: &Pose) -> Vec<(String, Vec3)> {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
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
                let m = pose.world[joints[*j]] * ibms[*j];
                let name = nodes[joints[*j]]["name"].as_str().expect("joint name").to_string();
                out.push((name, m.transform_point3(p)));
            }
        }
    }
    out
}

/// Lowest height of one joint's skin, and the forward (-z) of its sole: mean of points within 2 cm of the lowest.
pub fn hoof_at(points: &[(String, Vec3)], joint: &str) -> (f32, f32) {
    let v: Vec<Vec3> = points.iter().filter(|(n, _)| n == joint).map(|(_, p)| *p).collect();
    let low = v.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let sole: Vec<f32> = v.iter().filter(|p| p.y <= low + 0.02).map(|p| -p.z).collect();
    (low, sole.iter().sum::<f32>() / sole.len() as f32)
}

/// Lowest height of all skin points whose joint name is in `names`.
pub fn lowest_of(points: &[(String, Vec3)], names: &[&str]) -> f32 {
    points.iter().filter(|(n, _)| names.contains(&n.as_str())).map(|(_, p)| p.y).fold(f32::INFINITY, f32::min)
}

/// Mean position (scene space) of the sole points of one hoof: points within 2 cm of its lowest.
pub fn sole_xyz(points: &[(String, Vec3)], joint: &str) -> Vec3 {
    let v: Vec<Vec3> = points.iter().filter(|(n, _)| n == joint).map(|(_, p)| *p).collect();
    let low = v.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let sole: Vec<Vec3> = v.into_iter().filter(|p| p.y <= low + 0.02).collect();
    sole.iter().copied().sum::<Vec3>() / sole.len() as f32
}

/// Side view of a point: (forward, height) in metres. Forward is -z in glTF, height is y.
pub fn side(p: Vec3) -> (f32, f32) {
    (-p.z, p.y)
}

/// Angle of the segment top -> bottom from the downward vertical, in degrees (side view).
pub fn from_vertical_deg(top: (f32, f32), bottom: (f32, f32)) -> f32 {
    (bottom.0 - top.0).abs().atan2(top.1 - bottom.1).to_degrees()
}

/// Interior angle at `mid` between mid -> a and mid -> b, in degrees (180 = straight), side view.
pub fn joint_angle_deg(a: (f32, f32), mid: (f32, f32), b: (f32, f32)) -> f32 {
    let (u, v) = ((a.0 - mid.0, a.1 - mid.1), (b.0 - mid.0, b.1 - mid.1));
    let cos = (u.0 * v.0 + u.1 * v.1) / ((u.0 * u.0 + u.1 * u.1).sqrt() * (v.0 * v.0 + v.1 * v.1).sqrt());
    cos.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Signed bend of one leg in the side view: the angle from the upper bone (joint -> knee/hock) to the
/// cannon (knee/hock -> paw), in degrees. Positive = the cannon is turned toward the horse's front.
/// Front rest pose: about -2.7; hind rest pose: about +24.7.
pub fn signed_bend_deg(joint: (f32, f32), knee: (f32, f32), paw: (f32, f32)) -> f32 {
    let (u, c) = ((knee.0 - joint.0, knee.1 - joint.1), (paw.0 - knee.0, paw.1 - knee.1));
    let cross = u.0 * c.1 - u.1 * c.0;
    let dot = u.0 * c.0 + u.1 * c.1;
    cross.atan2(dot).to_degrees()
}

/// Rotation of a lower leg bone relative to its rest pose, about its own local X axis (the rig's bend
/// axis), in degrees. Compares the node's local rotation with its rest local rotation, so a roll of the
/// whole body does not change it.
pub fn local_bend_deg(glb: &Glb, pose: &Pose, name: &str) -> f32 {
    let n = node_index(glb, name);
    let rest = rest_trs(&glb.json["nodes"][n]).1;
    let mut delta = (rest.conjugate() * pose.locals[n].1).normalize();
    if delta.w < 0.0 {
        delta = -delta;
    }
    (2.0 * delta.x.atan2(delta.w)).to_degrees()
}
