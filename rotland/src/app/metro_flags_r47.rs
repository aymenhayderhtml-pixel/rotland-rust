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

/// Ticket hall: `wallBackFromWallM` in front of the solid +x end wall, facing along the hall.
/// It stands in the open strip between the stair edge and the kiosk shafts: beside a shaft, its
/// side wall is only about a metre in front of the end wall and fills the view (R48).
pub fn wallback_pose(st: &SubwayStation, numbers: &WallBackNumbers) -> MetroPose {
    let data = &st.layout;
    let side_wall_x = data.plan.hall_centre_m[0] + data.sizes.hall_m[0] * 0.5;
    let z = open_strip_z(st);
    let pos = st.to_world(Vec2::new(side_wall_x - numbers.wall_back_from_wall_m, z));
    let ahead = st.to_world(Vec2::new(data.plan.hall_centre_m[0], z));
    MetroPose { pos, yaw: yaw_facing(ahead - pos), top: None, y: Some(st.hall_floor_y) }
}

/// Station z of the middle of the hall strip that has no kiosk shafts in it.
pub fn open_strip_z(st: &SubwayStation) -> f32 {
    let data = &st.layout;
    let stair_edge = data.plan.hall_centre_m[1] - data.sizes.hall_m[1] * 0.5;
    let shafts = data.plan.kiosk_centres_m.iter().map(|c| c[1] - data.sizes.kiosk_m[1] * 0.5);
    (stair_edge + shafts.fold(f32::MAX, f32::min)) * 0.5
}
