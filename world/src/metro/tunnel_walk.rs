//! Colliders and the walk route of one subway tunnel (R46b). Pure: no physics, no GPU.
//!
//! Every collider is a convex point set (a box, or a tilted box for the wreck), in world XYZ. The
//! bore is built piece by piece (`tunnelPieceLengthM`); each piece's sets lie inside its span.
//! Boxes are cut at the bends of the centreline, so each one is straight. Numbers come from
//! `data/subway.json` (`tunnels`, and the station layout for the car height).

use glam::Vec3;

use crate::metro::tunnel::{SubwayTunnel, piece_count, piece_span, tunnel_length_m};
use crate::metro::tunnel_path::{Run, run_for, runs, world};

/// Walk points sit this far past each end of the wreck. // new: DECISIONS 2026-11-28 (walk clearance)
const WRECK_CLEAR_M: f32 = 1.5;
/// Wreck parts as fractions of its length: cab end, body, crushed end. // new: DECISIONS 2026-11-28
const WRECK_PARTS: [(f32, f32); 3] = [(0.0, 0.2), (0.2, 0.8), (0.8, 1.0)];
/// Boxes reach this far past a bend joint so the outer corner closes. // new: DECISIONS 2026-11-28
const BEND_OVERLAP_M: f32 = 1.0;
/// Arc tolerance when a piece edge meets a run end. // new: DECISIONS 2026-11-28 (float slack, 1 mm)
const EDGE_EPS_M: f32 = 1e-3;

/// Bore numbers in one place, in metres (lateral from the centreline, height above the floor).
struct Bore {
    half: f32,
    wall: f32,
    floor: f32,
    height: f32,
    walk_w: f32,
    raise: f32,
    door_s: f32,
    door_half: f32,
    door_h: f32,
    room_len: f32,
    room_depth: f32,
    room_h: f32,
}

fn bore(t: &SubwayTunnel) -> Bore {
    let d = &t.data;
    let total = tunnel_length_m(t);
    Bore {
        half: d.bore_width_m * 0.5,
        wall: t.subway.wall_thickness_m,
        floor: t.centreline[0].y,
        height: d.bore_height_m,
        walk_w: d.walkway_width_m,
        raise: d.walkway_raise_m,
        door_s: total * d.door_fraction,
        door_half: d.door_width_m * 0.5,
        door_h: d.door_height_m,
        room_len: d.room_length_m,
        room_depth: d.room_depth_m,
        room_h: d.room_height_m,
    }
}

/// One convex box on run `r`: arc `[a0, a1]`, lateral `lat`, absolute height `y` (8 corners).
fn slab(r: &Run, a0: f32, a1: f32, lat: (f32, f32), y: (f32, f32)) -> Vec<[f32; 3]> {
    let mut pts = Vec::with_capacity(8); // new: DECISIONS 2026-11-28 (8 corners of a box)
    for a in [a0, a1] {
        for l in [lat.0, lat.1] {
            let p = r.at(a) + r.lat * l;
            for h in [y.0, y.1] {
                pts.push([p.x, h, p.y]);
            }
        }
    }
    pts
}

/// `[a0, a1]` minus `[d0, d1]`: the one or two parts left.
fn minus(a0: f32, a1: f32, d0: f32, d1: f32) -> Vec<(f32, f32)> {
    if d1 <= a0 || d0 >= a1 {
        return vec![(a0, a1)];
    }
    let mut out = Vec::new();
    if d0 > a0 {
        out.push((a0, d0));
    }
    if d1 < a1 {
        out.push((d1, a1));
    }
    out
}

/// The shared part of `[a0, a1]` and `[d0, d1]`, if any.
fn overlap(a0: f32, a1: f32, d0: f32, d1: f32) -> Option<(f32, f32)> {
    let (x0, x1) = (a0.max(d0), a1.min(d1));
    (x1 > x0).then_some((x0, x1))
}

/// Track bed, walkway, ceiling, near wall, and the far wall with the door gap and its lintel.
fn bore_parts(b: &Bore, r: &Run, a0: f32, a1: f32, out: &mut Vec<Vec<[f32; 3]>>) {
    let (f, h, half, w) = (b.floor, b.height, b.half, b.wall);
    out.push(slab(r, a0, a1, (-half, half - b.walk_w), (f - w, f)));
    out.push(slab(r, a0, a1, (half - b.walk_w, half), (f - w, f + b.raise)));
    out.push(slab(r, a0, a1, (-half - w, half + w), (f + h, f + h + w)));
    out.push(slab(r, a0, a1, (half, half + w), (f - w, f + h)));
    let (d0, d1) = (b.door_s - b.door_half, b.door_s + b.door_half);
    for (x0, x1) in minus(a0, a1, d0, d1) {
        out.push(slab(r, x0, x1, (-half - w, -half), (f - w, f + h)));
    }
    if let Some((x0, x1)) = overlap(a0, a1, d0, d1) {
        out.push(slab(r, x0, x1, (-half - w, -half), (f + b.door_h, f + h)));
    }
}

