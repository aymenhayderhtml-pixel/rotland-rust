use super::*;

/// Camera settings for the `top` spot: the rig's pitch (radians, negative = down) and spring length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TopView {
    pub pitch: f32,
    pub spring: f32,
}

/// Where to teleport: world XZ, Godot yaw, optional camera override, and optional roof/lobby Y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetroPose {
    pub pos: Vec2,
    pub yaw: f32,
    pub top: Option<TopView>,
    pub y: Option<f32>,
}

/// Yaw that faces along `dir` (world XZ): forward = (-sin yaw, -cos yaw).
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// Rig spring length that puts the camera `height` metres above the feet when the camera looks
/// down at `pitch` (negative radians). The camera sits behind the pivot along `-forward`.
pub fn top_spring(height: f32, eye_height: f32, pitch: f32) -> f32 {
    (height - eye_height) / -pitch.sin()
}

/// The avenue whose centreline is closest to `p` (site-local). None when the city has no avenue.
pub fn nearest_avenue(streets: &[MetroStreet], p: Vec2) -> Option<&MetroStreet> {
    let dist = |s: &MetroStreet| s.closest_point(p).distance_squared(p);
    streets.iter().filter(|s| s.avenue).min_by(|a, b| dist(a).total_cmp(&dist(b)))
}

/// The street (or avenue) whose centreline is closest to `p` (site-local).
pub(super) fn nearest_street(streets: &[MetroStreet], p: Vec2) -> Option<&MetroStreet> {
    let dist = |s: &MetroStreet| s.closest_point(p).distance_squared(p);
    streets.iter().min_by(|a, b| dist(a).total_cmp(&dist(b)))
}

/// `EDGE_INSET_M` along the avenue from `entrance` toward `far`, looking at `center`.
pub fn edge_pose(entrance: Vec2, far: Vec2, center: Vec2) -> MetroPose {
    let inward = (far - entrance).normalize_or_zero();
    let pos = entrance + inward * EDGE_INSET_M;
    MetroPose { pos, yaw: yaw_facing(center - pos), top: None, y: None }
}

/// The city centre, looking along the avenue direction `avenue_dir` (world XZ).
pub fn core_pose(center: Vec2, avenue_dir: Vec2) -> MetroPose {
    MetroPose { pos: center, yaw: yaw_facing(avenue_dir), top: None, y: None }
}

/// The point `back` metres before the polyline's end, and the travel direction there.
pub fn point_back_from_end(points: &[Vec2], back: f32) -> Option<(Vec2, Vec2)> {
    let mut left = back;
    for w in points.windows(2).rev() {
        let seg = w[0].distance(w[1]);
        let dir = (w[1] - w[0]).normalize_or_zero();
        if seg > 0.0 && seg >= left {
            return Some((w[1] - dir * left, dir));
        }
        left -= seg;
    }
    let first = *points.first()?;
    let dir = points.get(1).map_or(Vec2::X, |b| (*b - first).normalize_or(Vec2::X));
    Some((first, dir))
}

/// On the highway shoulder `HIGHWAY_BACK_M` before the city, looking along the road at the city.
pub fn highway_pose(points: &[Vec2], width: f32) -> Option<MetroPose> {
    let (on_road, dir) = point_back_from_end(points, HIGHWAY_BACK_M)?;
    let side = Vec2::new(-dir.y, dir.x);
    let pos = on_road + side * (width * 0.5 - SHOULDER_IN_M);
    let end = *points.last()?;
    Some(MetroPose { pos, yaw: yaw_facing(end - pos), top: None, y: None })
}

/// `distance` metres from the town centre on the side facing the city, looking at `center`.
pub fn town_view_pose(town_center: Vec2, center: Vec2, distance: f32) -> MetroPose {
    let toward_city = (center - town_center).normalize_or(Vec2::X);
    let pos = town_center + toward_city * distance;
    MetroPose { pos, yaw: yaw_facing(center - pos), top: None, y: None }
}

/// Above the Core centre, looking down `TOP_PITCH_DEG` toward the city from the highway side
/// (`from` is the highway's end on the city edge). The camera sits on the spring behind the pivot.
pub fn top_pose(center: Vec2, from: Vec2, eye_height: f32) -> MetroPose {
    let pitch = -TOP_PITCH_DEG.to_radians();
    let spring = top_spring(TOP_HEIGHT_M, eye_height, pitch);
    MetroPose { pos: center, yaw: yaw_facing(center - from), top: Some(TopView { pitch, spring }), y: None }
}

/// World XZ unit direction that a tower's front (its lobby door, Blender +Y / glTF -Z) faces.
pub fn tower_front_dir(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}
