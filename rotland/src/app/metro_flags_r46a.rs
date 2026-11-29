//! R46a subway spot poses for `--metro=subway*`: the street kiosk, the ticket hall, the platform,
//! the first train car and the dark hall of the `centre` station. Positions come from the station
//! frame in `world::metro::subway` (no geometry is re-derived here). Pure maths.

use glam::Vec2;
use world::metro::MetroWorld;
use world::metro::subway::{SubwayStation, subway_stations};

use super::metro_flags::{MetroPose, MetroSpot, yaw_facing};

/// The station the subway flags stand in.
const FLAG_STATION_ID: &str = "centre";

/// True for the five subway flag spots.
pub fn is_subway_spot(spot: MetroSpot) -> bool {
    matches!(
        spot,
        MetroSpot::Subway
            | MetroSpot::SubwayHall
            | MetroSpot::SubwayPlatform
            | MetroSpot::SubwayTrain
            | MetroSpot::SubwayDark
            | MetroSpot::WallBack
    )
}

/// The hour a subway spot starts at: 23:00 for the dark hall, noon for the rest.
pub fn spot_hour(spot: MetroSpot) -> f32 {
    match spot {
        MetroSpot::SubwayDark => 23.0, // new: DECISIONS 2026-11-28
        _ => 12.0,                     // new: DECISIONS 2026-11-28
    }
}

/// The flashlight state a subway spot starts with. Only the three lit spots turn it on.
pub fn spot_flashlight(spot: MetroSpot) -> bool {
    !matches!(spot, MetroSpot::Subway | MetroSpot::SubwayDark)
}

/// The centre subway station, or None when the city has no such station.
fn flag_station(metro: &MetroWorld) -> Option<SubwayStation> {
    subway_stations(&metro.layout)
        .into_iter()
        .find(|s| s.id == FLAG_STATION_ID)
}

/// The R46a pose for `spot` in the centre station, or None when the station is missing.
pub(super) fn r46a_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    let st = flag_station(metro)?;
    match spot {
        MetroSpot::Subway => Some(street_pose(&st)),
        MetroSpot::SubwayHall => Some(hall_pose(&st, false)),
        MetroSpot::SubwayDark => Some(hall_pose(&st, true)),
        MetroSpot::SubwayPlatform => Some(platform_pose(&st)),
        MetroSpot::SubwayTrain => Some(train_pose(&st)),
        _ => None,
    }
}

/// Street: `kioskFrontM` out from the kiosk's street edge, facing the first kiosk. Surface, so no
/// floor Y (the teleport puts the player on the street ground).
fn street_pose(st: &SubwayStation) -> MetroPose {
    let data = &st.layout;
    let kiosk_local = Vec2::from(data.plan.kiosk_centres_m[0]);
    let edge_z = kiosk_local.y + data.sizes.kiosk_m[1] * 0.5;
    let pos = st.to_world(Vec2::new(kiosk_local.x, edge_z + data.flag_poses.kiosk_front_m));
    MetroPose { pos, yaw: yaw_facing(st.entrances[0] - pos), top: None, y: None }
}

/// Ticket hall: `hallTurnstileM` in from the stair edge of the hall, on the centre line. The lit
/// spot faces the far hall wall (the booth side); the dark spot faces back at the stair.
fn hall_pose(st: &SubwayStation, dark: bool) -> MetroPose {
    let data = &st.layout;
    let stair_edge_z = data.plan.hall_centre_m[1] - data.sizes.hall_m[1] * 0.5;
    let far_wall_z = data.plan.hall_centre_m[1] + data.sizes.hall_m[1] * 0.5;
    let pos_local = Vec2::new(data.plan.hall_centre_m[0], stair_edge_z + data.flag_poses.hall_turnstile_m);
    let target_local = Vec2::new(data.plan.hall_centre_m[0], if dark { stair_edge_z } else { far_wall_z });
    let pos = st.to_world(pos_local);
    MetroPose {
        pos,
        yaw: yaw_facing(st.to_world(target_local) - pos),
        top: None,
        y: Some(st.hall_floor_y),
    }
}

/// Platform: `platformStairM` along the platform from the stair foot (the platform edge where the
/// ramp lands), facing the middle car of the train.
fn platform_pose(st: &SubwayStation) -> MetroPose {
    let data = &st.layout;
    let foot_z = data.plan.platform_centre_m[1] + data.sizes.platform_m[1] * 0.5;
    // R46a-07: 2 m in from the back wall (the wall stands on the platform edge line, so the old spot was inside it).
    const IN_FROM_WALL_M: f32 = 2.0; // new: DECISIONS 2026-11-28 (R46a-07 platform pose offset)
    let pos = st.to_world(Vec2::new(data.flag_poses.platform_stair_m, foot_z - IN_FROM_WALL_M));
    let car = st.train_car_centres.get(st.train_car_centres.len() / 2).copied().unwrap_or(st.platform_centre);
    MetroPose { pos, yaw: yaw_facing(car - pos), top: None, y: Some(st.platform_floor_y) }
}

/// First car: on the platform `trainDoorM` in front of the car door (the platform-side wall, middle of
/// the car), facing into the car. R46a-07: the pose used to sit at the car centre, inside the wall.
fn train_pose(st: &SubwayStation) -> MetroPose {
    let data = &st.layout;
    let (plat, sizes) = (data.plan.platform_centre_m, data.sizes);
    // Station frame, as in `subway.rs`: the first car's middle and its platform-side wall.
    let car_x = plat[0] - sizes.car_length_m * sizes.train_cars as f32 * 0.5 + sizes.car_length_m * 0.5;
    let track_z = plat[1] - sizes.platform_m[1] * 0.5 - sizes.car_width_m;
    let door_local = Vec2::new(car_x, track_z + sizes.car_width_m);
    let inside_local = Vec2::new(car_x, track_z + sizes.car_width_m * 0.5);
    let pos = st.to_world(door_local + Vec2::new(0.0, data.flag_poses.train_door_m));
    let target = st.to_world(inside_local);
    MetroPose { pos, yaw: yaw_facing(target - pos), top: None, y: Some(st.platform_floor_y) }
}
