//! Fixed spots on the island and the lake shore: cabin, motor boat, wrecks and their loot crates.
//! Everything is relative to dock 0 and the island centre, never a fixed world position.

use glam::{IVec2, Vec2};

use crate::generator::WorldGenerator;
use crate::lake::island::Island;
use crate::lake::island_content::IslandContent;
use crate::lake::layout::LakeLayout;

/// Walk step when searching along a ray (a fraction of the 0.8 m wreck depth tolerance).
// new: DECISIONS 2026-11-30 (search step for the wreck depth and the dry crate spot)
const STEP_M: f32 = 0.25;
/// Longest walk when searching along a ray.
// new: DECISIONS 2026-11-30 (longer than the lake half-width, so the search always ends)
const MAX_WALK_M: f32 = 120.0;
/// Bisection range for the lake far shore (the lake is about 500 m across).
// new: DECISIONS 2026-11-30 (outside the lake in every layout)
const SHORE_SEARCH_M: f32 = 600.0;
/// Bisection steps for the far shore, enough for centimetres over 600 m.
// new: DECISIONS 2026-11-30 (40 halvings of 600 m is far below 1 cm)
const BISECT_STEPS: u32 = 40;

/// Unit vector (+Y if the input is zero).
pub fn unit(v: Vec2) -> Vec2 {
    if v.length_squared() > 1e-6 {
        v.normalize()
    } else {
        Vec2::Y
    }
}

/// Rotates `v` counter-clockwise (in the x/z plane) by `deg` degrees.
pub fn rotate(v: Vec2, deg: f32) -> Vec2 {
    let (s, c) = deg.to_radians().sin_cos();
    Vec2::new(c * v.x - s * v.y, s * v.x + c * v.y)
}

