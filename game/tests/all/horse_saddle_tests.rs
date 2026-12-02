//! R52-03: the static saddle model `assets/models/animals/horse_saddle.glb`.
//! One root node, one mesh node per part (25+), a triangle budget, the size window and the seat height.
//! Reads the glb directly (JSON chunk and binary chunk); node transforms are applied, so sizes are world sizes.
//! glTF is Y-up: height = y, width = x, length = z (Blender Y maps to glTF -Z).

use glam::{Mat4, Quat, Vec3};
use serde_json::Value;

const MIN_MESH_PARTS: usize = 25; // new: DECISIONS 2026-12-02 (R52-03 part count from the task brief)
const TRIS_MIN: usize = 1500; // new: DECISIONS 2026-12-02 (R52-03 triangle budget 1500-2500)
const TRIS_MAX: usize = 2500; // new: DECISIONS 2026-12-02 (R52-03 triangle budget 1500-2500)
const HEIGHT_M: (f32, f32) = (0.25, 0.40); // new: DECISIONS 2026-12-02 (R52-03 saddle height window) // new: DECISIONS 2026-12-02 (R52-03 saddle height window)
const WIDTH_M: (f32, f32) = (0.30, 0.45); // new: DECISIONS 2026-12-02 (R52-03 saddle width window)
const LENGTH_M: (f32, f32) = (0.55, 0.75); // new: DECISIONS 2026-12-02 (R52-03 saddle length window)
const SEAT_UNDERSIDE_MIN_M: f32 = -0.06; // new: DECISIONS 2026-12-02 (R52-03 seat must not sink below the back)

struct Glb {
    json: Value,
    bin: Vec<u8>,
}

fn load() -> Glb {
    let bytes = std::fs::read(paths::repo_path("assets/models/animals/horse_saddle.glb"))
        .expect("read horse_saddle.glb");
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

/// Byte start, element count and stride of one accessor's data.
fn view_of(glb: &Glb, accessor: usize, elem_size: usize) -> (usize, usize, usize) {
    let acc = &glb.json["accessors"][accessor];
    let view = &glb.json["bufferViews"][acc["bufferView"].as_u64().expect("view") as usize];
    let count = acc["count"].as_u64().expect("count") as usize;
    let start = (view["byteOffset"].as_u64().unwrap_or(0) + acc["byteOffset"].as_u64().unwrap_or(0)) as usize;
    let stride = view["byteStride"].as_u64().map_or(elem_size, |s| s as usize);
    (start, count, stride)
}

fn positions(glb: &Glb, accessor: usize) -> Vec<Vec3> {
    let (start, count, stride) = view_of(glb, accessor, 12);
    (0..count)
        .map(|i| {
            let at = start + i * stride;
            Vec3::new(
                f32::from_bits(u32_at(&glb.bin, at)),
                f32::from_bits(u32_at(&glb.bin, at + 4)),
                f32::from_bits(u32_at(&glb.bin, at + 8)),
            )
        })
        .collect()
}

fn index_count(glb: &Glb, accessor: usize) -> usize {
    glb.json["accessors"][accessor]["count"].as_u64().expect("index count") as usize
}

fn vec3_or(v: &Value, default: Vec3) -> Vec3 {
    match v.as_array() {
        Some(a) => Vec3::new(a[0].as_f64().unwrap() as f32, a[1].as_f64().unwrap() as f32, a[2].as_f64().unwrap() as f32),
        None => default,
    }
}

fn local_matrix(node: &Value) -> Mat4 {
    if let Some(m) = node["matrix"].as_array() {
        let mut cols = [0.0f32; 16];
        for (i, v) in m.iter().enumerate() {
            cols[i] = v.as_f64().unwrap() as f32;
        }
        return Mat4::from_cols_array(&cols);
    }
    let t = vec3_or(&node["translation"], Vec3::ZERO);
    let s = vec3_or(&node["scale"], Vec3::ONE);
    let r = match node["rotation"].as_array() {
        Some(q) => Quat::from_xyzw(
            q[0].as_f64().unwrap() as f32,
            q[1].as_f64().unwrap() as f32,
            q[2].as_f64().unwrap() as f32,
            q[3].as_f64().unwrap() as f32,
        ),
        None => Quat::IDENTITY,
    };
    Mat4::from_scale_rotation_translation(s, r, t)
}

/// Every node with its world matrix, walking down from the scene's root nodes.
fn world_nodes(glb: &Glb) -> Vec<(usize, Mat4)> {
    let mut out = Vec::new();
    let roots = glb.json["scenes"][0]["nodes"].as_array().expect("scene nodes");
    let mut stack: Vec<(usize, Mat4)> = roots
        .iter()
        .map(|r| (r.as_u64().expect("root") as usize, Mat4::IDENTITY))
        .collect();
    while let Some((idx, parent)) = stack.pop() {
        let node = &glb.json["nodes"][idx];
        let world = parent * local_matrix(node);
        out.push((idx, world));
        if let Some(children) = node["children"].as_array() {
            for c in children {
                stack.push((c.as_u64().expect("child") as usize, world));
            }
        }
    }
    out
}

/// World-space corners of one node's mesh primitives, and the triangles they make.
fn node_points(glb: &Glb, world: Mat4, mesh: usize) -> (Vec<Vec3>, usize) {
    let mut points = Vec::new();
    let mut tris = 0;
    for prim in glb.json["meshes"][mesh]["primitives"].as_array().expect("primitives") {
        let pos_acc = prim["attributes"]["POSITION"].as_u64().expect("POSITION") as usize;
        points.extend(positions(glb, pos_acc).into_iter().map(|p| world.transform_point3(p)));
        let count = match prim["indices"].as_u64() {
            Some(i) => index_count(glb, i as usize),
            None => index_count(glb, pos_acc),
        };
        tris += count / 3;
    }
    (points, tris)
}

fn extent(points: &[Vec3], axis: usize) -> (f32, f32) {
    let lo = points.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
    let hi = points.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max);
    (lo, hi)
}

