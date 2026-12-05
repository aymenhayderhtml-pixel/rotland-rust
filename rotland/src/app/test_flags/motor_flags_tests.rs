//! Unit tests for the motor boat and island picture poses (R50-04). Uses a fake circular island.

use glam::Vec2;
use world::lake::Island;

use super::boat::BoatFlag;
use super::motor_flags::island_pose;

const CENTRE: Vec2 = Vec2::new(100.0, -50.0);
const RADIUS: f32 = 34.0;

/// A circular island with no edge noise: its waterline is exactly `RADIUS` from the centre.
fn fake_island() -> Island {
    Island {
        centre: CENTRE,
        ground_radius: RADIUS,
        beach_width: 8.0,
        shelf_width: 50.0,
        rise: 2.0,
        edge_noise: 0.0,
        edge_waves: 3.0,
        paint_blend: 4.0,
    }
}

/// Pose for `flag` with dock 0 lying `dock_rel` metres from the island centre.
fn pose(flag: BoatFlag, dock_rel: Vec2) -> (Vec2, f32) {
    let p = island_pose(flag, &fake_island(), CENTRE + dock_rel)
        .unwrap_or_else(|| panic!("{flag:?} has no pose"));
    (p.xz, p.yaw)
}

fn forward(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

const ISLAND_FLAGS: [BoatFlag; 6] = [
    BoatFlag::MotorWreck,
    BoatFlag::Motor,
    BoatFlag::MotorOut,
    BoatFlag::Island,
    BoatFlag::Wreck,
    BoatFlag::MotorTrip,
];

#[test]
fn boat_flags_all_twelve_names_round_trip() {
    let list = "dock|rowing|shore|getout|wade|trip|motorwreck|motor|motorout|island|wreck|motortrip|river|riverrow";
    let names: Vec<&str> = list.split('|').collect();
    assert_eq!(names.len(), 14);
    for raw in names {
        let flag = BoatFlag::parse(raw).unwrap_or_else(|| panic!("{raw} does not parse"));
        assert_eq!(flag.key(), raw);
        assert_eq!(BoatFlag::parse(&raw.to_ascii_uppercase()), Some(flag), "{raw} upper");
    }
    assert_eq!(BoatFlag::parse("motorboat"), None);
    assert_eq!(BoatFlag::parse(""), None);
}

#[test]
fn boat_flags_landing_spot_is_the_circle_edge_in_8_directions() {
    let island = fake_island();
    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::FRAC_PI_4;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let edge = island.landing_spot(CENTRE + dir);
        let err = (edge.distance(CENTRE) - RADIUS).abs();
        assert!(err < 0.1, "direction {i}: edge {err:.3} m off");
    }
}

#[test]
fn boat_flags_non_island_flags_have_no_island_pose() {
    for flag in [BoatFlag::Dock, BoatFlag::Rowing, BoatFlag::Shore, BoatFlag::Trip] {
        assert!(island_pose(flag, &fake_island(), CENTRE + Vec2::Y).is_none(), "{flag:?}");
    }
}

#[test]
fn boat_flags_island_spots_are_on_land_at_the_stated_distance() {
    let island = fake_island();
    for dock_rel in [Vec2::new(0.0, 120.0), Vec2::new(-70.0, 80.0)] {
        for flag in ISLAND_FLAGS {
            let (xz, _) = pose(flag, dock_rel);
            assert!(island.shore_distance(xz) > 0.0, "{flag:?} at {xz:?} is not on land");
            let from_centre = xz.distance(CENTRE);
            // The wreck's picture stand is 3 m along the beach: the radius is then the hypotenuse
            let want = match flag {
                BoatFlag::Island => 14.0,
                BoatFlag::Wreck => RADIUS - 2.0,
                BoatFlag::MotorWreck => ((RADIUS - 4.0).powi(2) + 3.0 * 3.0).sqrt(),
                _ => RADIUS - 4.0,
            };
            assert!(
                (from_centre - want).abs() < 0.05,
                "{flag:?}: {from_centre:.2} m from centre, want {want}"
            );
        }
    }
}

#[test]
fn boat_flags_island_spots_face_their_target() {
    let dock_rel = Vec2::new(0.0, 120.0);
    let toward = dock_rel.normalize();
    let cases = [
        (BoatFlag::MotorWreck, CENTRE + toward * (RADIUS - 1.5)),
        (BoatFlag::Motor, CENTRE + toward * (RADIUS + 6.0)),
        (BoatFlag::MotorOut, CENTRE + toward * (RADIUS + 6.0)),
        (BoatFlag::MotorTrip, CENTRE + toward * (RADIUS + 6.0)),
        (BoatFlag::Island, CENTRE),
        (BoatFlag::Wreck, CENTRE - toward * (RADIUS + 9.0)),
    ];
    for (flag, target) in cases {
        let (xz, yaw) = pose(flag, dock_rel);
        let want = (target - xz).normalize();
        assert!(forward(yaw).dot(want) > 0.99, "{flag:?} does not face its target");
    }
}

#[test]
fn boat_flags_island_spots_follow_dock_side() {
    // The wreck spot is on the dock 0 side: a dock to the north puts it north of the centre.
    let (north, _) = pose(BoatFlag::MotorWreck, Vec2::new(0.0, 120.0));
    let (south, _) = pose(BoatFlag::MotorWreck, Vec2::new(0.0, -120.0));
    assert!(north.y > CENTRE.y && south.y < CENTRE.y, "{north:?} {south:?}");
}
