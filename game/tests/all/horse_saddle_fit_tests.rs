//! R52-03 fit: the saddle sits on the real bay horse (`horse_bay.glb`, rest pose).
//! Both are put in saddle-local space: the saddle is glTF already, and the horse is shifted by the saddle
//! joint (horse_rig.py:18, Blender (0, -0.02, 1.46) = glTF (0, 1.46, 0.02)). glTF is Y-up: up = y.

use glam::{Vec2, Vec3};

use crate::horse_saddle_tests::{extent, indices, load, load_path, mesh_parts, positions};

const JOINT_GLTF: Vec3 = Vec3::new(0.0, 1.46, 0.02); // horse_rig.py:18 saddle joint, Blender -> glTF
const TOUCH_M: f32 = 0.01; // new: DECISIONS 2026-12-02 (R52-03: a part must be within 1 cm of the coat or another part)
const BLANKET_GAP_M: (f32, f32) = (-0.02, 0.02); // new: DECISIONS 2026-12-02 (R52-03 task brief: blanket gap -2..2 cm)
const STIRRUP_CLEAR_M: f32 = 0.10; // new: DECISIONS 2026-12-02 (R52-03 owner: irons and treads at x 0.30 are 10 cm clear of the barrel)
const TREAD_X_M: (f32, f32) = (0.29, 0.31); // new: DECISIONS 2026-12-02 (R52-03 owner: tread centre at x +/-0.30, 1 cm tolerance)
const TREAD_Y_M: (f32, f32) = (0.02, 0.06); // new: DECISIONS 2026-12-02 (R52-03: tread centre at y 0.04, 2 cm tolerance)
const TREAD_WIDTH_M: f32 = 0.11; // new: DECISIONS 2026-12-02 (R52-03 owner: tread 0.12 m wide, at least 0.11 m seen)
const BLANKET_MARGIN_M: f32 = 0.08; // new: DECISIONS 2026-12-02 (R52-03 owner: blanket shows 8 cm beyond the flaps)
const TREAD_BELOW_SEAT_M: (f32, f32) = (0.55, 0.65); // new: DECISIONS 2026-12-02 (R52-03 task brief: stirrups 0.55-0.65 m below the seat)
const GIRTH_SIDE_M: f32 = 0.15; // new: DECISIONS 2026-12-02 (R52-03: the girth reaches both flaps, |x| >= 15 cm)
const BELLY_WINDOW_M: f32 = 0.05; // new: DECISIONS 2026-12-02 (R52-03: belly bottom sampled within 5 cm of the middle)

/// Horse triangles in saddle-local glTF space (every primitive of horse_bay.glb, rest pose).
fn horse_tris() -> Vec<[Vec3; 3]> {
    let glb = load_path("assets/models/animals/horse_bay.glb");
    let mut tris = Vec::new();
    for mesh in glb.json["meshes"].as_array().expect("meshes") {
        for prim in mesh["primitives"].as_array().expect("primitives") {
            let pos_acc = prim["attributes"]["POSITION"].as_u64().expect("POSITION") as usize;
            let pos: Vec<Vec3> = positions(&glb, pos_acc).into_iter().map(|p| p - JOINT_GLTF).collect();
            let idx = match prim["indices"].as_u64() {
                Some(i) => indices(&glb, i as usize),
                None => (0..pos.len()).collect(),
            };
            for t in idx.as_chunks::<3>().0 {
                tris.push([pos[t[0]], pos[t[1]], pos[t[2]]]);
            }
        }
    }
    tris
}

/// Where a line parallel to `axis` through `p` hits the triangle (the coordinate along `axis`), if it does.
fn hit_along(tri: &[Vec3; 3], axis: usize, p: Vec3) -> Option<f32> {
    let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
    let (a, b, c) = (tri[0], tri[1], tri[2]);
    let a2 = Vec2::new(a[i], a[j]);
    let v0 = Vec2::new(b[i], b[j]) - a2;
    let v1 = Vec2::new(c[i], c[j]) - a2;
    let v2 = Vec2::new(p[i], p[j]) - a2;
    let (d00, d01, d11) = (v0.dot(v0), v0.dot(v1), v1.dot(v1));
    let (d20, d21) = (v2.dot(v0), v2.dot(v1));
    let denom = d00 * d11 - d01 * d01;
    if denom.abs() < 1e-12 {
        return None;
    }
    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    let u = 1.0 - v - w;
    const EPS: f32 = -1e-4;
    (u >= EPS && v >= EPS && w >= EPS).then(|| u * a[axis] + v * b[axis] + w * c[axis])
}

