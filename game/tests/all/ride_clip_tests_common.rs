//! R52-04: the six rider clips, read straight from the baked human_player.glb (see tools/blender/characters/poses_ride.py).
//! Angles are degrees relative to each bone's rest pose (a bone at rest reads 0). Positions are world metres in the
//! model's space; the pelvis (hips) is the centre. Right is +X, left is -X, forward is -Z (glTF, the rig's convention).

pub use glam::{EulerRot, Mat4, Quat, Vec3};

pub use serde_json::Value;

pub const CLIPS: [(&str, f32, bool); 6] = [
    ("ride_idle", 2.0, true),
    ("ride_walk", 1.0, true),
    ("ride_trot", 0.7, true),
    ("ride_gallop", 0.5, true),
    ("ride_mount", 1.0, false),
    ("ride_dismount", 1.2, false),
];

pub const SEATED: [&str; 4] = ["ride_idle", "ride_walk", "ride_trot", "ride_gallop"];

pub const BONES: [&str; 17] = [
    "hips", "spine", "chest", "neck", "head", "upper_arm_R", "forearm_R", "hand_R", "upper_arm_L", "forearm_L", "hand_L",
    "thigh_R", "shin_R", "foot_R", "thigh_L", "shin_L", "foot_L",
];

pub const DUR_TOL_S: f32 = 1.0 / 60.0; // new: DECISIONS 2026-12-02 (R52-04: length within one frame at 60 fps)

pub const LOOP_TOL_DEG: f32 = 2.0; // new: DECISIONS 2026-12-02 (R52-04: first and last pose within 2 deg, every bone)

pub const POS_TOL_M: f32 = 0.002; // new: DECISIONS 2026-12-02 (R52-04: hips within 2 mm)

pub const STAND_LEG_DEG: f32 = 2.0; // new: DECISIONS 2026-12-02 (R52-04: legs at rest within 2 deg when standing)

pub const BARREL_HALF_M: f32 = 0.25; // new: DECISIONS 2026-12-02 (R52-04: horse barrel half-width at knee height, max |x| of horse_bay.glb vertices 0.2-0.4 m under the saddle)

pub const CLEAR_M: f32 = BARREL_HALF_M - 0.02; // new: DECISIONS 2026-12-02 (R52-04 lead: knees press against the 0.25 m barrel; this rig cannot hold them further out)

pub const KNEE_LAT_M: (f32, f32) = (0.23, 0.34); // new: DECISIONS 2026-12-02 (R52-04 lead: knee on the barrel line, never a splits pose)

pub const SOLE_LAT_M: (f32, f32) = (0.28, 0.33); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: sole centre lateral, not wider than the knees)

pub const SOLE_DOWN_M: (f32, f32) = (0.64, 0.72); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: sole this far below the pelvis joint)

pub const SOLE_FWD_M: (f32, f32) = (-0.12, 0.08); // new: DECISIONS 2026-12-02 (R52-04 coordinator target: 0.12 m ahead to 0.08 m behind the pelvis; ahead is -Z)

pub const SHIN_BACK_DEG: (f32, f32) = (-10.0, 45.0); // new: DECISIONS 2026-12-02 (R52-04 lead: short thigh, so the shin leans back to keep the heel near the hip)

pub const SHIN_MARGIN_DEG: f32 = 5.0; // new: DECISIONS 2026-12-02 (R52-04: walk, trot and gallop shins may lean 5 deg more)

pub const KNEE_BEND_MAX_DEG: f32 = 120.0; // new: DECISIONS 2026-12-02 (R52-04: knee clearly bent, thigh-shin angle at most 120 deg)

pub const WALK_MARGIN_M: f32 = 0.05; // data: coordinator brief (walk, trot and gallop keep the feet within 0.05 m of ride_idle)

/// Sole centre in the foot node's own frame, measured on the foot mesh of human_player.glb (standing rest).
pub const SOLE_LOCAL: Vec3 = Vec3::new(0.0, 0.1073, -0.0201); // new: DECISIONS 2026-12-02 (R52-04 measured foot-mesh sole centre)

