//! R45 spot poses for `--metro=<spot>`: the wild park (`park`, `park_pond`) and the stadium
//! (`stadium`, `stadium_in`, `stadium_night`). Geometry comes from `park.json` / `stadium.json`
//! through the R45-02/03 functions. Pure maths.

use glam::Vec2;
use world::metro::MetroWorld;
use world::metro::park::{default_park, park_pond_world, park_site};
use world::metro::stadium::{StadiumSite, default_stadium, stadium_site};

use super::metro_flags::{MetroPose, MetroSpot, TopView, yaw_facing};

/// Park spot: the camera stands this far from the park centre, on the pond side.
pub const PARK_VIEW_M: f32 = 10.0; // new: DECISIONS 2026-11-28
/// Park spot: the camera looks down this many degrees over the trees.
pub const PARK_PITCH_DEG: f32 = 28.0; // new: DECISIONS 2026-11-28
/// Park spot: third-person spring length behind the player.
pub const PARK_SPRING_M: f32 = 24.0; // new: DECISIONS 2026-11-28
/// Pond spot: the player stands this far past the pond edge, facing the water.
pub const POND_VIEW_OUT_M: f32 = 3.0; // new: DECISIONS 2026-11-28
/// Stadium day spot: this far out from the north gate, on the avenue.
pub const STADIUM_DAY_VIEW_M: f32 = 25.0; // new: DECISIONS 2026-11-28
/// Stadium night spot: this far out from the north gate, on the avenue.
pub const STADIUM_NIGHT_VIEW_M: f32 = 12.0; // new: DECISIONS 2026-11-28
/// Pitch spot: this far from the pitch centre, facing the relief camp.
pub const PITCH_VIEW_M: f32 = 15.0; // new: DECISIONS 2026-11-28

/// The hour an R45 spot starts at: noon for the day spots, 23:00 for the night spot.
/// None for every other spot (those keep the current hour).
pub fn spot_hour(spot: MetroSpot) -> Option<f32> {
    match spot {
        MetroSpot::Park | MetroSpot::ParkPond | MetroSpot::Stadium | MetroSpot::StadiumIn => Some(12.0), // new: DECISIONS 2026-11-28
        MetroSpot::StadiumNight => Some(23.0), // new: DECISIONS 2026-11-28
        _ => None,
    }
}

/// Unit vector from `from` toward `to`, or `fallback` when they are the same point.
fn dir_between(from: Vec2, to: Vec2, fallback: Vec2) -> Vec2 {
    (to - from).normalize_or(fallback)
}

/// The R45 pose for `spot`, or None when the city has no park or stadium.
pub(super) fn r45_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    match spot {
        MetroSpot::Park | MetroSpot::ParkPond => park_pose(spot, metro),
        MetroSpot::Stadium | MetroSpot::StadiumNight | MetroSpot::StadiumIn => {
            let site = stadium_site(&metro.layout)?;
            Some(stadium_pose(spot, &site))
        }
        _ => None,
    }
}

fn park_pose(spot: MetroSpot, metro: &MetroWorld) -> Option<MetroPose> {
    let site = park_site(&metro.layout)?;
    let pond = park_pond_world(metro)?;
    let pond_r = default_park().pond.radius_m;
    if spot == MetroSpot::ParkPond {
        // Out from the pond edge on the park side, facing the water, eye level.
        let pos = pond + dir_between(pond, site.centre, Vec2::NEG_Y) * (pond_r + POND_VIEW_OUT_M);
        return Some(MetroPose { pos, yaw: yaw_facing(pond - pos), top: None, y: None });
    }
    // Park centre, PARK_VIEW_M toward the far side from the pond, looking down at the water.
    let away = -dir_between(site.centre, pond, Vec2::Y);
    let pos = site.centre + away * PARK_VIEW_M;
    Some(MetroPose {
        pos,
        yaw: yaw_facing(pond - pos),
        top: Some(TopView { pitch: -PARK_PITCH_DEG.to_radians(), spring: PARK_SPRING_M }),
        y: None,
    })
}

fn stadium_pose(spot: MetroSpot, site: &StadiumSite) -> MetroPose {
    let gate = site.gates[0];
    if spot == MetroSpot::StadiumIn {
        // On the pitch, PITCH_VIEW_M from the centre, on the side away from the relief camp.
        let camp = relief_camp_local();
        let away = -dir_between(Vec2::ZERO, camp, Vec2::NEG_Y);
        let local = away * PITCH_VIEW_M;
        let pos = site.to_world(local.x, local.y);
        return MetroPose { pos, yaw: yaw_facing(site.to_world(camp.x, camp.y) - pos), top: None, y: None };
    }
    let out = dir_between(site.centre, gate, Vec2::NEG_Y);
    let dist = if spot == MetroSpot::StadiumNight { STADIUM_NIGHT_VIEW_M } else { STADIUM_DAY_VIEW_M };
    let pos = gate + out * dist;
    MetroPose { pos, yaw: yaw_facing(gate - pos), top: None, y: None }
}

/// Mean of the relief camp props in stadium-local metres (the camp's middle).
fn relief_camp_local() -> Vec2 {
    let camp = &default_stadium().relief_camp;
    if camp.is_empty() {
        return Vec2::ZERO;
    }
    let sum = camp.iter().fold(Vec2::ZERO, |a, e| a + Vec2::new(e.x, e.z));
    sum / camp.len() as f32
}
