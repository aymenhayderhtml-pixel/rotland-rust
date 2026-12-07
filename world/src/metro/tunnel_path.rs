//! Tunnel centreline geometry (R46b): the mouths, the lead-outs and the straight runs.
//!
//! Each mouth is the platform end, at the track centre, of the station side nearest the partner.
//! The centreline is `[mouth A, A + outward * lead, B + outward * lead, mouth B]`: two bends, one
//! straight diagonal. Yaw follows the Godot convention (`yaw_for_dir`), as the props need it.

use glam::{Vec2, Vec3};

use crate::metro::subway::{SubwayStation, platform_track_z};
use crate::metro::tunnel::{LOCATE_MAX_LAT_M, TunnelLayout, default_tunnels};

/// Tolerance when a point sits exactly at a run end. // new: DECISIONS 2026-11-28 (float slack, 1 mm)
const RUN_EDGE_EPS_M: f32 = 1e-3;

/// One straight run of the centreline: its arc-length start, length and frame in world XZ.
#[derive(Debug, Clone, Copy)]
pub struct Run {
    pub s0: f32,
    pub len: f32,
    pub p0: Vec2,
    /// Unit direction along the tunnel (from mouth A toward mouth B).
    pub dir: Vec2,
    /// Unit lateral direction, perpendicular to `dir`, with a positive world z part (walkway side).
    pub lat: Vec2,
}

impl Run {
    /// Floor-plane point at arc length `s` on this run's line (extends past the run ends too).
    pub(crate) fn at(&self, s: f32) -> Vec2 {
        self.p0 + self.dir * (s - self.s0)
    }
}

/// The straight runs of a centreline (consecutive points), with arc-length starts.
pub fn runs(centreline: &[Vec3]) -> Vec<Run> {
    let mut out = Vec::with_capacity(centreline.len().saturating_sub(1));
    let mut s0 = 0.0;
    for w in centreline.windows(2) {
        let a = Vec2::new(w[0].x, w[0].z);
        let b = Vec2::new(w[1].x, w[1].z);
        let d = b - a;
        let len = d.length();
        if len <= f32::EPSILON {
            continue;
        }
        let dir = d / len;
        let mut lat = Vec2::new(-dir.y, dir.x);
        if lat.y < 0.0 || (lat.y == 0.0 && lat.x < 0.0) {
            lat = -lat;
        }
        out.push(Run { s0, len, p0: a, dir, lat });
        s0 += len;
    }
    out
}

/// Total arc length of the runs in metres.
pub fn total_len(runs: &[Run]) -> f32 {
    runs.last().map_or(0.0, |r| r.s0 + r.len)
}

/// The run holding arc length `s` (clamped to the first and last run).
pub(crate) fn run_for(runs: &[Run], s: f32) -> &Run {
    runs.iter()
        .find(|r| s <= r.s0 + r.len)
        .unwrap_or_else(|| runs.last().expect("a tunnel has at least one run"))
}

/// Arc length and lateral offset of world XZ point `p`, from the first run that holds it.
pub(crate) fn locate(runs: &[Run], p: Vec2) -> Option<(f32, f32)> {
    runs.iter().find_map(|r| {
        let d = p - r.p0;
        let a = d.dot(r.dir);
        let lat = d.dot(r.lat);
        let inside = a >= -RUN_EDGE_EPS_M && a <= r.len + RUN_EDGE_EPS_M && lat.abs() <= LOCATE_MAX_LAT_M;
        inside.then(|| (r.s0 + a.clamp(0.0, r.len), lat))
    })
}

/// World point at arc length `s`, lateral `lat` and height `y` (absolute).
pub fn world(runs: &[Run], s: f32, lat: f32, y: f32) -> Vec3 {
    let r = run_for(runs, s);
    let p = r.at(s) + r.lat * lat;
    Vec3::new(p.x, y, p.y)
}

/// Godot yaw (`forward = (-sin yaw, -cos yaw)`) that turns model +X onto the direction `dir`.
pub(crate) fn yaw_for_dir(dir: Vec2) -> f32 {
    (-dir.y).atan2(dir.x)
}

/// Track-centre point of one platform end of `st`: index 0 is the x0 end, 1 the x1 end.
fn end_point(st: &SubwayStation, i: usize) -> Vec2 {
    let sizes = st.layout.sizes;
    let half = sizes.platform_m[0] * 0.5;
    let track_z = platform_track_z(&st.layout) + sizes.car_width_m * 0.5;
    let sign = if i == 1 { 1.0 } else { -1.0 };
    st.to_world(Vec2::new(sign * half, track_z))
}

