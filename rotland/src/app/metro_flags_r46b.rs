//! R46b tunnel spot poses for `--metro=tunnel*`: the `centre_west` tunnel, from the 03 layout
//! (`world::metro::tunnel`), and the centre platform view of its mouth. The numbers that place the
//! spots are in `data/subway.json` (`flagPoses` tunnel keys). Pure maths; the test flag state is in
//! `test_flags/tunnel.rs`.

use std::sync::OnceLock;

use glam::{Vec2, Vec3};
use serde::Deserialize;
use world::metro::MetroWorld;
use world::metro::subway::{SubwayStation, subway_stations};
use world::metro::tunnel::{SubwayTunnel, point_at_fraction, subway_tunnels, tunnel_length_m};
use world::metro::tunnel_path;

use super::metro_flags::{MetroPose, MetroSpot, yaw_facing};

/// The tunnel the flags stand in.
const FLAG_TUNNEL_ID: &str = "centre_west";
/// How far ahead along the path the `tunnel` spot looks (fraction units).
const AHEAD_STEP: f32 = 0.05; // new: DECISIONS 2026-11-28 (R46b-01 look-ahead step)

/// The tunnel keys of `flagPoses` in `data/subway.json`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TunnelPoseNumbers {
    pub tunnel_door_view_m: f32,
    pub tunnel_wreck_view_m: f32,
    pub tunnel_pose_fraction: f32,
    pub tunnel_mouth_view_m: f32,
    pub tunnel_mouth_in_m: f32,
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

/// True for the five tunnel flag spots.
pub fn is_tunnel_spot(spot: MetroSpot) -> bool {
    matches!(
        spot,
        MetroSpot::Tunnel
            | MetroSpot::TunnelDoor
            | MetroSpot::TunnelWreck
            | MetroSpot::TunnelDark
            | MetroSpot::TunnelMouth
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
/// the door and wreck views stand a fixed distance before their target along the path. The mouth
/// view is on the platform, so it has no path fraction.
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

/// The track-bed point at path fraction `f` (lateral 0, floor height): the feet of every tunnel
/// spot. Uses the tunnel's own frame, so the walkway side is the one the walk and props use.
fn stand_point(t: &SubwayTunnel, f: f32) -> Vec3 {
    let rs = tunnel_path::runs(&t.centreline);
    tunnel_path::world(&rs, tunnel_path::total_len(&rs) * f, 0.0, t.centreline[0].y)
}

/// The R46b pose for `spot` (the tunnel spots and the mouth view), or None for other spots or when
/// the tunnel is missing.
pub fn r46b_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    if !is_tunnel_spot(spot) {
        return None;
    }
    let stations = subway_stations(&metro.layout);
    let tunnels = subway_tunnels(&stations);
    let t = tunnels.iter().find(|t| t.id == FLAG_TUNNEL_ID)?;
    if spot == MetroSpot::TunnelMouth {
        return mouth_pose(t, &stations);
    }
    let f = tunnel_stand_fraction(spot, t)?;
    let stand = stand_point(t, f);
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

/// The mouth view: on the platform of the tunnel's first station, `tunnelMouthViewM` in from the
/// platform end that opens into the tunnel, `tunnelMouthInM` in from the track-side platform edge.
/// The feet are at platform height and the view faces the mouth.
fn mouth_pose(t: &SubwayTunnel, stations: &[SubwayStation]) -> Option<MetroPose> {
    let n = tunnel_pose_numbers();
    let st = stations.iter().find(|s| s.id == t.from)?;
    let data = &st.layout;
    let half = data.sizes.platform_m[0] * 0.5;
    // The track-side platform edge is the platform's -z edge (`subway.rs` platform_track_z + car width).
    let edge_z = data.plan.platform_centre_m[1] - data.sizes.platform_m[1] * 0.5;
    let mouth = t.centreline[0];
    let mouth_xz = Vec2::new(mouth.x, mouth.z);
    // The platform end nearest the mouth: +half or -half along the station frame x.
    let near = |sign: f32| st.to_world(Vec2::new(sign * half, edge_z)).distance(mouth_xz);
    let sign = if near(1.0) <= near(-1.0) { 1.0 } else { -1.0 };
    let stand = st.to_world(Vec2::new(sign * (half - n.tunnel_mouth_view_m), edge_z + n.tunnel_mouth_in_m));
    Some(MetroPose { pos: stand, yaw: yaw_facing(mouth_xz - stand), top: None, y: Some(st.platform_floor_y) })
}
