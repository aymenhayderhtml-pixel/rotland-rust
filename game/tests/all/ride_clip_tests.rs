//! R52-04: the six rider clips, read straight from the baked human_player.glb (see tools/blender/characters/poses_ride.py).
//! Angles are degrees relative to each bone's rest pose (a bone at rest reads 0). Positions are world metres in the
//! model's space; the pelvis (hips) is the centre. Right is +X, left is -X, forward is -Z (glTF, the rig's convention).

use glam::{EulerRot, Mat4, Quat, Vec3};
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
const BARREL_HALF_M: f32 = 0.25; // new: DECISIONS 2026-12-02 (R52-04: horse barrel half-width at knee height, max |x| of horse_bay.glb vertices 0.2-0.4 m under the saddle)
const CLEAR_M: f32 = BARREL_HALF_M - 0.02; // new: DECISIONS 2026-12-02 (R52-04 lead: knees press against the 0.25 m barrel; this rig cannot hold them further out)
const KNEE_LAT_M: (f32, f32) = (0.23, 0.34); // new: DECISIONS 2026-12-02 (R52-04 lead: knee on the barrel line, never a splits pose)
const SOLE_LAT_M: (f32, f32) = (0.28, 0.33); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: sole centre lateral, not wider than the knees)
const SOLE_DOWN_M: (f32, f32) = (0.64, 0.72); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: sole this far below the pelvis joint)
const SOLE_FWD_M: (f32, f32) = (-0.12, 0.08); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: 0.12 m ahead to 0.08 m behind the pelvis; ahead is -Z)
const SHIN_BACK_DEG: (f32, f32) = (-10.0, 45.0); // new: DECISIONS 2026-12-02 (R52-04 lead: short thigh, so the shin leans back to keep the heel near the hip)
const SHIN_MARGIN_DEG: f32 = 5.0; // new: DECISIONS 2026-12-02 (R52-04: walk, trot and gallop shins may lean 5 deg more)
const KNEE_BEND_MAX_DEG: f32 = 120.0; // new: DECISIONS 2026-12-02 (R52-04: knee clearly bent, thigh-shin angle at most 120 deg)
const WALK_MARGIN_M: f32 = 0.05; // data: coordinator brief (walk, trot and gallop keep the feet within 0.05 m of ride_idle)
/// Sole centre in the foot node's own frame, measured on the foot mesh of human_player.glb (standing rest).
const SOLE_LOCAL: Vec3 = Vec3::new(0.0, 0.1073, -0.0201); // new: DECISIONS 2026-12-02 (R52-04 measured foot-mesh sole centre)
const HAND_GAP_M: f32 = 0.20; // new: DECISIONS 2026-12-02 (R52-04: hands held close, at most 20 cm apart)
const ELBOW_OUT_M: f32 = 0.25; // new: DECISIONS 2026-12-02 (R52-04: elbows beside the body, at most 25 cm out)
const GALLOP_LEAN_DEG: (f32, f32) = (-16.0, -6.0); // new: DECISIONS 2026-12-02 (R52-04: forward lean from the hips in the gallop)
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