/// The top of the coat straight above `p` (ray up/down along y), or None.
fn top_y(tris: &[[Vec3; 3]], p: Vec3) -> Option<f32> {
    tris.iter().filter_map(|t| hit_along(t, 1, p)).reduce(f32::max)
}

/// The coat's half width at the height and depth of `p` (a ray along x), or None.
fn half_width(tris: &[[Vec3; 3]], p: Vec3) -> Option<f32> {
    tris.iter().filter_map(|t| hit_along(t, 0, p).map(f32::abs)).reduce(f32::max)
}

/// Squared distance from `p` to the closest point of triangle abc (Ericson, Real-Time Collision Detection 5.1.5).
fn dist2_to_tri(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    let q = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bp = p - b;
        let (d3, d4) = (ab.dot(bp), ac.dot(bp));
        let cp = p - c;
        let (d5, d6) = (ab.dot(cp), ac.dot(cp));
        let vc = d1 * d4 - d3 * d2;
        let vb = d5 * d2 - d1 * d6;
        let va = d3 * d6 - d5 * d4;
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else if d6 >= 0.0 && d5 <= d6 {
            c
        } else if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
            a + ab * (d1 / (d1 - d3))
        } else if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
            a + ac * (d2 / (d2 - d6))
        } else if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
            b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)))
        } else {
            let denom = 1.0 / (va + vb + vc);
            a + ab * (vb * denom) + ac * (vc * denom)
        }
    };
    (p - q).length_squared()
}

/// Distance from `p` to the nearest coat triangle, looking only at triangles whose box is near `p`.
fn dist_to_coat(tris: &[[Vec3; 3]], p: Vec3) -> f32 {
    let limit2 = TOUCH_M * TOUCH_M;
    let mut best = f32::INFINITY;
    for t in tris {
        let lo = t[0].min(t[1]).min(t[2]) - Vec3::splat(TOUCH_M);
        let hi = t[0].max(t[1]).max(t[2]) + Vec3::splat(TOUCH_M);
        if p.cmplt(lo).any() || p.cmpgt(hi).any() {
            continue;
        }
        best = best.min(dist2_to_tri(p, t[0], t[1], t[2]));
        if best <= limit2 {
            break;
        }
    }
    best.sqrt()
}

/// Exact distance from `p` to the nearest coat triangle (no box shortcut; used for the blanket gap).
fn dist_exact(tris: &[[Vec3; 3]], p: Vec3) -> f32 {
    tris.iter().map(|t| dist2_to_tri(p, t[0], t[1], t[2])).fold(f32::INFINITY, f32::min).sqrt()
}

fn part<'a>(parts: &'a [(String, Vec<Vec3>)], name: &str) -> &'a [Vec3] {
    &parts.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no part {name}")).1
}

fn mean_y(points: &[Vec3]) -> f32 {
    points.iter().map(|p| p.y).sum::<f32>() / points.len() as f32
}

#[test]
fn saddle_model_no_part_is_detached_from_the_horse_or_another_part() {
    let parts = mesh_parts(&load());
    let tris = horse_tris();
    let mut detached = Vec::new();
    for (i, (name, points)) in parts.iter().enumerate() {
        let others: Vec<Vec3> = parts
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .flat_map(|(_, (_, p))| p.iter().copied())
            .collect();
        let touching = points.iter().any(|&p| {
            dist_to_coat(&tris, p) <= TOUCH_M || others.iter().any(|q| p.distance(*q) <= TOUCH_M)
        });
        if !touching {
            detached.push(name.clone());
        }
    }
    assert!(detached.is_empty(), "parts with nothing within {TOUCH_M} m: {detached:?}");
}

#[test]
fn saddle_model_blanket_gap_to_the_back_is_within_2cm() {
    let parts = mesh_parts(&load());
    let tris = horse_tris();
    let blanket = part(&parts, "horse_saddle_blanket");
    let mut worst = 0.0f32;
    for &p in blanket {
        // The coat within 1.5 cm straight above means a top point: signed gap. Otherwise a side point.
        let gap = match top_y(&tris, p) {
            Some(top) if (top - p.y).abs() <= 0.015 => p.y - top,
            _ => dist_exact(&tris, p),
        };
        assert!(
            (BLANKET_GAP_M.0..=BLANKET_GAP_M.1).contains(&gap),
            "blanket gap {gap:.4} m at {p:?} outside {BLANKET_GAP_M:?}"
        );
        worst = worst.max(gap.abs());
    }
    assert!(worst <= BLANKET_GAP_M.1, "worst gap {worst:.4} m");
}

