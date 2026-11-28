//! Unit tests for `tunnel_walk.rs` (R46b tunnel colliders, wreck gap and the walk route).

use glam::{Vec2, Vec3};

use crate::metro::tunnel::{SubwayTunnel, default_tunnels, piece_count, piece_span, tunnel_length_m};
use crate::metro::tunnel_path::{locate, runs};
use crate::metro::tunnel_walk::{
    bore_colliders, piece_colliders, room_colliders, tunnel_colliders, tunnel_walk_path,
    walkway_clear_m, wreck_colliders,
};
use crate::metro::tunnel_tests::built;

/// Upper bound on the squeeze width at the wreck, metres. // new: DECISIONS 2026-11-28 (test bound)
const MAX_CLEAR_M: f32 = 1.2;
/// Largest slope, in degrees, the walk route may take between two neighbours.
const WALK_SLOPE_MAX_DEG: f32 = 1.0; // new: DECISIONS 2026-11-28 (walk test slope, a gentle ramp)

fn centre_of(pts: &[[f32; 3]]) -> Vec3 {
    let sum: Vec3 = pts.iter().map(|p| Vec3::from_array(*p)).sum();
    sum / pts.len() as f32
}

/// Arc position of a world point along the tunnel, and its lateral offset.
fn frame(t: &SubwayTunnel, p: Vec3) -> (f32, f32) {
    locate(&runs(&t.centreline), Vec2::new(p.x, p.z)).expect("point on the tunnel path")
}

/// Arc position of the nearest point of the centreline to `p` (always defined, bends included).
fn arc_of(t: &SubwayTunnel, p: Vec3) -> f32 {
    let q = Vec2::new(p.x, p.z);
    runs(&t.centreline)
        .iter()
        .map(|r| {
            let a = (q - r.p0).dot(r.dir).clamp(0.0, r.len);
            ((q - r.p0 - r.dir * a).length(), r.s0 + a)
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .map_or(0.0, |best| best.1)
}

#[test]
fn every_set_is_small_and_inside_its_piece() {
    let (_, tu) = built();
    for t in &tu {
        for k in 0..piece_count(t) {
            let (s0, s1) = piece_span(t, k);
            let sets = piece_colliders(t, k);
            assert!(!sets.is_empty(), "{}: piece {k} has colliders", t.id);
            for set in &sets {
                assert!(!set.is_empty() && set.len() <= 64, "{}: set size {}", t.id, set.len());
                let s = arc_of(t, centre_of(set));
                assert!(s >= s0 - 2.0 && s <= s1 + 2.0, "{}: piece {k} set at {s}", t.id);
            }
        }
    }
}

#[test]
fn room_and_wreck_counts() {
    let (_, tu) = built();
    for t in &tu {
        assert_eq!(wreck_colliders(t).len(), 3, "{}: 3 wreck boxes", t.id);
        assert!(!room_colliders(t).is_empty(), "{}: room colliders", t.id);
        assert_eq!(tunnel_colliders(t).len(), bore_colliders(t).len() + room_colliders(t).len() + 3);
    }
}

#[test]
fn walkway_side_gap_at_the_wreck_is_wide_enough() {
    let (_, tu) = built();
    for t in &tu {
        let clear = walkway_clear_m(t);
        assert!(clear >= default_tunnels().gap_m, "{}: clear {clear}", t.id);
        assert!(clear <= MAX_CLEAR_M, "{}: clear {clear}", t.id);
    }
}

#[test]
fn walk_path_goes_round_the_wreck_inside_the_bore() {
    let (_, tu) = built();
    let half = default_tunnels().bore_width_m * 0.5;
    for t in &tu {
        let path = tunnel_walk_path(t);
        let total = tunnel_length_m(t);
        let wreck_s = total * default_tunnels().wreck_fraction;
        let wreck_half = t.wreck.length_m * 0.5;
        for p in &path {
            let (s, lat) = frame(t, *p);
            assert!(lat.abs() <= half + 1e-3, "{}: lateral {lat}", t.id);
            let in_wreck = (s - wreck_s).abs() < wreck_half && lat < -0.2;
            assert!(!in_wreck, "{}: point inside the wreck at {s}", t.id);
        }
        for w in path.windows(2) {
            let horizontal = Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z).length();
            let deg = (w[1].y - w[0].y).abs().atan2(horizontal).to_degrees();
            assert!(deg <= WALK_SLOPE_MAX_DEG, "{}: slope {deg}", t.id);
        }
    }
}

#[test]
fn walk_path_starts_and_ends_at_the_mouths() {
    let (_, tu) = built();
    for t in &tu {
        let path = tunnel_walk_path(t);
        assert!(path.first().unwrap().distance(t.centreline[0]) < 1e-3, "{}", t.id);
        assert!(path.last().unwrap().distance(*t.centreline.last().unwrap()) < 1e-3, "{}", t.id);
    }
}

#[test]
fn floor_is_continuous_between_pieces() {
    let (_, tu) = built();
    for t in &tu {
        for k in 0..piece_count(t).saturating_sub(1) {
            let (_, end) = piece_span(t, k);
            let (start, _) = piece_span(t, k + 1);
            assert!((end - start).abs() < 0.05, "{}: piece {k} ends where {} starts", t.id, k + 1);
        }
    }
}