fn parent_of(glb: &Glb, node: usize) -> Option<usize> {
    glb.json["nodes"].as_array()?.iter().position(|n| n["children"].as_array().is_some_and(|c| c.iter().any(|k| k.as_u64() == Some(node as u64))))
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
    /// Local transform of a node at time t: animated for bones in the clip, rest for everything else.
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

    /// World position of a bone's origin (its joint) at time t, through every parent node.
    fn world(&self, glb: &Glb, bone: &str, t: f32) -> Vec3 {
        self.world_mat(glb, bone, t).transform_point3(Vec3::ZERO)
    }

    /// World transform of a bone's node at time t, through every parent node.
    fn world_mat(&self, glb: &Glb, bone: &str, t: f32) -> Mat4 {
        let mut m = Mat4::IDENTITY;
        let mut node = Some(node_index(glb, bone));
        while let Some(n) = node {
            let name = glb.json["nodes"][n]["name"].as_str().unwrap_or("");
            let local = if BONES.contains(&name) {
                let b = self.bone(glb, name, t);
                Mat4::from_rotation_translation(b.rot, b.pos)
            } else {
                let r = &glb.json["nodes"][n];
                Mat4::from_rotation_translation(json_quat(&r["rotation"]), json_vec(&r["translation"]))
            };
            m = local * m;
            node = parent_of(glb, n);
        }
        m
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

fn in_band_margin(v: f32, band: (f32, f32), margin: f32) -> bool {
    v >= band.0 - margin && v <= band.1 + margin
}

#[test]
fn ride_seated_knees_and_soles_hang_within_the_targets() {
    // Positions from the pelvis joint (hips). Right is +X (sign 1), left is -X (sign -1). Ahead is -Z.
    // ride_idle meets the bands exactly; walk, trot and gallop may move the feet 0.05 m.
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        let margin = if name == "ride_idle" { 0.0 } else { WALK_MARGIN_M };
        for t in sample_times(c.len) {
            let hip = c.world(&glb, "hips", t);
            for (side, sign) in [("R", 1.0_f32), ("L", -1.0)] {
                let knee = c.world(&glb, &format!("shin_{side}"), t) - hip;
                let sole = c.world_mat(&glb, &format!("foot_{side}"), t).transform_point3(SOLE_LOCAL) - hip;
                let (kx, sx) = (knee.x * sign, sole.x * sign);
                assert!(in_band_margin(kx, KNEE_LAT_M, margin), "{name} knee_{side} at {t:.3} s: lateral {kx:.3} m (needs {KNEE_LAT_M:?})");
                assert!(in_band_margin(sx, SOLE_LAT_M, margin), "{name} sole_{side} at {t:.3} s: lateral {sx:.3} m (needs {SOLE_LAT_M:?})");
                assert!(in_band_margin(-sole.y, SOLE_DOWN_M, margin), "{name} sole_{side} at {t:.3} s: {:.3} m below the pelvis (needs {SOLE_DOWN_M:?})", -sole.y);
                assert!(in_band_margin(sole.z, SOLE_FWD_M, margin), "{name} sole_{side} at {t:.3} s: fore-aft {:.3} m (needs {SOLE_FWD_M:?}, ahead is negative)", sole.z);
            }
        }
    }
}

#[test]
fn ride_seated_shins_hang_about_vertical_and_knees_stay_bent() {
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        let margin = if name == "ride_idle" { 0.0 } else { SHIN_MARGIN_DEG };
        for t in sample_times(c.len) {
            let hip = c.world(&glb, "hips", t);
            for side in ["R", "L"] {
                let knee = c.world(&glb, &format!("shin_{side}"), t) - hip;
                let ankle = c.world(&glb, &format!("foot_{side}"), t) - hip;
                let hip_joint = c.world(&glb, &format!("thigh_{side}"), t) - hip;
                let shin = ankle - knee;
                let back = shin.z.atan2(-shin.y).to_degrees();
                assert!(in_band_margin(back, SHIN_BACK_DEG, margin), "{name} shin_{side} at {t:.3} s leans {back:+.1} deg back (needs {SHIN_BACK_DEG:?})");
                let up = hip_joint - knee;
                let bend = up.angle_between(shin).to_degrees();
                assert!(bend <= KNEE_BEND_MAX_DEG, "{name} knee_{side} at {t:.3} s bends {bend:.1} deg between thigh and shin (max {KNEE_BEND_MAX_DEG})");
            }
        }
    }
}

#[test]
fn ride_mount_and_dismount_knees_pass_over_or_outside_the_barrel() {
    // The saddle top is the seated pelvis height (ride_idle frame 0). A knee below it must be CLEAR_M outside.
    let glb = load_glb();
    let saddle_y = clip(&glb, "ride_idle").world(&glb, "hips", 0.0).y;
    for name in ["ride_mount", "ride_dismount"] {
        let c = clip(&glb, name);
        for t in sample_times(c.len) {
            let hips = c.world(&glb, "hips", t);
            for knee in ["shin_R", "shin_L"] {
                let k = c.world(&glb, knee, t);
                let side = (k.x - hips.x).abs();
                assert!(
                    k.y >= saddle_y || side >= CLEAR_M,
                    "{name} {knee} at {t:.3} s: {side:.3} m from the pelvis centre and {:.3} m below the saddle top",
                    saddle_y - k.y
                );
            }
        }
    }
}

#[test]
fn ride_reins_are_held_close_in_front_with_elbows_beside_the_body() {
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        for t in sample_times(c.len) {
            let hips = c.world(&glb, "hips", t);
            let (hr, hl) = (c.world(&glb, "hand_R", t), c.world(&glb, "hand_L", t));
            assert!((hr - hl).x.abs() <= HAND_GAP_M, "{name} at {t:.3} s: hands {:.3} m apart", (hr - hl).x.abs());
            assert!(hips.z - hr.z >= 0.15 && hips.z - hl.z >= 0.15, "{name} at {t:.3} s: hands are not in front of the hips");
            for elbow in ["forearm_R", "forearm_L"] {
                let out = (c.world(&glb, elbow, t).x - hips.x).abs();
                assert!(out <= ELBOW_OUT_M, "{name} {elbow} at {t:.3} s is {out:.3} m out: elbows stretched out");
            }
        }
    }
}

#[test]
fn ride_gallop_leans_forward_from_the_hips() {
    let glb = load_glb();
    let c = clip(&glb, "ride_gallop");
    for t in sample_times(c.len) {
        let x = c.bone(&glb, "spine", t).rel_x_deg();
        assert!(in_band(x, GALLOP_LEAN_DEG), "gallop spine X {x:.1} deg at {t:.3} s (band {GALLOP_LEAN_DEG:?})");
    }
}
