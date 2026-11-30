//! Picture poses for the motor boat and the lake island (R50-04). Pure geometry: the land test
//! is passed in as a closure (positive on land, negative in water), so the tests can use a circle.
//! R50-06b replaces the island offset with `lake.island`.

use glam::Vec2;

use super::boat::BoatFlag;

// data: lake.json island.islandOffsetM (copied for now; R50-06b reads lake.island)
const ISLAND_OFFSET_M: Vec2 = Vec2::new(90.0, -40.0);
// new: DECISIONS 2026-11-30 (R50-04 picture spot: stand 4 m inland of the wreck waterline)
const MOTOR_STAND_INLAND_M: f32 = 4.0;
// new: DECISIONS 2026-11-30 (R50-04 picture spot: the wreck lies 1.5 m inland of the waterline)
const WRECK_SPOT_INLAND_M: f32 = 1.5;
// new: DECISIONS 2026-11-30 (R50-04 picture spot: the float spot is 6 m out from the wreck waterline)
const FLOAT_SPOT_OUT_M: f32 = 6.0;
// new: DECISIONS 2026-11-30 (R50-04 picture spot: 14 m from the island centre, dock 0 side)
const ISLAND_SPOT_FROM_CENTRE_M: f32 = 14.0;
// new: DECISIONS 2026-11-30 (R50-04 picture spot: 2 m inland on the side away from dock 0)
const ISLAND_WRECK_INLAND_M: f32 = 2.0;
// new: DECISIONS 2026-11-30 (R50-04 picture spot: the fishing wreck lies about 9 m out)
const FISHING_WRECK_OUT_M: f32 = 9.0;
// new: DECISIONS 2026-11-30 (R50-04 march step when finding the island waterline)
const MARCH_STEP_M: f32 = 0.25;
// new: DECISIONS 2026-11-30 (R50-04 march limit: the island is far smaller than this)
const MARCH_MAX_M: f32 = 200.0;
// new: DECISIONS 2026-11-30 (R50-04 march refinement: bisection steps, about 1 cm)
const BISECT_STEPS: u32 = 20;

/// A picture pose on the island: ground position and Godot yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IslandPose {
    pub xz: Vec2,
    pub yaw: f32,
}

/// The island's waterline point on one side, and the unit vector pointing inland from it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shore {
    waterline: Vec2,
    inland: Vec2,
}

/// Marches from `start` along `dir` until `dist` turns negative (land to water). Returns the
/// edge point, refined by bisection. None when `start` is not land, or no edge within the limit.
pub fn march_to_edge(start: Vec2, dir: Vec2, dist: &dyn Fn(Vec2) -> f32) -> Option<Vec2> {
    if dist(start) <= 0.0 {
        return None;
    }
    let dir = dir.normalize_or_zero();
    if dir == Vec2::ZERO {
        return None;
    }
    let mut land = start;
    let mut travelled = MARCH_STEP_M;
    while travelled <= MARCH_MAX_M {
        let probe = start + dir * travelled;
        if dist(probe) < 0.0 {
            return Some(bisect_edge(land, probe, dist));
        }
        land = probe;
        travelled += MARCH_STEP_M;
    }
    None
}

/// Narrows the land point `land` and the water point `water` down to the edge between them.
fn bisect_edge(mut land: Vec2, mut water: Vec2, dist: &dyn Fn(Vec2) -> f32) -> Vec2 {
    for _ in 0..BISECT_STEPS {
        let mid = (land + water) * 0.5;
        if dist(mid) >= 0.0 {
            land = mid;
        } else {
            water = mid;
        }
    }
    (land + water) * 0.5
}

/// The shore on the side of `centre` that faces `dir`. None when there is no land at `centre`.
fn shore_towards(centre: Vec2, dir: Vec2, dist: &dyn Fn(Vec2) -> f32) -> Option<Shore> {
    let waterline = march_to_edge(centre, dir, dist)?;
    Some(Shore {
        waterline,
        inland: -dir.normalize_or_zero(),
    })
}

/// True when the island's land is not found at its offset (the island is not merged yet).
pub fn island_missing(centre: Vec2, dist: &dyn Fn(Vec2) -> f32) -> bool {
    dist(centre) <= 0.0
}

/// The island offset point for this lake: `lake_center + ISLAND_OFFSET_M`.
pub fn island_centre(lake_center: Vec2) -> Vec2 {
    lake_center + ISLAND_OFFSET_M
}

/// Yaw that faces from `from` towards `to` (Godot convention, see `yaw_facing`).
fn facing(from: Vec2, to: Vec2) -> f32 {
    crate::app::metro_flags::yaw_facing((to - from).normalize_or_zero())
}

/// Pose for an island flag. `centre` is the island centre, `dock0_end` the first dock's water end
/// (it sets the "dock 0 side"), `dist` is positive on land. None when the island is not land yet
/// or `flag` is not an island spot.
pub fn island_pose(
    flag: BoatFlag,
    centre: Vec2,
    dock0_end: Vec2,
    dist: &dyn Fn(Vec2) -> f32,
) -> Option<IslandPose> {
    if !flag.is_island_spot() || island_missing(centre, dist) {
        return None;
    }
    let toward = (dock0_end - centre).normalize_or_zero();
    match flag {
        BoatFlag::MotorWreck | BoatFlag::Motor | BoatFlag::MotorOut | BoatFlag::MotorTrip => {
            let shore = shore_towards(centre, toward, dist)?;
            let stand = shore.waterline + shore.inland * MOTOR_STAND_INLAND_M;
            let target = if flag == BoatFlag::MotorWreck {
                shore.waterline + shore.inland * WRECK_SPOT_INLAND_M
            } else {
                shore.waterline - shore.inland * FLOAT_SPOT_OUT_M
            };
            Some(IslandPose {
                xz: stand,
                yaw: facing(stand, target),
            })
        }
        BoatFlag::Island => Some(IslandPose {
            xz: centre + toward * ISLAND_SPOT_FROM_CENTRE_M,
            yaw: facing(centre + toward * ISLAND_SPOT_FROM_CENTRE_M, centre),
        }),
        BoatFlag::Wreck => {
            let away = shore_towards(centre, -toward, dist)?;
            let stand = away.waterline + away.inland * ISLAND_WRECK_INLAND_M;
            let target = away.waterline - away.inland * FISHING_WRECK_OUT_M;
            Some(IslandPose {
                xz: stand,
                yaw: facing(stand, target),
            })
        }
        _ => None,
    }
}
