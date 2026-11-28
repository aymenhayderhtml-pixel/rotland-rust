//! R46b tunnel spot poses for `--metro=tunnel*`: the `centre_west` tunnel, from the 03 layout
//! (`world::metro::tunnel`). The numbers that place the spots are in `data/subway.json`
//! (`flagPoses` tunnel keys). Pure maths; the test flag state is in `test_flags/tunnel.rs`.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::Deserialize;
use world::metro::MetroWorld;
use world::metro::subway::subway_stations;
use world::metro::tunnel::{SubwayTunnel, point_at_fraction, subway_tunnels, tunnel_length_m};

use super::metro_flags::{MetroPose, MetroSpot, yaw_facing};

/// The tunnel the flags stand in.
const FLAG_TUNNEL_ID: &str = "centre_west";
/// Step used to read the tunnel direction at a path fraction (fraction units).
const TANGENT_STEP: f32 = 0.001; // new: DECISIONS 2026-11-28 (R46b-01 direction sample step)
/// How far ahead along the path the `tunnel` spot looks (fraction units).
const AHEAD_STEP: f32 = 0.05; // new: DECISIONS 2026-11-28 (R46b-01 look-ahead step)

/// The tunnel keys of `flagPoses` in `data/subway.json`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TunnelPoseNumbers {
    pub tunnel_door_view_m: f32,
    pub tunnel_wreck_view_m: f32,
    pub tunnel_pose_fraction: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlagPoseFile {
    flag_poses: TunnelPoseNumbers,
}

/// Reads the tunnel pose numbers from `data/subway.json` (cached). Panics on a missing key.
pub fn tunnel_pose_numbers() -> &'static TunnelPoseNumbers {
    static CACHE: OnceLock<TunnelPoseNumbers> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path("data/subway.json");
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let file: FlagPoseFile =
            serde_json::from_str(&json).expect("data/subway.json flagPoses tunnel keys must be valid");
        file.flag_poses
    })
}

/// True for the four tunnel flag spots.
pub fn is_tunnel_spot(spot: MetroSpot) -> bool {
    matches!(
        spot,
        MetroSpot::Tunnel | MetroSpot::TunnelDoor | MetroSpot::TunnelWreck | MetroSpot::TunnelDark
    )
}

/// The hour a tunnel spot starts at: 23:00 for the dark spot, noon for the rest.
pub fn tunnel_spot_hour(spot: MetroSpot) -> f32 {
    match spot {
        MetroSpot::TunnelDark => 23.0, // new: DECISIONS 2026-11-28
        _ => 12.0,                     // new: DECISIONS 2026-11-28
    }
}

/// The flashlight state a tunnel spot starts with: only the dark spot turns it off.
pub fn tunnel_spot_flashlight(spot: MetroSpot) -> bool {
    !matches!(spot, MetroSpot::TunnelDark)
}

/// The path fraction a tunnel spot stands at. `tunnel` and `tunnel_dark` use `tunnelPoseFraction`;
/// the door and wreck views stand a fixed distance before their target along the path.
pub fn tunnel_stand_fraction(spot: MetroSpot, t: &SubwayTunnel) -> Option<f32> {
    let n = tunnel_pose_numbers();
    let total = tunnel_length_m(t);
    match spot {
        MetroSpot::Tunnel | MetroSpot::TunnelDark => Some(n.tunnel_pose_fraction),
        MetroSpot::TunnelDoor => Some(t.data.door_fraction - n.tunnel_door_view_m / total),
        MetroSpot::TunnelWreck => Some(t.data.wreck_fraction - n.tunnel_wreck_view_m / total),
        _ => None,
    }
}

/// The unit lateral direction of the walkway side at path fraction `f`. It is perpendicular to the
/// tunnel direction, with a positive world z part (the same rule as `tunnel_path::runs`).
fn walkway_side(t: &SubwayTunnel, f: f32) -> Vec2 {
    let a = point_at_fraction(t, (f - TANGENT_STEP).max(0.0));
    let b = point_at_fraction(t, (f + TANGENT_STEP).min(1.0));
    let dir = Vec2::new(b.x - a.x, b.z - a.z).normalize_or_zero();
    let lat = Vec2::new(-dir.y, dir.x);
    if lat.y < 0.0 || (lat.y == 0.0 && lat.x < 0.0) { -lat } else { lat }
}

/// The floor point at path fraction `f`, or on the walkway (`bore/2 - walkway/2` to the walkway
/// side) with the feet on the walkway top (`walkwayRaiseM` above the floor).
fn stand_point(t: &SubwayTunnel, f: f32, on_walkway: bool) -> Vec3 {
    let base = point_at_fraction(t, f);
    if !on_walkway {
        return base;
    }
    // data: subway.json tunnels.boreWidthM / walkwayWidthM (via SubwayTunnel data)
    let offset = t.bore_width_m * 0.5 - t.data.walkway_width_m * 0.5;
    let lat = walkway_side(t, f) * offset;
    Vec3::new(base.x + lat.x, base.y + t.data.walkway_raise_m, base.z + lat.y)
}

/// The R46b pose for `spot` in the `centre_west` tunnel, or None for other spots or when the
/// tunnel is missing.
pub fn r46b_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    if !is_tunnel_spot(spot) {
        return None;
    }
    let stations = subway_stations(&metro.layout);
    let tunnels = subway_tunnels(&stations);
    let t = tunnels.iter().find(|t| t.id == FLAG_TUNNEL_ID)?;
    let f = tunnel_stand_fraction(spot, t)?;
    let on_walkway = !matches!(spot, MetroSpot::Tunnel | MetroSpot::TunnelDark);
    let stand = stand_point(t, f, on_walkway);
    let aim = match spot {
        MetroSpot::TunnelDoor => t.doors.first()?.at,
        MetroSpot::TunnelWreck => t.wreck.centre,
        _ => point_at_fraction(t, (f + AHEAD_STEP).min(1.0)),
    };
    Some(MetroPose {
        pos: Vec2::new(stand.x, stand.z),
        yaw: yaw_facing(Vec2::new(aim.x - stand.x, aim.z - stand.z)),
        top: None,
        y: Some(stand.y),
    })
}
