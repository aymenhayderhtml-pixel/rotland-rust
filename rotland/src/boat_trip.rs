//! The `--boat=trip` test route: row from the first dock across the lake to the far shore (R49-06b).
//! Stateless steering, so the whole route can be driven by the same steps in a headless test.

use game::boats::{Boat, BoatControls};
use glam::Vec2;
use world::LakeLayout;

/// Distance to the target (m) at which the trip counts as arrived at the far shore.
// new: DECISIONS 2026-11-29 (trip test: the boat beaches about 16 m from the shore, so 25 m counts)
const ARRIVED_WITHIN_M: f32 = 25.0;
/// Heading error (rad) under which the rower pulls hard instead of easing off.
// new: DECISIONS 2026-11-29 (trip test steering: pull only when roughly pointed at the shore)
const PULL_HEADING_RAD: f32 = 0.6;
/// Turn gain: full turn at this heading error (rad).
// new: DECISIONS 2026-11-29 (trip test steering gain)
const TURN_GAIN_PER_RAD: f32 = 2.0;

/// The far shore sample nearest the point opposite the first dock's end, through the lake centre.
pub fn trip_target(lake: &LakeLayout) -> Option<Vec2> {
    let dock = lake.docks.first()?;
    let across = lake.center * 2.0 - dock.end;
    lake.shore
        .iter()
        .copied()
        .min_by(|a, b| a.distance(across).total_cmp(&b.distance(across)))
}

/// Wraps an angle to (-PI, PI].
fn wrap_angle(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let r = (a + std::f32::consts::PI).rem_euclid(t) - std::f32::consts::PI;
    if r <= -std::f32::consts::PI { r + t } else { r }
}

/// Rowing input that points the boat at `target`.
pub fn trip_controls(boat: &Boat, target: Vec2) -> BoatControls {
    let d = target - boat.pos;
    // Forward is (-sin yaw, -cos yaw), so the yaw that faces `d` is atan2(-d.x, -d.y).
    let want = (-d.x).atan2(-d.y);
    let err = wrap_angle(want - boat.yaw);
    BoatControls {
        row: if err.abs() < PULL_HEADING_RAD { 1.0 } else { 0.2 },
        turn: (err * TURN_GAIN_PER_RAD).clamp(-1.0, 1.0),
    }
}

/// True once the boat is near the far shore.
pub fn trip_arrived(boat: &Boat, target: Vec2) -> bool {
    boat.pos.distance(target) <= ARRIVED_WITHIN_M
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::boats::{BoatConfig, GetOutSpot, dock_spots, get_out_spot, step};
    use paths::repo_path;
    use world::LakeConfig;

    fn lake() -> LakeLayout {
        let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
        LakeLayout::generate(
            42,
            Vec2::new(100.0, -50.0),
            Some(Vec2::new(1600.0, -50.0)),
            &cfg,
            |_| 15.0,
        )
    }

    #[test]
    fn boat_rider_trip_controls_turn_toward_target() {
        let b = Boat { id: "t".into(), pos: Vec2::ZERO, yaw: 0.0, speed: 0.0 };
        // Forward at yaw 0 is -Z, so +X is on the right: the turn toward it is negative.
        let c = trip_controls(&b, Vec2::new(10.0, 0.0));
        assert!(c.turn < 0.0, "turn {}", c.turn);
        assert!(c.row > 0.0, "still pulls while turning");
        let ahead = trip_controls(&b, Vec2::new(0.0, -10.0));
        assert!(ahead.turn.abs() < 1e-5 && ahead.row == 1.0);
    }

    #[test]
    fn boat_rider_trip_route_reaches_far_shore_and_gets_out() {
        let lake = lake();
        let cfg = BoatConfig::default();
        let target = trip_target(&lake).expect("lake has a far shore");
        let mut boat = dock_spots(&lake, &cfg).remove(0);
        let mut arrived = false;
        for _ in 0..(60 * 60 * 30) {
            let c = trip_controls(&boat, target);
            step(&mut boat, c, 1.0 / 30.0, &lake, &cfg);
            if trip_arrived(&boat, target) {
                arrived = true;
                break;
            }
        }
        assert!(arrived, "trip never reached the far shore (boat at {:?})", boat.pos);
        // Stop, then get out: the spot must be dry land or shallow water, never a dock.
        boat.speed = 0.0;
        let spot = get_out_spot(&boat, &lake, &cfg);
        assert!(!matches!(spot, GetOutSpot::Dock(_)), "far shore should not be a dock: {spot:?}");
    }
}
