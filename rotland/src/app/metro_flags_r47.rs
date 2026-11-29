//! R47-03 wall spot for `--metro=wallback`: a pose in the centre subway ticket hall with the
//! player's back to the far hall wall, so a third-person camera is pulled in against the wall.
//! The distance from the wall is `wallBackFromWallM` in `data/subway.json` `flagPoses`. Pure maths.

use std::sync::OnceLock;

use glam::Vec2;
use serde::Deserialize;
use world::metro::MetroWorld;
use world::metro::subway::{SubwayStation, subway_stations};

use super::metro_flags::{MetroPose, MetroSpot, yaw_facing};

/// The station the wall spot stands in (same station as the other subway flags).
const FLAG_STATION_ID: &str = "centre";

/// The R47 key of `flagPoses` in `data/subway.json`.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WallBackNumbers {
    pub wall_back_from_wall_m: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlagPoseFile {
    flag_poses: WallBackNumbers,
}

/// Reads `wallBackFromWallM` from `data/subway.json` (cached). Panics on a missing key.
pub fn wall_back_numbers() -> &'static WallBackNumbers {
    static CACHE: OnceLock<WallBackNumbers> = OnceLock::new();
    CACHE.get_or_init(|| {
        let path = paths::repo_path("data/subway.json");
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let file: FlagPoseFile =
            serde_json::from_str(&json).expect("data/subway.json flagPoses wallBackFromWallM must be valid");
        file.flag_poses
    })
}

/// The centre subway station, or None when the city has no such station.
fn flag_station(metro: &MetroWorld) -> Option<SubwayStation> {
    subway_stations(&metro.layout)
        .into_iter()
        .find(|s| s.id == FLAG_STATION_ID)
}

/// The R47 pose for `spot`, or None when `spot` is not an R47 spot or the station is missing.
pub(super) fn r47_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    let st = flag_station(metro)?;
    match spot {
        MetroSpot::WallBack => Some(wallback_pose(&st, wall_back_numbers())),
        _ => None,
    }
}

/// Ticket hall: `wallBackFromWallM` in front of the far hall wall, on the centre line. The player
/// faces the stair edge, so the far wall is behind the camera.
pub fn wallback_pose(st: &SubwayStation, numbers: &WallBackNumbers) -> MetroPose {
    let data = &st.layout;
    // The hall's +x end wall is solid (the z ends have the stair gap and the kiosk shaft gaps,
    // where the camera would slide into the stairs). R47 lead fix.
    let side_wall_x = data.plan.hall_centre_m[0] + data.sizes.hall_m[0] * 0.5;
    let z = data.plan.hall_centre_m[1];
    let pos = st.to_world(Vec2::new(side_wall_x - numbers.wall_back_from_wall_m, z));
    let hall_middle = st.to_world(Vec2::from(data.plan.hall_centre_m));
    MetroPose { pos, yaw: yaw_facing(hall_middle - pos), top: None, y: Some(st.hall_floor_y) }
}