/// Index of the platform end of `st` nearest to `toward` (ties go to the x1 end).
fn nearest_end(st: &SubwayStation, toward: Vec2) -> usize {
    if end_point(st, 0).distance(toward) < end_point(st, 1).distance(toward) { 0 } else { 1 }
}

/// Which platform ends of `st` open into a tunnel (index 0 = x0 end, 1 = x1 end): the end nearest
/// each partner station of `st` in `tunnels.pairs`. Centre gets both ends, west and east one each.
pub fn open_ends_for(st: &SubwayStation, stations: &[SubwayStation]) -> [bool; 2] {
    let mut open = [false; 2];
    for pair in &default_tunnels().pairs {
        let partner = if pair.from == st.id {
            &pair.to
        } else if pair.to == st.id {
            &pair.from
        } else {
            continue;
        };
        if let Some(p) = stations.iter().find(|s| &s.id == partner) {
            open[nearest_end(st, p.centre)] = true;
        }
    }
    open
}

/// One platform end of `st`, nearest to `toward`: its track-centre mouth (world XZ) and its
/// outward direction (the way the tunnel leaves the station, unit XZ).
fn mouth(st: &SubwayStation, toward: Vec2) -> (Vec2, Vec2) {
    let i = nearest_end(st, toward);
    let sign = if i == 1 { 1.0 } else { -1.0 };
    let origin = st.to_world(Vec2::ZERO);
    let out = (st.to_world(Vec2::new(sign, 0.0)) - origin).normalize();
    (end_point(st, i), out)
}

/// The tunnel centreline between two stations, at the platform floor of `a`.
///
/// `[mouth A, A + outA * lead, B + outB * lead, mouth B]` when the straight diagonal bends at most
/// `maxBendDeg` at both lead-outs. Otherwise (the station grid is turned by the site yaw) the
/// diagonal becomes a smooth cubic S-curve between the lead-outs, cut into `curveSamples` pieces.
pub(crate) fn centreline(a: &SubwayStation, b: &SubwayStation, data: &TunnelLayout) -> Vec<Vec3> {
    let lead = data.mouth_lead_m;
    let (ma, oa) = mouth(a, b.centre);
    let (mb, ob) = mouth(b, a.centre);
    let (la, lb) = (ma + oa * lead, mb + ob * lead);
    let y = a.platform_floor_y;
    let at = |p: Vec2| Vec3::new(p.x, y, p.y);
    let chord = (lb - la).normalize();
    let bend = angle_deg(oa, chord).max(angle_deg(chord, -ob));
    if bend <= data.max_bend_deg {
        return vec![at(ma), at(la), at(lb), at(mb)];
    }
    let k = (lb - la).length() / 3.0;
    let (p1, p2) = (la + oa * k, lb + ob * k);
    let n = data.curve_samples;
    let mut out = vec![at(ma), at(la)];
    out.extend((1..n).map(|i| at(cubic(la, p1, p2, lb, i as f32 / n as f32))));
    out.push(at(lb));
    out.push(at(mb));
    out
}

/// Point on the cubic Bezier `p0..p3` at parameter `t` in `[0, 1]`.
fn cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t)
}

/// Angle in degrees between two unit directions.
fn angle_deg(a: Vec2, b: Vec2) -> f32 {
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::metro::subway_walk::{station_colliders, station_colliders_open};
    use crate::metro::tunnel_path::{open_ends_for, runs};
    use crate::metro::tunnel_tests::built;

    #[test]
    fn zero_length_segment_is_skipped() {
        let r = runs(&[Vec3::ZERO, Vec3::ZERO, Vec3::X]);
        assert_eq!(r.len(), 1);
        assert!(r[0].dir.is_finite());
        assert!(r[0].lat.is_finite());
    }

    #[test]
    fn centre_opens_both_ends_and_each_partner_one() {
        let (st, _) = built();
        let find = |id: &str| st.iter().find(|s| s.id == id).expect("station");
        assert_eq!(open_ends_for(find("centre"), &st), [true, true]);
        for id in ["west", "east"] {
            let open = open_ends_for(find(id), &st);
            assert_eq!(open.iter().filter(|o| **o).count(), 1, "{id} opens one end");
        }
    }

    #[test]
    fn an_open_end_drops_its_rubble_plug_only() {
        let (st, _) = built();
        let west = st.iter().find(|s| s.id == "west").expect("west");
        let open = open_ends_for(west, &st);
        let closed = station_colliders(west).len();
        let with_open = station_colliders_open(west, open).len();
        assert_eq!(closed - with_open, 1, "one plug left out at the open end");
    }
}
