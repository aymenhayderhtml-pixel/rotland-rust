//! R52-04: the six rider clips, read straight from the baked human_player.glb (see tools/blender/characters/poses_ride.py).
//! Angles are degrees relative to each bone's rest pose, so a bone at rest reads 0.
//! X positive = forward for thighs and forearms; shin X negative = knee bends backward (poses_car.py header).

use glam::{EulerRot, Quat, Vec3};
use serde_json::Value;

const CLIPS: [(&str, f32, bool); 6] = [
    ("ride_idle", 2.0, true),
    ("ride_walk", 1.0, true),
    ("ride_trot", 0.7, true),
    ("ride_gallop", 0.5, true),
    ("ride_mount", 1.0, false),
    ("ride_dismount", 1.2, false),
];
const SEATED: [&str; 4] = ["ride_idle", "ride_walk", "ride_trot", "ride_gallop"];
const BONES: [&str; 17] = [
    "hips", "spine", "chest", "neck", "head", "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
    "thigh_R", "shin_R", "foot_R", "thigh_L", "shin_L", "foot_L",
];
const DUR_TOL_S: f32 = 1.0 / 60.0; // new: DECISIONS 2026-12-02 (R52-04: length within one frame at 60 fps)
const LOOP_TOL_DEG: f32 = 2.0; // new: DECISIONS 2026-12-02 (R52-04: first and last pose within 2 deg, every bone)
const POS_TOL_M: f32 = 0.002; // new: DECISIONS 2026-12-02 (R52-04: hips within 2 mm)
const STAND_LEG_DEG: f32 = 2.0; // new: DECISIONS 2026-12-02 (R52-04: legs at rest within 2 deg when standing)
const GALLOP_THIGH_DEG: (f32, f32) = (70.0, 95.0); // data: spec R52-04 (ride_gallop thigh X 75-90, test band 70-95)
const GALLOP_SHIN_DEG: (f32, f32) = (-105.0, -80.0); // data: spec R52-04 (ride_gallop shin X -85 to -100, band -105 to -80)
const IDLE_FOREARM_DEG: (f32, f32) = (35.0, 60.0); // data: spec R52-04 (ride_idle forearm X 40-55, band 35-60)
const SEAT_SHIN_DEG: (f32, f32) = (-105.0, -60.0); // new: DECISIONS 2026-12-02 (R52-04: a seated knee always bends backward)
const SAMPLE_S: f32 = 1.0 / 120.0; // new: DECISIONS 2026-12-02 (R52-04: test samples 120 times a second)

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

struct Channel {
    node: usize,
    rotation: bool,
    times: Vec<f32>,
    values: Vec<Vec<f32>>,
}

struct Clip {
    len: f32,
    chans: Vec<Channel>,
}

struct Bone {
    rot: Quat,
    pos: Vec3,
    rest_rot: Quat,
    rest_pos: Vec3,
}