/// The chunk that holds point `p`.
pub fn chunk_of(p: Vec2) -> IVec2 {
    IVec2::new(
        (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (p.y / WorldGenerator::CHUNK_SIZE).floor() as i32,
    )
}

/// Yaw that turns a prop's forward (-Z in Godot, yaw forward = (-sin, -cos)) to `dir`.
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// Converts a point in a prop's frame (x across, z forward) to world x/z.
pub fn local_to_world(origin: Vec2, yaw: f32, local: Vec2) -> Vec2 {
    let (s, c) = yaw.sin_cos();
    origin + Vec2::new(c * local.x + s * local.y, -s * local.x + c * local.y)
}

/// Dock 0's end (the lake's first dock), or a point to the +Y side when the lake has no dock.
pub fn dock_point(lake: &LakeLayout, island: &Island) -> Vec2 {
    lake.docks
        .first()
        .map_or(island.centre + Vec2::Y * 100.0, |dock| dock.end)
}

/// The cabin centre (the island centre) and its yaw: the door (negative z) faces dock 0.
pub fn cabin_placement(lake: &LakeLayout, island: &Island) -> (Vec2, f32) {
    let dir = unit(dock_point(lake, island) - island.centre);
    (island.centre, yaw_facing(dir))
}

/// The motor boat's wreck spot and its floating spot (R50-06a), on the dock-0 side of the island.
pub fn motor_spots(lake: &LakeLayout, island: &Island, content: &IslandContent) -> (Vec2, Vec2) {
    let dock = dock_point(lake, island);
    (
        island.point_out(dock, content.motor_wreck_spot_m),
        island.point_out(dock, content.motor_float_spot_m),
    )
}

/// Distance from `p` to the segment `a`-`b`.
pub fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_squared();
    // new: DECISIONS 2026-11-30 (guards the division for a zero-length segment)
    let t = if len2 > 1e-9 { ((p - a).dot(ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

/// Where no random prop may stand: the cabin, the motor boat spots, and the strip from the motor
/// boat beach to the cabin.
#[derive(Debug, Clone, Copy)]
pub struct Keepout {
    pub motor_wreck: Vec2,
    pub motor_float: Vec2,
    pub cabin: Vec2,
    pub clear_m: f32,
    pub path_half_width_m: f32,
}

impl Keepout {
    pub fn new(lake: &LakeLayout, island: &Island, content: &IslandContent) -> Self {
        let (motor_wreck, motor_float) = motor_spots(lake, island, content);
        let (cabin, _) = cabin_placement(lake, island);
        Self {
            motor_wreck,
            motor_float,
            cabin,
            clear_m: content.clear_radius_m,
            path_half_width_m: content.path_half_width_m,
        }
    }

    /// True if a random prop at `p` would be in a keep-out zone.
    pub fn blocks(&self, p: Vec2) -> bool {
        p.distance(self.motor_wreck) < self.clear_m
            || p.distance(self.motor_float) < self.clear_m
            || p.distance(self.cabin) < self.clear_m
            || segment_distance(p, self.motor_wreck, self.motor_float) < self.clear_m
            || segment_distance(p, self.motor_wreck, self.cabin) < self.path_half_width_m
    }
}

/// One wreck: its model, its place in the water (or on the beach), its yaw, and its one dry crate.
#[derive(Debug, Clone, PartialEq)]
pub struct WreckSite {
    pub model: String,
    pub position: Vec2,
    pub yaw: f32,
    pub crate_at: Vec2,
    pub loot: String,
}

/// First point along `dir` from `start` (inclusive) where `done` holds, within `MAX_WALK_M`.
fn walk_until(start: Vec2, dir: Vec2, done: impl Fn(Vec2) -> bool) -> Option<Vec2> {
    let steps = (MAX_WALK_M / STEP_M) as u32;
    (0..=steps)
        .map(|k| start + dir * (k as f32 * STEP_M))
        .find(|&p| done(p))
}

/// Point where the lake's outer shore is crossed along a ray from the lake centre.
fn lake_shore_along(lake: &LakeLayout, dir: Vec2) -> Option<Vec2> {
    let at = |t: f32| lake.center + dir * t;
    if lake.outer_shore_distance(at(SHORE_SEARCH_M)) < 0.0 {
        return None;
    }
    let (mut lo, mut hi) = (0.0_f32, SHORE_SEARCH_M);
    for _ in 0..BISECT_STEPS {
        let mid = 0.5 * (lo + hi);
        if lake.outer_shore_distance(at(mid)) >= 0.0 {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Some(at(hi))
}

/// The wreck sites in the order of `content.wrecks`. A site that cannot be found is left out.
pub fn wreck_sites(lake: &LakeLayout, island: &Island, content: &IslandContent) -> Vec<WreckSite> {
    let dock = dock_point(lake, island);
    let island_far = unit(island.centre - dock);
    let lake_far = unit(lake.center - dock);
    let depth = content.wreck_depth_m;
    let margin = content.crate_land_margin_m;
    content
        .wrecks
        .iter()
        .filter_map(|w| {
            let (position, outward, crate_at) = match w.site.as_str() {
                "island" => {
                    let dir = rotate(island_far, w.angle_deg);
                    let start = island.landing_spot(island.centre + dir * 100.0);
                    let at = walk_until(start, dir, |p| lake.depth_at(p) >= depth)?;
                    let inward = unit(island.centre - at);
                    let crate_at = walk_until(at, inward, |q| lake.shore_distance(q) >= margin)?;
                    (at, dir, crate_at)
                }
                "islandBeach" => {
                    let dir = rotate(island_far, w.angle_deg);
                    let toward = island.centre + dir * 100.0;
                    // Both spots are inland (negative metres from the waterline).
                    let at = island.point_out(toward, -content.beach_boat_m);
                    let crate_at = island.point_out(toward, -content.beach_crate_m);
                    (at, dir, crate_at)
                }
                "lakeFarShore" => {
                    let dir = rotate(lake_far, w.angle_deg);
                    let shore = lake_shore_along(lake, dir)?;
                    let at = walk_until(shore, -dir, |p| lake.depth_at(p) >= depth)?;
                    let crate_at = walk_until(at, dir, |q| lake.shore_distance(q) >= margin)?;
                    (at, dir, crate_at)
                }
                _ => return None,
            };
            // The wreck lies along the shore: its yaw is the tangent of the outward direction.
            let tangent = Vec2::new(-outward.y, outward.x);
            Some(WreckSite {
                model: w.model.clone(),
                position,
                yaw: yaw_facing(tangent),
                crate_at,
                loot: w.loot.clone(),
            })
        })
        .collect()
}
