use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

use crate::boat_anim::{BOAT_MOTOR_CLIP, BOAT_ROW_CLIP};

const GLB_REL: &str = "assets/models/characters/human_player.glb";
const POSES_REL: &str = "tools/blender/characters/poses_boat.py";
// The rig origin is the seat point (boat.pos + seatOffsetM). The hips joint is 0.45 m above it.
const SEAT_HIP_M: f32 = 0.45; // data: boats.json seatOffsetM (hips 0.45 m above the seat point)
const HIP_TOL_M: f32 = 0.01; // new: DECISIONS 2026-11-30 (R50-09 test tolerance)
// Tiller grip centre minus the seat point, game axes (+z is towards the stern): grip (0.18, 0.90, 0.62) minus
// seat point (0, 0.208, 0.23) from the R50-10 motor boat (Worker notes).
const GRIP_FROM_SEAT_M: Vec3 = Vec3::new(0.18, 0.692, 0.39); // new: DECISIONS 2026-11-30 (R50-10 grip and seat point)
// Floor under the driver minus the seat point: floor 0.092 (motor boat, inside floor) minus seat point 0.208.
const FLOOR_FROM_SEAT_M: f32 = -0.116; // new: DECISIONS 2026-11-30 (R50-10 measured floor and seat point)
const ANKLE_TO_SOLE_M: f32 = 0.08; // data: humanoid.py ankle_z (sole at 0, ankle at 0.08)
const FOOT_TOL_M: f32 = 0.03; // new: DECISIONS 2026-11-30 (R50-10: feet within 3 cm of the floor)
const ELBOW_BEND_MIN_DEG: f32 = 25.0; // new: DECISIONS 2026-11-30 (R50-10: elbow bend 25-80 deg)
const ELBOW_BEND_MAX_DEG: f32 = 80.0; // new: DECISIONS 2026-11-30 (R50-10)
// Left palm on top of the left thigh: thigh radius (humanoid_body.py thigh loft, about 0.075 m), palm half
// thickness (about 0.02 m). The palm centre is 0-2 cm off the thigh surface (R50-10 fix pass).
const THIGH_RADIUS_M: f32 = 0.075; // data: humanoid_body.py thigh loft radius
const PALM_HALF_M: f32 = 0.02; // new: DECISIONS 2026-11-30 (R50-10 palm half thickness)
const LEFT_PALM_GAP_MAX_M: f32 = 0.02; // new: DECISIONS 2026-11-30 (R50-10: 0-2 cm gap)
const HAND_BELOW_SHOULDER_M: f32 = 0.25; // new: DECISIONS 2026-11-30 (R50-10: palm at least 25 cm below the shoulder)
// Palm centre: half of the 0.16 m hand bone (humanoid.py ARM_HAND) from the wrist.
const PALM_FROM_WRIST_M: f32 = 0.08; // new: DECISIONS 2026-11-30 (half of ARM_HAND 0.16)
const MAX_HAND_GAP_M: f32 = 0.08; // new: DECISIONS 2026-11-30 (R50-09 task: hand within 8 cm of the grip)
const LOOP_LEN_S: f32 = 2.0; // data: poses_boat.py boat_motor length
// The export writes the 30 fps keys (build_characters.py FPS) at the 24 fps scene rate, so the
// glb clip runs 2.0 s x 30 / 24 = 2.5 s. The same holds for every character clip.
const EXPORT_TIME_SCALE: f32 = 1.25; // new: DECISIONS 2026-11-30 (30 fps keys exported at 24 fps)
const GLB_LOOP_S: f32 = LOOP_LEN_S * EXPORT_TIME_SCALE;
const LOOP_STEP_S: f32 = 0.05; // new: DECISIONS 2026-11-30 (sample the loop every 0.05 s)
const LOOP_WRAP_TOL: f32 = 0.06; // new: DECISIONS 2026-11-30 (export sampling wrap, see the loop test)

#[test]
fn clip_name_exists_in_blender_poses_boat() {
    let text = read_poses();
    let double_q = format!("\"{BOAT_ROW_CLIP}\"");
    let single_q = format!("'{BOAT_ROW_CLIP}'");
    assert!(
        text.contains(&double_q) || text.contains(&single_q),
        "missing clip {BOAT_ROW_CLIP} in poses_boat.py"
    );
}

#[test]
fn boat_row_is_a_two_second_loop_in_poses_boat() {
    let text = read_poses();
    assert!(text.contains("\"loop\": True"), "poses_boat.py has no looping clip");
    assert!(text.contains("\"length\": 2.0"), "boat_row must be 2.0 s");
}

#[test]
fn clip_name_exists_in_blender_poses_boat_for_motor() {
    let text = read_poses();
    assert!(
        text.contains(&format!("\"{BOAT_MOTOR_CLIP}\": {{")),
        "missing clip {BOAT_MOTOR_CLIP} in poses_boat.py"
    );
}

#[test]
fn boat_motor_is_a_two_second_loop_in_poses_boat() {
    let text = read_poses();
    let section = text
        .split(&format!("\"{BOAT_MOTOR_CLIP}\": {{"))
        .nth(1)
        .expect("boat_motor section in poses_boat.py");
    assert!(section.contains("\"loop\": True"), "boat_motor must loop");
    assert!(section.contains("\"length\": 2.0"), "boat_motor must be 2.0 s");
}

