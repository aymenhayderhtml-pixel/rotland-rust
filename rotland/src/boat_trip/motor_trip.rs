//! `--boat=motortrip` (R50-06b2): the motor boat drives from the island float spot to dock 0's end on
//! its own, through the normal motor rules (fuel, inertia, bumps). It brakes, stops and gets out.
//! The steering only writes the keys the player would press, so no teleporting.

use game::boats::{Boat, MotorConfig};
use glam::Vec2;
use world::LakeLayout;

use crate::boat_ride::{RiderInput, EXIT_MAX_SPEED_MPS};
use crate::boat_world::BoatWorld;

/// The point the trip drives to: this far out from dock 0's end, on the lake side. The boat then
/// stops clear of the dock and of the rowing boat moored beside the end.
// new: DECISIONS 2026-11-30 (R50-06b2: stop 4 m out from the dock end, so the hull does not touch the dock)
const APPROACH_M: f32 = 4.0;
/// Within this distance of the target the trip counts as arrived and the boat brakes to a stop.
// new: DECISIONS 2026-11-30 (R50-06b2: arrived inside 3 m, the get-out range is 3 m)
const ARRIVED_WITHIN_M: f32 = 3.0;
/// Heading error (rad) under which the boat pulls hard instead of easing off.
// new: DECISIONS 2026-11-30 (R50-06b2: same steering as the rowing trip)
const PULL_HEADING_RAD: f32 = 0.6;
/// Turn gain: full turn at this heading error (rad).
// new: DECISIONS 2026-11-30 (R50-06b2: same steering as the rowing trip)
const TURN_GAIN_PER_RAD: f32 = 2.0;
/// Throttle while the heading is off: slow, so the turn comes first.
// new: DECISIONS 2026-11-30 (R50-06b2: slow while turning onto the course)
const TURN_THROTTLE: f32 = 0.2;

/// The point the motor trip drives to: out from dock 0's end, towards the lake centre.
pub fn motor_trip_target(lake: &LakeLayout) -> Option<Vec2> {
    let end = lake.docks.first()?.end;
    let inward = (lake.center - end).try_normalize()?;
    Some(end + inward * APPROACH_M)
}

/// Wraps an angle to (-PI, PI].
fn wrap_angle(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let r = (a + std::f32::consts::PI).rem_euclid(t) - std::f32::consts::PI;
    if r <= -std::f32::consts::PI { r + t } else { r }
}

/// The keys the trip presses this frame, for the boat at `boat` heading for `target`. Throttle
/// (`move_y`, W is negative) and steering (`move_x`) are the same signs as the player's keys.
pub fn motor_trip_input(input: &RiderInput, boat: &Boat, target: Vec2, cfg: &MotorConfig) -> RiderInput {
    let dist = boat.pos.distance(target);
    let speed = boat.speed.abs();
    if dist <= ARRIVED_WITHIN_M {
        // Stopped: the rower climbs out. Still moving: brake (reverse throttle) until it is slow.
        let stopped = speed <= EXIT_MAX_SPEED_MPS;
        return RiderInput {
            move_x: 0.0,
            move_y: if stopped { 0.0 } else { 1.0 },
            busy: false,
            interact: stopped,
            ..*input
        };
    }
    let d = target - boat.pos;
    // Forward is (-sin yaw, -cos yaw), so the yaw that faces `d` is atan2(-d.x, -d.y).
    let want = (-d.x).atan2(-d.y);
    let err = wrap_angle(want - boat.yaw);
    let turn = (err * TURN_GAIN_PER_RAD).clamp(-1.0, 1.0);
    let cruise = if err.abs() < PULL_HEADING_RAD { 1.0 } else { TURN_THROTTLE };
    // Brake when the distance left is about the distance the boat needs to stop
    let brake_room = speed * speed / (2.0 * cfg.brake_mps2.max(0.1)) + ARRIVED_WITHIN_M;
    let row = if dist <= brake_room { -1.0 } else { cruise };
    RiderInput {
        move_x: turn,
        move_y: -row,
        busy: false,
        interact: false,
        ..*input
    }
}

/// The keys the trip presses for the motor boat in `bw`. None when there is no motor boat or target.
pub fn trip_keys(input: &RiderInput, bw: &BoatWorld, lake: &LakeLayout) -> Option<RiderInput> {
    let boat = bw.motor_boat()?;
    let target = motor_trip_target(lake)?;
    Some(motor_trip_input(input, boat, target, bw.motor_cfg()))
}

#[cfg(test)]
#[path = "route_tests.rs"]
mod route_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> RiderInput {
        RiderInput { dt: 1.0 / 30.0, move_x: 0.0, move_y: 0.0, busy: false, two_handed: false, interact: false }
    }

    #[test]
    fn motor_ride_trip_target_is_out_from_the_dock_end_towards_the_lake() {
        let lake = test_layout();
        let end = lake.docks[0].end;
        let t = motor_trip_target(&lake).expect("dock 0");
        assert!((t.distance(end) - APPROACH_M).abs() < 1e-3);
        assert!(t.distance(lake.center) < end.distance(lake.center));
    }

    #[test]
    fn motor_ride_trip_drives_forward_when_pointed_at_the_target() {
        let cfg = MotorConfig::default();
        // Yaw 0 faces -Z; a target straight ahead (-Z) needs full throttle and no turn
        let boat = Boat { id: "motor".into(), pos: Vec2::ZERO, yaw: 0.0, speed: 0.0 };
        let i = motor_trip_input(&input(), &boat, Vec2::new(0.0, -50.0), &cfg);
        assert_eq!(i.move_y, -1.0, "W pressed (forward)");
        assert!(i.move_x.abs() < 1e-5);
        assert!(!i.interact);
    }

    #[test]
    fn motor_ride_trip_brakes_before_the_target_and_gets_out_when_stopped() {
        let cfg = MotorConfig::default();
        let target = Vec2::new(0.0, -20.0);
        let fast = Boat { id: "motor".into(), pos: Vec2::new(0.0, -8.0), yaw: 0.0, speed: 7.5 };
        let i = motor_trip_input(&input(), &fast, target, &cfg);
        assert_eq!(i.move_y, 1.0, "S pressed: brake while 12 m out at 7.5 m/s");
        let arrived_moving = Boat { id: "motor".into(), pos: Vec2::new(0.0, -19.0), yaw: 0.0, speed: 1.0 };
        let i = motor_trip_input(&input(), &arrived_moving, target, &cfg);
        assert!(!i.interact && i.move_y == 1.0, "still moving: keep braking");
        let stopped = Boat { id: "motor".into(), pos: Vec2::new(0.0, -19.0), yaw: 0.0, speed: 0.0 };
        assert!(motor_trip_input(&input(), &stopped, target, &cfg).interact, "stopped: get out");
    }

    fn test_layout() -> LakeLayout {
        let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap();
        wgen.lake().unwrap().clone()
    }
}
