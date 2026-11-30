//! Unit tests for the `--boat=<spot>` picture poses (R49-01).

use glam::Vec2;
use paths::repo_path;
use world::{LakeLayout, LakeZone, WorldGenerator};

use super::boat::{boat_flag_pose, BoatFlag};

fn test_lake() -> LakeLayout {
    let wgen = WorldGenerator::from_data_dir(42, repo_path("data"))
        .expect("WorldGenerator::from_data_dir");
    wgen.lake().cloned().expect("seed 42 world has a lake")
}

fn flat_ground(_x: f32, _z: f32) -> f32 {
    0.0
}

/// The direction a Godot yaw faces (inverse of `yaw_facing`).
fn forward_of(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

fn pose_xz(lake: &LakeLayout, flag: BoatFlag) -> (Vec2, f32) {
    let pose = boat_flag_pose(lake, flag, &flat_ground).expect("pose");
    (Vec2::new(pose.pos.x, pose.pos.z), pose.pos.y)
}

#[test]
fn boat_flags_parse_accepts_five_names_any_case() {
    for (raw, flag) in [
        ("dock", BoatFlag::Dock),
        ("rowing", BoatFlag::Rowing),
        ("shore", BoatFlag::Shore),
        ("getout", BoatFlag::GetOut),
        ("wade", BoatFlag::Wade),
    ] {
        assert_eq!(BoatFlag::parse(raw), Some(flag), "{raw}");
        assert_eq!(BoatFlag::parse(&raw.to_ascii_uppercase()), Some(flag), "{raw} upper");
        assert_eq!(flag.key(), raw);
    }
}

#[test]
fn boat_flags_parse_rejects_empty_and_unknown() {
    assert_eq!(BoatFlag::parse(""), None);
    assert_eq!(BoatFlag::parse("boat"), None);
    assert_eq!(BoatFlag::parse("docks"), None);
}

#[test]
fn boat_flags_dock_is_on_deck_at_deck_height() {
    let lake = test_lake();
    let (xz, y) = pose_xz(&lake, BoatFlag::Dock);
    assert_eq!(y, lake.docks[0].deck_y);
    assert!(game::swimming::is_on_dock(&lake, xz), "dock pose {xz:?} is off the dock");
}

#[test]
fn boat_flags_getout_is_on_dock_near_the_water_end() {
    let lake = test_lake();
    let (xz, y) = pose_xz(&lake, BoatFlag::GetOut);
    assert_eq!(y, lake.docks[0].deck_y);
    assert!(game::swimming::is_on_dock(&lake, xz), "getout pose {xz:?} is off the dock");
    assert!(xz.distance(lake.docks[0].end) < 2.5, "getout should be near the water end");
    // R49-10: from this dock edge spot the boat beside the dock is in get-in reach (E prompt)
    let cfg = game::boats::BoatConfig::default();
    let boat = game::boats::dock_spots(&lake, &cfg).remove(0);
    let reach = game::boats::distance_to_hull(&boat, xz, &cfg);
    assert!(reach <= cfg.get_in_range_m, "getout pose {reach:.2} m from the boat hull");
}

#[test]
fn boat_flags_rowing_is_on_the_water_at_lake_level() {
    let lake = test_lake();
    let (xz, y) = pose_xz(&lake, BoatFlag::Rowing);
    assert_eq!(y, lake.water_level);
    let zone = lake.zone_at(xz);
    assert!(matches!(zone, LakeZone::Deep | LakeZone::Shallow), "rowing zone {zone:?}");
}

#[test]
fn boat_flags_shore_is_dry_beach_3m_from_water() {
    let lake = test_lake();
    let (xz, _) = pose_xz(&lake, BoatFlag::Shore);
    // The spot is 3 m inland: that is inside the 14 m Beach band, not the Land band.
    assert_eq!(lake.zone_at(xz), LakeZone::Beach, "shore pose {xz:?}");
}

#[test]
fn boat_flags_wade_is_shallow_water() {
    let lake = test_lake();
    let (xz, _) = pose_xz(&lake, BoatFlag::Wade);
    assert_eq!(lake.zone_at(xz), LakeZone::Shallow, "wade pose {xz:?}");
}

#[test]
fn boat_flags_no_dock_gives_none() {
    let mut lake = test_lake();
    lake.docks.clear();
    for flag in [
        BoatFlag::Dock,
        BoatFlag::Rowing,
        BoatFlag::Shore,
        BoatFlag::GetOut,
        BoatFlag::Wade,
        BoatFlag::MotorWreck,
        BoatFlag::Island,
    ] {
        assert!(boat_flag_pose(&lake, flag, &flat_ground).is_none(), "{flag:?}");
    }
}

#[test]
fn boat_flags_island_spots_fall_back_to_dock_while_no_island() {
    // A lake without an island uses the dock pose for the new spots.
    let mut lake = test_lake();
    lake.island = None;
    let (xz, y) = pose_xz(&lake, BoatFlag::MotorWreck);
    assert_eq!(y, lake.docks[0].deck_y);
    assert!(game::swimming::is_on_dock(&lake, xz), "fallback pose {xz:?} is off the dock");
}

#[test]
fn boat_flags_real_island_spots_stand_on_the_beach_and_face_their_target() {
    let lake = test_lake();
    let island = lake.island.clone().expect("seed 42 lake has its island");
    let dock_end = lake.docks[0].end;
    let toward = (dock_end - island.centre).normalize();

    // The fishing wreck's stand spot, 2 m inland.
    let pose = boat_flag_pose(&lake, BoatFlag::Wreck, &flat_ground).expect("pose");
    let xz = Vec2::new(pose.pos.x, pose.pos.z);
    let on_beach = island.shore_distance(xz);
    assert!((on_beach - 2.0).abs() < 0.05, "Wreck is {on_beach:.3} m inland, want 2");
    let target = island.point_out(island.centre * 2.0 - dock_end, 9.0);
    let want = (target - xz).normalize();
    assert!(forward_of(pose.yaw).dot(want) > 0.99, "Wreck does not face its target");

    // The motor wreck's stand: 4 m inland from the wreck's line, moved 3 m along the beach (R50-06b1)
    // so the player does not hide the wreck. It faces the wreck.
    let pose = boat_flag_pose(&lake, BoatFlag::MotorWreck, &flat_ground).expect("pose");
    let xz = Vec2::new(pose.pos.x, pose.pos.z);
    let radial = (dock_end - island.centre).normalize();
    let along_beach = Vec2::new(radial.y, -radial.x);
    let stand = island.point_out(dock_end, -4.0) + along_beach * 3.0;
    assert!(xz.distance(stand) < 0.05, "MotorWreck stand {xz:?}, want {stand:?}");
    let on_beach = island.shore_distance(xz);
    assert!(on_beach > 1.0 && on_beach < 6.0, "MotorWreck is {on_beach:.3} m inland, want about 4");
    let target = island.point_out(dock_end, -1.5);
    let want = (target - xz).normalize();
    assert!(forward_of(pose.yaw).dot(want) > 0.99, "MotorWreck does not face its target");

    // The island spot stands 14 m from the centre, on the dock 0 side, facing the centre.
    let pose = boat_flag_pose(&lake, BoatFlag::Island, &flat_ground).expect("pose");
    let xz = Vec2::new(pose.pos.x, pose.pos.z);
    assert!((xz.distance(island.centre) - 14.0).abs() < 0.05, "island spot {:.3} m from centre", xz.distance(island.centre));
    assert!((xz - island.centre).normalize().dot(toward) > 0.99, "island spot is not on the dock 0 side");
    let want = (island.centre - xz).normalize();
    assert!(forward_of(pose.yaw).dot(want) > 0.99, "island spot does not face the centre");
}