#[test]
fn boat_motor_is_in_the_exported_file() {
    let glb = load_glb();
    let found = glb.json["animations"]
        .as_array()
        .expect("animations")
        .iter()
        .any(|a| a["name"] == BOAT_MOTOR_CLIP);
    assert!(found, "human_player.glb has no {BOAT_MOTOR_CLIP} clip (rebuild the character)");
}

#[test]
fn boat_motor_first_pose_equals_last_pose_in_the_exported_file() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    // The export bakes 24 fps samples; the first sample is one frame after 0 s, so
    // the first key is `t0` and the key 2.0 s later is the loop end.
    let t0 = tracks.iter().filter_map(|t| t.times.first().copied()).fold(f32::MAX, f32::min);
    let end = tracks.iter().filter_map(|t| t.times.last().copied()).fold(0.0_f32, f32::max);
    assert!(end >= t0 + GLB_LOOP_S - 1e-3, "boat_motor keys end at {end} s, before {t0} + {GLB_LOOP_S} s");
    let first = world_at(&glb, &tracks, t0);
    let last = world_at(&glb, &tracks, t0 + GLB_LOOP_S);
    // Tolerance: the export samples eased curves at 24 fps, so the first sample is 1/24 s in;
    // the wrap differs by about 3 degrees at the head at most (measured 0.027 quaternion).
    for (i, (a, b)) in first.iter().zip(&last).enumerate() {
        let diff = max_abs_diff(a, b);
        assert!(diff < LOOP_WRAP_TOL, "node {i} differs by {diff} between the first and last pose");
    }
}

#[test]
fn boat_motor_hips_stay_at_seat_height() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    let hips = node_index(&glb, "hips");
    for t in loop_times() {
        let y = world_at(&glb, &tracks, t)[hips].w_axis.y;
        assert!((y - SEAT_HIP_M).abs() <= HIP_TOL_M, "hips {y} m above the seat point at t={t}");
    }
}

#[test]
fn boat_motor_tiller_hand_stays_on_the_grip() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    let hand = node_index(&glb, "hand_R");
    let mut worst = (0.0_f32, 0.0_f32);
    for t in loop_times() {
        let gap = palm_grip_gap_m(&world_at(&glb, &tracks, t)[hand]);
        if gap > worst.1 {
            worst = (t, gap);
        }
    }
    assert!(
        worst.1 <= MAX_HAND_GAP_M,
        "right hand {:.3} m from the grip at t={:.2} s (limit {MAX_HAND_GAP_M} m)",
        worst.1,
        worst.0
    );
}

#[test]
fn boat_motor_elbow_bend_is_natural() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    let (sh, el, wr) = (node_index(&glb, "upper_arm_R"), node_index(&glb, "forearm_R"), node_index(&glb, "hand_R"));
    for t in loop_times() {
        let w = world_at(&glb, &tracks, t);
        let bend = elbow_bend_deg(w[sh].w_axis.truncate(), w[el].w_axis.truncate(), w[wr].w_axis.truncate());
        assert!(
            (ELBOW_BEND_MIN_DEG..=ELBOW_BEND_MAX_DEG).contains(&bend),
            "right elbow bends {bend:.1} deg at t={t:.2} s"
        );
    }
}

#[test]
fn boat_motor_hand_is_well_below_the_shoulder() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    let (sh, hand) = (node_index(&glb, "upper_arm_R"), node_index(&glb, "hand_R"));
    for t in loop_times() {
        let w = world_at(&glb, &tracks, t);
        let drop = w[sh].w_axis.y - palm_of(&w[hand]).y;
        assert!(drop >= HAND_BELOW_SHOULDER_M, "palm {drop:.3} m below the shoulder at t={t:.2} s");
    }
}

#[test]
fn boat_motor_left_palm_rests_on_the_left_thigh() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    let (hip, knee, hand) = (node_index(&glb, "thigh_L"), node_index(&glb, "shin_L"), node_index(&glb, "hand_L"));
    for t in loop_times() {
        let w = world_at(&glb, &tracks, t);
        let (a, b) = (w[hip].w_axis.truncate(), w[knee].w_axis.truncate());
        let p = palm_of(&w[hand]);
        let u = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
        let gap = (p - (a + (b - a) * u)).length() - THIGH_RADIUS_M - PALM_HALF_M;
        assert!(
            (-0.005..=LEFT_PALM_GAP_MAX_M).contains(&gap),
            "left palm {gap:.3} m off the left thigh at t={t:.2} s"
        );
    }
}

#[test]
fn boat_motor_feet_are_on_the_floor() {
    let glb = load_glb();
    let tracks = boat_motor_tracks(&glb);
    for foot in ["foot_R", "foot_L"] {
        let node = node_index(&glb, foot);
        for t in loop_times() {
            let sole = world_at(&glb, &tracks, t)[node].w_axis.y - ANKLE_TO_SOLE_M;
            assert!(
                (sole - FLOOR_FROM_SEAT_M).abs() <= FOOT_TOL_M,
                "{foot} sole {sole:.3} m vs floor {FLOOR_FROM_SEAT_M} m at t={t:.2} s"
            );
        }
    }
}