/// The parts of arc `[s0, s1]` on each run it touches: `(run index, arc start, arc end)`. A part
/// that ends at a bend joint reaches `BEND_OVERLAP_M` past it, so the outer corner closes.
fn run_spans(rs: &[Run], s0: f32, s1: f32) -> Vec<(usize, f32, f32)> {
    let mut out = Vec::new();
    for (j, r) in rs.iter().enumerate() {
        let r_end = r.s0 + r.len;
        let (u0, u1) = (s0.max(r.s0), s1.min(r_end));
        if u1 <= u0 {
            continue;
        }
        let a0 = if j > 0 && u0 <= r.s0 + EDGE_EPS_M { u0 - BEND_OVERLAP_M } else { u0 };
        let a1 = if j + 1 < rs.len() && u1 >= r_end - EDGE_EPS_M { u1 + BEND_OVERLAP_M } else { u1 };
        out.push((j, a0, a1));
    }
    out
}

/// One box per run part of arc `[s0, s1]` (see `run_spans`), at lateral `lat` and height `y`.
fn emit_on_runs(rs: &[Run], s0: f32, s1: f32, lat: (f32, f32), y: (f32, f32), out: &mut Vec<Vec<[f32; 3]>>) {
    for (j, a0, a1) in run_spans(rs, s0, s1) {
        out.push(slab(&rs[j], a0, a1, lat, y));
    }
}

/// Colliders of piece `k` of the bore (`piece_span`). Each set lies inside the piece's span.
pub fn piece_colliders(t: &SubwayTunnel, k: usize) -> Vec<Vec<[f32; 3]>> {
    let rs = runs(&t.centreline);
    let b = bore(t);
    let (s0, s1) = piece_span(t, k);
    let mut out = Vec::new();
    for (j, a0, a1) in run_spans(&rs, s0, s1) {
        bore_parts(&b, &rs[j], a0, a1, &mut out);
    }
    out
}

/// Colliders of the bore, all pieces in order.
pub fn bore_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32; 3]>> {
    (0..piece_count(t)).flat_map(|k| piece_colliders(t, k)).collect()
}

/// The service room behind the far-wall door: floor, ceiling, outer wall, two side walls. The
/// far wall (with the door gap) is part of the bore. The room follows the bends it crosses.
pub fn room_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32; 3]>> {
    let rs = runs(&t.centreline);
    let b = bore(t);
    let half_len = b.room_len * 0.5;
    let (s0, s1) = (b.door_s - half_len - b.wall, b.door_s + half_len + b.wall);
    let inner = -(b.half + b.wall) - b.room_depth;
    let outer_wall = inner - b.wall;
    let (f, top, w) = (b.floor, b.floor + b.room_h, b.wall);
    let mut out = Vec::new();
    emit_on_runs(&rs, s0, s1, (outer_wall, -b.half), (f - w, f), &mut out);
    emit_on_runs(&rs, s0, s1, (outer_wall, -b.half), (top, top + w), &mut out);
    emit_on_runs(&rs, s0, s1, (outer_wall, inner), (f, top), &mut out);
    emit_on_runs(&rs, s0, b.door_s - half_len, (inner, -b.half), (f, top), &mut out);
    emit_on_runs(&rs, b.door_s + half_len, s1, (inner, -b.half), (f, top), &mut out);
    out
}

/// Lateral position of the wreck body's centre. The body sits on the walkway side so that its
/// walkway-side edge (tilt included) is `wreckClearM` from the bore wall: a real squeeze.
pub fn wreck_body_lateral(t: &SubwayTunnel) -> f32 {
    let b = bore(t);
    let (sin, cos) = t.wreck.tilt_deg.to_radians().sin_cos();
    let hw = t.data.wreck_width_m * 0.5;
    let h = t.subway.sizes.car_height_m;
    (b.half - t.data.wreck_clear_m) - hw * cos.abs() - h * 0.5 * sin.abs()
}

