//! Getting into and out of a rowing boat, and the dock spots where boats start.

use glam::Vec2;
use world::{LakeLayout, LakeZone};

use super::config::BoatConfig;
use super::motion::{Boat, dock_spot_side_m};
use crate::swimming::is_on_dock;

/// Where the player stands after getting out of the boat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GetOutSpot {
    Dock(Vec2),
    Dry(Vec2),
    Water(Vec2),
}

/// Distance from `p` to the nearest point of the hull rectangle (XZ).
pub fn distance_to_hull(boat: &Boat, p: Vec2, cfg: &BoatConfig) -> f32 {
    let fwd = boat.forward();
    let right = Vec2::new(-fwd.y, fwd.x);
    let d = p - boat.pos;
    let along = d.dot(fwd).abs() - cfg.hull_half_length_m;
    let across = d.dot(right).abs() - cfg.hull_half_width_m;
    along.max(0.0).hypot(across.max(0.0))
}

/// True when the player may climb in: close enough, and not in deep water
/// (a dock counts as safe even over deep water at its end).
pub fn can_get_in(
    boat: &Boat,
    player_xz: Vec2,
    zone_at_player: LakeZone,
    on_dock: bool,
    cfg: &BoatConfig,
) -> bool {
    let safe_spot = zone_at_player != LakeZone::Deep || on_dock;
    safe_spot && distance_to_hull(boat, player_xz, cfg) <= cfg.get_in_range_m
}

/// Eight points around the hull at `getOutRangeM` from its edge, starting at the bow.
fn ring_points(boat: &Boat, cfg: &BoatConfig) -> [Vec2; 8] {
    let reach = cfg.hull_half_length_m + cfg.get_out_range_m;
    std::array::from_fn(|i| {
        let a = std::f32::consts::TAU * i as f32 / 8.0;
        // Angle 0 is straight ahead of the boat, then clockwise.
        let fwd = boat.forward();
        let right = Vec2::new(-fwd.y, fwd.x);
        let dir = fwd * a.cos() + right * a.sin();
        boat.pos + dir * reach
    })
}

/// Chooses where the player lands when getting out.
/// Dock first, then dry land, else the deepest ring point (the water side).
pub fn get_out_spot(boat: &Boat, lake: &LakeLayout, cfg: &BoatConfig) -> GetOutSpot {
    let ring = ring_points(boat, cfg);
    if let Some(p) = ring.iter().copied().find(|p| is_on_dock(lake, *p)) {
        return GetOutSpot::Dock(p);
    }
    if let Some(p) = ring
        .iter()
        .copied()
        .find(|p| matches!(lake.zone_at(*p), LakeZone::Land | LakeZone::Beach))
    {
        return GetOutSpot::Dry(p);
    }
    let deepest = ring
        .iter()
        .copied()
        .max_by(|a, b| lake.depth_at(*a).total_cmp(&lake.depth_at(*b)))
        .unwrap_or(boat.pos);
    GetOutSpot::Water(deepest)
}

/// One boat per dock, tied just outside the dock block zone beside the dock end, bow toward land.
pub fn dock_spots(lake: &LakeLayout, cfg: &BoatConfig) -> Vec<Boat> {
    let side = dock_spot_side_m(lake, cfg);
    lake.docks
        .iter()
        .enumerate()
        .map(|(i, dock)| {
            let dir = dock.forward();
            let perp = Vec2::new(-dir.y, dir.x);
            // Forward of a boat is (-sin yaw, -cos yaw); the bow points back to land (-dir).
            let yaw = dir.x.atan2(dir.y);
            Boat {
                id: format!("dock_{i}"),
                pos: dock.end + perp * side,
                yaw,
                speed: 0.0,
            }
        })
        .collect()
}