fn read_poses() -> String {
    std::fs::read_to_string(paths::repo_path(POSES_REL)).expect("read poses_boat.py")
}

fn loop_times() -> Vec<f32> {
    let steps = (GLB_LOOP_S / LOOP_STEP_S).round() as usize;
    (0..=steps).map(|i| i as f32 * LOOP_STEP_S).collect()
}

/// Palm centre of the right hand (bone Y axis points along the hand).
fn palm_of(hand: &Mat4) -> Vec3 {
    hand.w_axis.truncate() + hand.y_axis.truncate().normalize_or_zero() * PALM_FROM_WRIST_M
}

fn palm_grip_gap_m(hand: &Mat4) -> f32 {
    (palm_of(hand) - GRIP_FROM_SEAT_M).length()
}

/// Angle at the elbow in degrees: 0 when the arm is straight.
fn elbow_bend_deg(shoulder: Vec3, elbow: Vec3, wrist: Vec3) -> f32 {
    let (u, f) = ((elbow - shoulder).normalize_or_zero(), (wrist - elbow).normalize_or_zero());
    u.dot(f).clamp(-1.0, 1.0).acos().to_degrees()
}

fn max_abs_diff(a: &Mat4, b: &Mat4) -> f32 {
    a.to_cols_array()
        .iter()
        .zip(b.to_cols_array())
        .map(|(x, y)| (x - y).abs())
        .fold(0.0, f32::max)
}

// ---- Exported glb reader (test only): the rest pose plus the boat_motor tracks ----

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

fn load_glb() -> Glb {
    let bytes = std::fs::read(paths::repo_path(GLB_REL)).expect("read human_player.glb");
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

/// Numbers of an accessor, and how many numbers each element has.
fn accessor_floats(glb: &Glb, index: usize) -> (Vec<f32>, usize) {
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
    (out, comps)
}

fn boat_motor_tracks(glb: &Glb) -> Vec<Track> {
    let anims = glb.json["animations"].as_array().expect("animations");
    let anim = anims
        .iter()
        .find(|a| a["name"] == BOAT_MOTOR_CLIP)
        .expect("boat_motor animation in the glb");
    anim["channels"]
        .as_array()
        .expect("channels")
        .iter()
        .map(|ch| {
            let sampler = &anim["samplers"][ch["sampler"].as_u64().expect("sampler") as usize];
            let (times, _) = accessor_floats(glb, sampler["input"].as_u64().expect("input") as usize);
            let (values, comps) = accessor_floats(glb, sampler["output"].as_u64().expect("output") as usize);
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
    nodes.iter().position(|n| n["name"] == name).expect("node in the glb")
}

/// The value of one track at time `t` (linear for LINEAR, held for STEP).
fn track_value(tr: &Track, t: f32) -> Vec<f32> {
    let row = |i: usize| tr.values[i * tr.comps..(i + 1) * tr.comps].to_vec();
    let last = tr.times.iter().rposition(|&x| x <= t).unwrap_or(0);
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

/// World matrix of every node at time `t`: rest pose with the clip's tracks applied.
fn world_at(glb: &Glb, tracks: &[Track], t: f32) -> Vec<Mat4> {
    let nodes = glb.json["nodes"].as_array().expect("nodes");
    let mut trs: Vec<(Vec3, Quat, Vec3)> = nodes.iter().map(rest_trs).collect();
    for tr in tracks {
        let v = track_value(tr, t);
        match tr.path.as_str() {
            "translation" => trs[tr.node].0 = Vec3::from_slice(&v),
            "rotation" => trs[tr.node].1 = Quat::from_slice(&v),
            "scale" => trs[tr.node].2 = Vec3::from_slice(&v),
            _ => {}
        }
    }
    let parents = parent_of(nodes);
    (0..nodes.len()).map(|i| world_of(i, &trs, &parents)).collect()
}

fn rest_trs(node: &Value) -> (Vec3, Quat, Vec3) {
    let vec3 = |key: &str, default: Vec3| {
        node[key].as_array().map_or(default, |a| {
            Vec3::new(num(&a[0]), num(&a[1]), num(&a[2]))
        })
    };
    let rot = node["rotation"].as_array().map_or(Quat::IDENTITY, |a| {
        Quat::from_xyzw(num(&a[0]), num(&a[1]), num(&a[2]), num(&a[3]))
    });
    (vec3("translation", Vec3::ZERO), rot, vec3("scale", Vec3::ONE))
}

fn num(v: &Value) -> f32 {
    v.as_f64().expect("number in glb") as f32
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

fn world_of(i: usize, trs: &[(Vec3, Quat, Vec3)], parents: &[Option<usize>]) -> Mat4 {
    let (t, r, s) = trs[i];
    let local = Mat4::from_scale_rotation_translation(s, r, t);
    match parents[i] {
        Some(p) => world_of(p, trs, parents) * local,
        None => local,
    }
}