#[test]
fn saddle_model_blanket_shows_8cm_beyond_the_flaps_front_back_and_below() {
    let parts = mesh_parts(&load());
    let blanket = part(&parts, "horse_saddle_blanket");
    let flaps: Vec<Vec3> = [part(&parts, "horse_saddle_flap_L"), part(&parts, "horse_saddle_flap_R")].concat();
    // glTF: up = y, front/back = z (Blender Y is -z), so the front and back margins use z.
    let (b_low_y, _) = extent(blanket, 1);
    let (f_low_y, _) = extent(&flaps, 1);
    let (b_low_z, b_high_z) = extent(blanket, 2);
    let (f_low_z, f_high_z) = extent(&flaps, 2);
    assert!(b_low_y <= f_low_y - BLANKET_MARGIN_M, "blanket hangs {:.3} m below the flaps, want {BLANKET_MARGIN_M}", f_low_y - b_low_y);
    assert!(b_low_z <= f_low_z - BLANKET_MARGIN_M, "blanket is {:.3} m behind the flaps, want {BLANKET_MARGIN_M}", f_low_z - b_low_z);
    assert!(b_high_z >= f_high_z + BLANKET_MARGIN_M, "blanket is {:.3} m in front of the flaps, want {BLANKET_MARGIN_M}", b_high_z - f_high_z);
}

#[test]
fn saddle_model_stirrup_treads_are_at_the_rider_sole_position() {
    let parts = mesh_parts(&load());
    for side in ["L", "R"] {
        let tread = part(&parts, &format!("horse_saddle_stirrup_tread_{side}"));
        let (x_lo, x_hi) = extent(tread, 0);
        let (y_lo, y_hi) = extent(tread, 2);
        let centre_x = (x_lo + x_hi) / 2.0;
        let centre_y = -(y_lo + y_hi) / 2.0; // Blender Y is -glTF z
        let width = y_hi - y_lo;
        assert!((TREAD_X_M.0..=TREAD_X_M.1).contains(&centre_x.abs()), "tread {side} |x| {:.3} outside {TREAD_X_M:?}", centre_x.abs());
        assert!((TREAD_Y_M.0..=TREAD_Y_M.1).contains(&centre_y), "tread {side} y {centre_y:.3} outside {TREAD_Y_M:?}");
        assert!(width >= TREAD_WIDTH_M, "tread {side} is {width:.3} m wide, want at least {TREAD_WIDTH_M}");
    }
}

#[test]
fn saddle_model_stirrup_irons_hang_outside_the_barrel() {
    let parts = mesh_parts(&load());
    let tris = horse_tris();
    for side in ["L", "R"] {
        for name in [format!("horse_saddle_stirrup_iron_{side}"), format!("horse_saddle_stirrup_tread_{side}")] {
            for &p in part(&parts, &name) {
                let half = half_width(&tris, p).unwrap_or(0.0);
                assert!(
                    p.x.abs() >= half + STIRRUP_CLEAR_M,
                    "{name} point {p:?} is {:.3} m from the centre, barrel half width {half:.3}",
                    p.x.abs()
                );
            }
        }
    }
}

#[test]
fn saddle_model_stirrup_tread_sits_0_55_to_0_65_m_below_the_seat_top() {
    let parts = mesh_parts(&load());
    let seat: Vec<Vec3> = part(&parts, "horse_saddle_seat")
        .iter()
        .copied()
        .filter(|p| p.x.abs() <= 0.10 && p.z.abs() <= 0.10)
        .collect();
    let seat_y = mean_y(&seat);
    for side in ["L", "R"] {
        let drop = seat_y - mean_y(part(&parts, &format!("horse_saddle_stirrup_tread_{side}")));
        assert!(
            (TREAD_BELOW_SEAT_M.0..=TREAD_BELOW_SEAT_M.1).contains(&drop),
            "tread {side} is {drop:.3} m below the seat, want {TREAD_BELOW_SEAT_M:?}"
        );
    }
}

#[test]
fn saddle_model_girth_wraps_under_the_belly_to_both_flaps() {
    let parts = mesh_parts(&load());
    let tris = horse_tris();
    let girth = part(&parts, "horse_saddle_girth");
    let belly_low = tris
        .iter()
        .flatten()
        .filter(|p| p.x.abs() <= BELLY_WINDOW_M && p.z.abs() <= BELLY_WINDOW_M)
        .map(|p| p.y)
        .fold(f32::INFINITY, f32::min);
    assert!(girth.iter().any(|p| p.x <= -GIRTH_SIDE_M), "girth does not reach the left flap");
    assert!(girth.iter().any(|p| p.x >= GIRTH_SIDE_M), "girth does not reach the right flap");
    let (low, _) = extent(girth, 1);
    assert!(low <= belly_low, "girth lowest point {low:.3} m is above the belly {belly_low:.3} m");
}