/// The derailed car, as three tilted boxes (cab end, body, crushed end). The body sits at
/// `wreck_body_lateral`; each box leans by the tilt.
pub fn wreck_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32; 3]>> {
    let rs = runs(&t.centreline);
    let b = bore(t);
    let total = tunnel_length_m(t);
    let centre_s = total * t.data.wreck_fraction;
    let len = t.wreck.length_m;
    let hw = t.data.wreck_width_m * 0.5;
    let lat_c = wreck_body_lateral(t);
    let (sin, cos) = t.wreck.tilt_deg.to_radians().sin_cos();
    let h = t.subway.sizes.car_height_m;
    WRECK_PARTS
        .iter()
        .map(|&(f0, f1)| {
            let a0 = centre_s - len * 0.5 + f0 * len;
            let a1 = centre_s - len * 0.5 + f1 * len;
            tilted_box(&rs, (a0, a1), (lat_c, hw, h), (sin, cos), b.floor)
        })
        .collect()
}

/// A box of width `2*hw` and height `h` centred on lateral `lat_c`, tilted about its long axis by
/// (`sin`, `cos`), and set so its lowest corner rests on `floor`.
fn tilted_box(rs: &[Run], arc: (f32, f32), dims: (f32, f32, f32), tilt: (f32, f32), floor: f32) -> Vec<[f32; 3]> {
    let (lat_c, hw, h) = dims;
    let (sin, cos) = tilt;
    let mut raw = Vec::with_capacity(8); // new: DECISIONS 2026-11-28 (8 corners of a box)
    for a in [arc.0, arc.1] {
        for (u, v) in [(-hw, -h * 0.5), (hw, -h * 0.5), (hw, h * 0.5), (-hw, h * 0.5)] {
            raw.push((a, u * cos - v * sin, u * sin + v * cos));
        }
    }
    let min_v = raw.iter().fold(f32::MAX, |m, p| m.min(p.2));
    raw.into_iter()
        .map(|(a, u, v)| {
            let r = run_for(rs, a);
            let p = r.at(a) + r.lat * (lat_c + u);
            [p.x, floor + (v - min_v), p.y]
        })
        .collect()
}

/// Every collider of the tunnel: the bore pieces, the room and the wreck.
pub fn tunnel_colliders(t: &SubwayTunnel) -> Vec<Vec<[f32; 3]>> {
    let mut out = bore_colliders(t);
    out.extend(room_colliders(t));
    out.extend(wreck_colliders(t));
    out
}

/// Clear width on the walkway side at the wreck: from the wreck's walkway-side edge (highest
/// lateral corner, tilt included) to the walkway wall. The walker must fit through this.
pub fn walkway_clear_m(t: &SubwayTunnel) -> f32 {
    let rs = runs(&t.centreline);
    let b = bore(t);
    let centre_s = tunnel_length_m(t) * t.data.wreck_fraction;
    let r = run_for(&rs, centre_s);
    let origin = r.at(centre_s);
    let max_lat = wreck_colliders(t)
        .iter()
        .flatten()
        .map(|p| (glam::Vec2::new(p[0], p[2]) - origin).dot(r.lat))
        .fold(f32::MIN, f32::max);
    b.half - max_lat
}

/// The walk route from mouth A to mouth B: the centreline, except around the wreck. There the route
/// goes through the walkway-side gap: two points on the walkway centre, `1.5 m` past each wreck end.
pub fn tunnel_walk_path(t: &SubwayTunnel) -> Vec<Vec3> {
    let rs = runs(&t.centreline);
    let b = bore(t);
    let total = tunnel_length_m(t);
    let centre_s = total * t.data.wreck_fraction;
    let lat_walk = b.half - b.walk_w * 0.5;
    let pad = t.wreck.length_m * 0.5 + WRECK_CLEAR_M;
    let (s_pre, s_post) = (centre_s - pad, centre_s + pad);
    // Centreline point `j` sits at arc `rs[j].s0` (the last point at the total length).
    let arc_of = |j: usize| if j < rs.len() { rs[j].s0 } else { total };
    let mut out: Vec<Vec3> = Vec::new();
    for (j, p) in t.centreline.iter().enumerate() {
        if arc_of(j) <= s_pre {
            out.push(*p);
        }
    }
    out.push(world(&rs, s_pre, lat_walk, b.floor));
    out.push(world(&rs, s_post, lat_walk, b.floor));
    for (j, p) in t.centreline.iter().enumerate() {
        if arc_of(j) >= s_post {
            out.push(*p);
        }
    }
    out
}
