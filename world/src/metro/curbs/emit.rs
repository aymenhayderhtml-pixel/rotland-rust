//! Curb/sidewalk triangle emitters: top surface, kerb stone, curb face, ramps.

use super::*;

// Flat top surface, split into short segments so chunk filtering stays tight.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_top_surface(
    out: &mut Vec<CurbTri>,
    pt: &impl Fn(f32, f32, f32) -> Vec3,
    tf0: f32,
    tf1: f32,
    d_in: f32,
    d_out: f32,
    y1: f32,
    color: [u8; 3],
) {
    let mut t = tf0;
    while t < tf1 - ENDPOINT_EPS {
        let tn = (t + TOP_SEGMENT_M).min(tf1);
        let q = [pt(t, d_in, y1), pt(tn, d_in, y1), pt(tn, d_out, y1), pt(t, d_out, y1)];
        emit_quad(out, q, Vec3::Y, color);
        t = tn;
    }
}

// Thin kerb top stone along the asphalt edge.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_kerb_top(
    out: &mut Vec<CurbTri>,
    pt: &impl Fn(f32, f32, f32) -> Vec3,
    tf0: f32,
    tf1: f32,
    d_in: f32,
    d_out: f32,
    y1: f32,
    color: [u8; 3],
) {
    let kerb_d = (d_in + KERB_TOP_WIDTH).min(d_out);
    let mut tk = tf0;
    while tk < tf1 - ENDPOINT_EPS {
        let tn = (tk + TOP_SEGMENT_M).min(tf1);
        let yk = y1 + CURB_TOP_OFFSET_Y;
        let q = [pt(tk, d_in, yk), pt(tn, d_in, yk), pt(tn, kerb_d, yk), pt(tk, kerb_d, yk)];
        emit_quad(out, q, Vec3::Y, color);
        tk = tn;
    }
}

// Vertical curb face on the asphalt side with kerb stone seam lines every `kerbStoneLength`.
#[allow(clippy::too_many_arguments)]
pub(super) fn emit_curb_face(
    out: &mut Vec<CurbTri>,
    pt: &impl Fn(f32, f32, f32) -> Vec3,
    tf0: f32,
    tf1: f32,
    d_in: f32,
    y0: f32,
    y1: f32,
    kerb_stone_length: f32,
    n_in: Vec3,
    face_color: [u8; 3],
    seam_color: [u8; 3],
) {
    let step = kerb_stone_length.max(KERB_SEAM_WIDTH * 2.0);
    let seam_w = KERB_SEAM_WIDTH.min(step * 0.25);
    let mut ts = tf0;
    while ts < tf1 - ENDPOINT_EPS {
        let te = (ts + step).min(tf1);
        let stone_end = (te - seam_w).max(ts);
        if stone_end > ts + 1e-4 {
            let q = [
                pt(ts, d_in, y0),
                pt(stone_end, d_in, y0),
                pt(stone_end, d_in, y1),
                pt(ts, d_in, y1),
            ];
            emit_quad(out, q, n_in, face_color);
        }
        if te > stone_end + 1e-4 {
            let q = [
                pt(stone_end, d_in, y0),
                pt(te, d_in, y0),
                pt(te, d_in, y1),
                pt(stone_end, d_in, y1),
            ];
            emit_quad(out, q, n_in, seam_color);
        }
        ts = te;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_ramps(
    out: &mut Vec<CurbTri>,
    pt: &impl Fn(f32, f32, f32) -> Vec3,
    t0: f32,
    tf0: f32,
    tf1: f32,
    t1: f32,
    d_in: f32,
    d_out: f32,
    y0: f32,
    y1: f32,
    ramp: f32,
    n_in: Vec3,
    n_out: Vec3,
    top_color: [u8; 3],
    face_color: [u8; 3],
) {
    // Start ramp (t0 -> tf0): slopes up from y0 to y1.
    if ramp > ENDPOINT_EPS {
        let q = [pt(t0, d_in, y0), pt(tf0, d_in, y1), pt(tf0, d_out, y1), pt(t0, d_out, y0)];
        let n_ramp = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
        let n_ramp = if n_ramp.y < 0.0 { -n_ramp } else { n_ramp };
        emit_quad(out, q, n_ramp, top_color);
        emit_tri(out, pt(t0, d_in, y0), pt(tf0, d_in, y0), pt(tf0, d_in, y1), n_in, face_color);
        emit_tri(out, pt(t0, d_out, y0), pt(tf0, d_out, y1), pt(tf0, d_out, y0), n_out, face_color);
    }

    // End ramp (tf1 -> t1): slopes down from y1 to y0.
    if ramp > ENDPOINT_EPS {
        let q = [pt(tf1, d_in, y1), pt(t1, d_in, y0), pt(t1, d_out, y0), pt(tf1, d_out, y1)];
        let n_ramp = (q[1] - q[0]).cross(q[3] - q[0]).normalize_or(Vec3::Y);
        let n_ramp = if n_ramp.y < 0.0 { -n_ramp } else { n_ramp };
        emit_quad(out, q, n_ramp, top_color);
        emit_tri(out, pt(tf1, d_in, y0), pt(t1, d_in, y0), pt(tf1, d_in, y1), n_in, face_color);
        emit_tri(out, pt(tf1, d_out, y0), pt(tf1, d_out, y1), pt(t1, d_out, y0), n_out, face_color);
    }
}

pub(super) fn shade(c: [u8; 3], factor: f32) -> [u8; 3] {
    const MAX_CH: f32 = 255.0; // new: DECISIONS 2026-11-26
    [
        (f32::from(c[0]) * factor).round().clamp(0.0, MAX_CH) as u8,
        (f32::from(c[1]) * factor).round().clamp(0.0, MAX_CH) as u8,
        (f32::from(c[2]) * factor).round().clamp(0.0, MAX_CH) as u8,
    ]
}

fn emit_quad(out: &mut Vec<CurbTri>, q: [Vec3; 4], n: Vec3, color: [u8; 3]) {
    emit_tri(out, q[0], q[1], q[2], n, color);
    emit_tri(out, q[0], q[2], q[3], n, color);
}

fn emit_tri(out: &mut Vec<CurbTri>, a: Vec3, b: Vec3, c: Vec3, normal: Vec3, color: [u8; 3]) {
    let flipped = (b - a).cross(c - a).dot(normal) > 0.0;
    let positions = if flipped { [a, c, b] } else { [a, b, c] };
    out.push(CurbTri { positions, normal, color });
}
