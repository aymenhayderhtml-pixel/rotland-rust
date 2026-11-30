//! Picture poses for the motor boat and the lake island (R50-04). Pure geometry on the lake's
//! `Island` (its waterline comes from `landing_spot` and `point_out`).

use glam::Vec2;
use world::lake::Island;

use super::boat::BoatFlag;

// new: DECISIONS 2026-11-30 (R50-04 picture spot: stand 4 m inland of the wreck waterline)
const MOTOR_STAND_INLAND_M: f32 = 4.0;
// new: DECISIONS 2026-11-30 (R50-06b1 picture spot: 3 m along the beach from the wreck's line, so the player does not hide it)
const MOTOR_WRECK_STAND_SIDE_M: f32 = 3.0;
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

/// A picture pose on the island: ground position and Godot yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IslandPose {
    pub xz: Vec2,
    pub yaw: f32,
}

/// Yaw that faces from `from` towards `to` (Godot convention, see `yaw_facing`).
fn facing(from: Vec2, to: Vec2) -> f32 {
    crate::app::metro_flags::yaw_facing((to - from).normalize_or_zero())
}

/// Pose for an island flag. `dock0_end` is the first dock's water end: it sets the "dock 0 side"
/// (the wreck and the motor boat face that way). None for flags that are not island spots.
pub fn island_pose(flag: BoatFlag, island: &Island, dock0_end: Vec2) -> Option<IslandPose> {
    if !flag.is_island_spot() {
        return None;
    }
    // Points on the dock 0 side, and on the far side (the opposite direction from the centre).
    let towards_dock = dock0_end;
    let away_from_dock = island.centre * 2.0 - dock0_end;
    let pose = match flag {
        BoatFlag::MotorWreck | BoatFlag::Motor | BoatFlag::MotorOut | BoatFlag::MotorTrip => {
            let mut stand = island.point_out(towards_dock, -MOTOR_STAND_INLAND_M);
            if flag == BoatFlag::MotorWreck {
                // Off to the side, so the player does not hide the wreck in the picture (R50-06b1)
                let radial = (towards_dock - island.centre).normalize_or_zero();
                stand += Vec2::new(radial.y, -radial.x) * MOTOR_WRECK_STAND_SIDE_M;
            }
            let target = if flag == BoatFlag::MotorWreck {
                island.point_out(towards_dock, -WRECK_SPOT_INLAND_M)
            } else {
                island.point_out(towards_dock, FLOAT_SPOT_OUT_M)
            };
            IslandPose { xz: stand, yaw: facing(stand, target) }
        }
        BoatFlag::Island => {
            let dir = (towards_dock - island.centre).normalize_or_zero();
            let stand = island.centre + dir * ISLAND_SPOT_FROM_CENTRE_M;
            IslandPose { xz: stand, yaw: facing(stand, island.centre) }
        }
        BoatFlag::Wreck => {
            let stand = island.point_out(away_from_dock, -ISLAND_WRECK_INLAND_M);
            let target = island.point_out(away_from_dock, FISHING_WRECK_OUT_M);
            IslandPose { xz: stand, yaw: facing(stand, target) }
        }
        _ => return None,
    };
    Some(pose)
}