pub const HAND_GAP_M: f32 = 0.20; // new: DECISIONS 2026-12-02 (R52-04: hands held close, at most 20 cm apart)

pub const ELBOW_OUT_M: f32 = 0.25; // new: DECISIONS 2026-12-02 (R52-04: elbows beside the body, at most 25 cm out)

pub const GALLOP_LEAN_DEG: (f32, f32) = (-16.0, -6.0); // new: DECISIONS 2026-12-02 (R52-04: forward lean from the hips in the gallop)

pub const SAMPLE_S: f32 = 1.0 / 120.0; // new: DECISIONS 2026-12-02 (R52-04: test samples 120 times a second)

pub struct Glb {
    pub json: Value,
    pub bin: Vec<u8>,
}

pub struct Channel {
    pub node: usize,
    pub rotation: bool,
    pub times: Vec<f32>,
    pub values: Vec<Vec<f32>>,
}

pub struct Clip {
    pub len: f32,
    pub chans: Vec<Channel>,
}

pub struct Bone {
    pub rot: Quat,
    pub pos: Vec3,
    pub rest_rot: Quat,
    pub rest_pos: Vec3,
}

impl Bone {
    pub fn rel_x_deg(&self) -> f32 {
        let (x, _, _) = (self.rest_rot.inverse() * self.rot).to_euler(EulerRot::XYZ);
        x.to_degrees()
    }
}

pub fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

pub fn load_glb() -> Glb {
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
pub fn floats(glb: &Glb, index: usize) -> Vec<f32> {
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

pub fn load_clip(glb: &Glb, name: &str) -> Option<Clip> {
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
    pub fn at(&self, t: f32) -> Vec<f32> {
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

pub fn node_index(glb: &Glb, name: &str) -> usize {
    glb.json["nodes"].as_array().expect("nodes").iter().position(|n| n["name"] == name).unwrap_or_else(|| panic!("no node {name}"))
}

pub fn parent_of(glb: &Glb, node: usize) -> Option<usize> {
    glb.json["nodes"].as_array()?.iter().position(|n| n["children"].as_array().is_some_and(|c| c.iter().any(|k| k.as_u64() == Some(node as u64))))
}

pub fn json_quat(v: &Value) -> Quat {
    match v.as_array() {
        Some(a) => Quat::from_xyzw(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32, a[3].as_f64().unwrap() as f32),
        None => Quat::IDENTITY,
    }
}

pub fn json_vec(v: &Value) -> Vec3 {
    match v.as_array() {
        Some(a) => Vec3::new(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32),
        None => Vec3::ZERO,
    }
}

impl Clip {
    /// Local transform of a node at time t: animated for bones in the clip, rest for everything else.
    pub fn bone(&self, glb: &Glb, bone: &str, t: f32) -> Bone {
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
    pub fn world(&self, glb: &Glb, bone: &str, t: f32) -> Vec3 {
        self.world_mat(glb, bone, t).transform_point3(Vec3::ZERO)
    }

    /// World transform of a bone's node at time t, through every parent node.
    pub fn world_mat(&self, glb: &Glb, bone: &str, t: f32) -> Mat4 {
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

pub fn angle_deg(a: Quat, b: Quat) -> f32 {
    2.0 * a.dot(b).abs().min(1.0).acos().to_degrees()
}

pub fn clip(glb: &Glb, name: &str) -> Clip {
    load_clip(glb, name).unwrap_or_else(|| panic!("human_player.glb has no {name} clip"))
}

/// Sample times over [0, len], every SAMPLE_S, ending exactly at len.
pub fn sample_times(len: f32) -> Vec<f32> {
    let n = (len / SAMPLE_S).round() as usize;
    (0..=n).map(|i| (i as f32 * SAMPLE_S).min(len)).collect()
}

pub fn in_band(v: f32, band: (f32, f32)) -> bool {
    v >= band.0 && v <= band.1
}

pub fn in_band_margin(v: f32, band: (f32, f32), margin: f32) -> bool {
    v >= band.0 - margin && v <= band.1 + margin
}