impl Bone {
    fn rel_x_deg(&self) -> f32 {
        let (x, _, _) = (self.rest_rot.inverse() * self.rot).to_euler(EulerRot::XYZ);
        x.to_degrees()
    }
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn load_glb() -> Glb {
    let bytes = std::fs::read(paths::repo_path("assets/models/characters/human_player.glb")).expect("read human_player.glb");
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

/// Every float of an accessor, flattened (SCALAR, VEC3 or VEC4).
fn floats(glb: &Glb, index: usize) -> Vec<f32> {
    let acc = &glb.json["accessors"][index];
    let view = &glb.json["bufferViews"][acc["bufferView"].as_u64().expect("view") as usize];
    let count = acc["count"].as_u64().expect("count") as usize;
    let comps = match acc["type"].as_str().expect("type") {
        "SCALAR" => 1,
        "VEC3" => 3,
        "VEC4" => 4,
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
    out
}

fn load_clip(glb: &Glb, name: &str) -> Option<Clip> {
    let anim = glb.json["animations"].as_array()?.iter().find(|a| a["name"] == name)?;
    let mut chans = Vec::new();
    for c in anim["channels"].as_array()? {
        let path = c["target"]["path"].as_str()?;
        if path != "rotation" && path != "translation" {
            continue;
        }
        let sampler = &anim["samplers"][c["sampler"].as_u64()? as usize];
        let times = floats(glb, sampler["input"].as_u64()? as usize);
        let out = floats(glb, sampler["output"].as_u64()? as usize);
        let comps = if path == "rotation" { 4 } else { 3 };
        chans.push(Channel {
            node: c["target"]["node"].as_u64()? as usize,
            rotation: path == "rotation",
            times,
            values: out.chunks(comps).map(|v| v.to_vec()).collect(),
        });
    }
    let len = chans.iter().filter_map(|c| c.times.last().copied()).fold(0.0, f32::max);
    Some(Clip { len, chans })
}

impl Channel {
    /// Linear value at time t. Rotation keys flip sign to the shorter side first.
    fn at(&self, t: f32) -> Vec<f32> {
        let n = self.times.len();
        if t <= self.times[0] {
            return self.values[0].clone();
        }
        if t >= self.times[n - 1] {
            return self.values[n - 1].clone();
        }
        let i = self.times.partition_point(|&x| x <= t) - 1;
        let s = (t - self.times[i]) / (self.times[i + 1] - self.times[i]);
        let (a, mut b) = (self.values[i].clone(), self.values[i + 1].clone());
        if self.rotation && a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() < 0.0 {
            b.iter_mut().for_each(|v| *v = -*v);
        }
        a.iter().zip(&b).map(|(p, q)| p + (q - p) * s).collect()
    }
}

fn node_index(glb: &Glb, name: &str) -> usize {
    glb.json["nodes"].as_array().expect("nodes").iter().position(|n| n["name"] == name).unwrap_or_else(|| panic!("no node {name}"))
}

fn json_quat(v: &Value) -> Quat {
    match v.as_array() {
        Some(a) => Quat::from_xyzw(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32, a[3].as_f64().unwrap() as f32),
        None => Quat::IDENTITY,
    }
}

fn json_vec(v: &Value) -> Vec3 {
    match v.as_array() {
        Some(a) => Vec3::new(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32),
        None => Vec3::ZERO,
    }
}

impl Clip {
    fn bone(&self, glb: &Glb, bone: &str, t: f32) -> Bone {
        let node = node_index(glb, bone);
        let rest = &glb.json["nodes"][node];
        let rest_rot = json_quat(&rest["rotation"]);
        let rest_pos = json_vec(&rest["translation"]);
        let (mut rot, mut pos) = (rest_rot, rest_pos);
        for ch in self.chans.iter().filter(|c| c.node == node) {
            let v = ch.at(t);
            if ch.rotation {
                rot = Quat::from_xyzw(v[0], v[1], v[2], v[3]).normalize();
            } else {
                pos = Vec3::new(v[0], v[1], v[2]);
            }
        }
        Bone { rot, pos, rest_rot, rest_pos }
    }
}

fn angle_deg(a: Quat, b: Quat) -> f32 {
    2.0 * a.dot(b).abs().min(1.0).acos().to_degrees()
}

fn clip(glb: &Glb, name: &str) -> Clip {
    load_clip(glb, name).unwrap_or_else(|| panic!("human_player.glb has no {name} clip"))
}

/// Sample times over [0, len], every SAMPLE_S, ending exactly at len.
fn sample_times(len: f32) -> Vec<f32> {
    let n = (len / SAMPLE_S).round() as usize;
    (0..=n).map(|i| (i as f32 * SAMPLE_S).min(len)).collect()
}

fn in_band(v: f32, band: (f32, f32)) -> bool {
    v >= band.0 && v <= band.1
}

#[test]
fn ride_clips_exist_on_the_player_model() {
    let glb = load_glb();
    for (name, _, _) in CLIPS {
        assert!(load_clip(&glb, name).is_some(), "human_player.glb has no {name} clip");
    }
}

#[test]
fn ride_clip_lengths_match_spec_within_one_frame() {
    let glb = load_glb();
    for (name, spec, _) in CLIPS {
        let c = clip(&glb, name);
        assert!((c.len - spec).abs() <= DUR_TOL_S, "{name}: {:.4} s, spec {spec} s", c.len);
    }
}

#[test]
fn ride_loop_clips_close_on_the_same_pose() {
    let glb = load_glb();
    for (name, _, looping) in CLIPS {
        if !looping {
            continue;
        }
        let c = clip(&glb, name);
        for bone in BONES {
            let (a, b) = (c.bone(&glb, bone, 0.0), c.bone(&glb, bone, c.len));
            let d = angle_deg(a.rot, b.rot);
            assert!(d <= LOOP_TOL_DEG, "{name} {bone}: first and last frame differ by {d:.2} deg");
            assert!((a.pos - b.pos).length() <= POS_TOL_M, "{name} {bone}: first and last position differ");
        }
    }
}

#[test]
fn ride_mount_ends_in_the_ride_idle_pose() {
    let glb = load_glb();
    let (mount, idle) = (clip(&glb, "ride_mount"), clip(&glb, "ride_idle"));
    for bone in BONES {
        let (end, start) = (mount.bone(&glb, bone, mount.len), idle.bone(&glb, bone, 0.0));
        let d = angle_deg(end.rot, start.rot);
        assert!(d <= LOOP_TOL_DEG, "ride_mount ends {d:.2} deg away from ride_idle frame 0 on {bone}");
    }
}

#[test]
fn ride_dismount_ends_standing_on_the_feet() {
    let glb = load_glb();
    let c = clip(&glb, "ride_dismount");
    let hips = c.bone(&glb, "hips", c.len);
    assert!((hips.pos.y - hips.rest_pos.y).abs() <= POS_TOL_M, "dismount ends with hips {:.3} m off standing", hips.pos.y - hips.rest_pos.y);
    for leg in ["thigh_R", "shin_R", "thigh_L", "shin_L"] {
        let x = c.bone(&glb, leg, c.len).rel_x_deg();
        assert!(x.abs() <= STAND_LEG_DEG, "dismount ends with {leg} at {x:.1} deg");
    }
}

#[test]
fn ride_gallop_legs_grip_within_the_spec_angles() {
    let glb = load_glb();
    let c = clip(&glb, "ride_gallop");
    for t in sample_times(c.len) {
        for leg in ["thigh_R", "thigh_L"] {
            let x = c.bone(&glb, leg, t).rel_x_deg();
            assert!(in_band(x, GALLOP_THIGH_DEG), "gallop {leg} X {x:.1} deg at {t:.3} s (band {GALLOP_THIGH_DEG:?})");
        }
        for shin in ["shin_R", "shin_L"] {
            let x = c.bone(&glb, shin, t).rel_x_deg();
            assert!(in_band(x, GALLOP_SHIN_DEG), "gallop {shin} X {x:.1} deg at {t:.3} s (band {GALLOP_SHIN_DEG:?})");
        }
    }
}

#[test]
fn ride_seated_knees_bend_backward_in_every_frame() {
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        for t in sample_times(c.len) {
            for shin in ["shin_R", "shin_L"] {
                let x = c.bone(&glb, shin, t).rel_x_deg();
                assert!(in_band(x, SEAT_SHIN_DEG), "{name} {shin} X {x:.1} deg at {t:.3} s: the knee bends the wrong way");
            }
        }
    }
}

#[test]
fn ride_idle_elbows_bend_forward_with_the_reins() {
    let glb = load_glb();
    let c = clip(&glb, "ride_idle");
    for t in sample_times(c.len) {
        for arm in ["forearm_R", "forearm_L"] {
            let x = c.bone(&glb, arm, t).rel_x_deg();
            assert!(in_band(x, IDLE_FOREARM_DEG), "ride_idle {arm} X {x:.1} deg at {t:.3} s (band {IDLE_FOREARM_DEG:?})");
        }
    }
}