/// (root node count, mesh node count, total triangles, all world points) for the whole saddle.
fn summary(glb: &Glb) -> (usize, usize, usize, Vec<Vec3>) {
    let nodes = world_nodes(glb);
    let roots = glb.json["scenes"][0]["nodes"].as_array().expect("scene nodes").len();
    let mut mesh_nodes = 0;
    let mut tris = 0;
    let mut all = Vec::new();
    for (idx, world) in &nodes {
        if let Some(mesh) = glb.json["nodes"][*idx]["mesh"].as_u64() {
            mesh_nodes += 1;
            let (points, t) = node_points(glb, *world, mesh as usize);
            tris += t;
            all.extend(points);
        }
    }
    (roots, mesh_nodes, tris, all)
}

#[test]
fn saddle_model_is_one_static_root_without_skin_or_animation() {
    let glb = load();
    assert!(glb.json.get("skins").is_none(), "saddle must not have a skin");
    assert!(glb.json.get("animations").is_none(), "saddle must not have animations");
    let (roots, _, _, _) = summary(&glb);
    assert_eq!(roots, 1, "one scene root node (the `horse_saddle` empty)");
    let root = glb.json["scenes"][0]["nodes"][0].as_u64().expect("root") as usize;
    assert_eq!(glb.json["nodes"][root]["name"], "horse_saddle", "root node name");
    assert!(glb.json["nodes"][root].get("mesh").is_none(), "root carries no mesh");
}

#[test]
fn saddle_model_has_25_parts_and_budget_triangles() {
    let glb = load();
    let (_, mesh_nodes, tris, _) = summary(&glb);
    assert!(mesh_nodes >= MIN_MESH_PARTS, "mesh parts {mesh_nodes} < {MIN_MESH_PARTS}");
    assert!((TRIS_MIN..=TRIS_MAX).contains(&tris), "triangles {tris} outside {TRIS_MIN}-{TRIS_MAX}");
}

#[test]
fn saddle_model_size_window_height_width_length() {
    let glb = load();
    let (_, _, _, points) = summary(&glb);
    let (x_lo, x_hi) = extent(&points, 0);
    let (y_lo, y_hi) = extent(&points, 1);
    let (z_lo, z_hi) = extent(&points, 2);
    let (width, height, length) = (x_hi - x_lo, y_hi - y_lo, z_hi - z_lo);
    assert!(
        (HEIGHT_M.0..=HEIGHT_M.1).contains(&height),
        "height {height:.3} m outside {:?}",
        HEIGHT_M
    );
    assert!((WIDTH_M.0..=WIDTH_M.1).contains(&width), "width {width:.3} m outside {:?}", WIDTH_M);
    assert!(
        (LENGTH_M.0..=LENGTH_M.1).contains(&length),
        "length {length:.3} m outside {:?}",
        LENGTH_M
    );
}

#[test]
fn saddle_model_seat_sits_on_the_back_not_below() {
    let glb = load();
    let nodes = world_nodes(&glb);
    let seat = nodes
        .iter()
        .find(|(idx, _)| glb.json["nodes"][*idx]["name"] == "horse_saddle_seat")
        .expect("seat node");
    let mesh = glb.json["nodes"][seat.0]["mesh"].as_u64().expect("seat mesh") as usize;
    let (points, _) = node_points(&glb, seat.1, mesh);
    let (low, _) = extent(&points, 1);
    assert!(low >= SEAT_UNDERSIDE_MIN_M, "seat underside {low:.3} m is below {SEAT_UNDERSIDE_MIN_M} m");
}
