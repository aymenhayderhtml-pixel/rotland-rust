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
    // The real lake has no island land yet, so the new spots use the dock pose.
    let lake = test_lake();
    let (xz, y) = pose_xz(&lake, BoatFlag::MotorWreck);
    assert_eq!(y, lake.docks[0].deck_y);
    assert!(game::swimming::is_on_dock(&lake, xz), "fallback pose {xz:?} is off the dock");
}
