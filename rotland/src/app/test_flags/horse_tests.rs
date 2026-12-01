//! Unit tests for `--horse=` flags, plains anchor finder, and F1 horse buttons (R51-04).

use engine::EngineArgs;
use glam::Vec2;
use paths::repo_path;
use world::{BiomeId, WorldGenerator};

use crate::dev_panel::horse_spots::HORSE_BUTTONS;

use super::TestFlags;
use super::horse::{
    HORSE_FLAG_NAMES, HorseFlag, find_plains_anchor, herd_anchor, horse_flag_pose,
    is_clear_plains_point,
};

fn make_args(raw: &[&str]) -> EngineArgs {
    EngineArgs::parse(raw.iter().map(|s| (*s).to_string()).collect())
}

fn world_with_seed(seed: i32) -> WorldGenerator {
    WorldGenerator::from_data_dir(seed, repo_path("data")).expect("WorldGenerator::from_data_dir")
}

#[test]
fn horse_flag_names_round_trip_and_unknown_returns_none() {
    let names: Vec<&str> = HORSE_FLAG_NAMES.split('|').collect();
    assert_eq!(names.len(), 10);
    for name in names {
        let parsed = HorseFlag::parse(name).unwrap_or_else(|| panic!("parse {name}"));
        assert_eq!(parsed.key(), name);
        let upper = HorseFlag::parse(&format!("  {}  ", name.to_ascii_uppercase()));
        assert_eq!(upper, Some(parsed));
    }
    assert_eq!(HorseFlag::parse(""), None);
    assert_eq!(HorseFlag::parse("horse"), None);
    assert_eq!(HorseFlag::parse("ride"), None);
}

#[test]
fn horse_flag_cli_parses_and_rejects_unknown() {
    let ok = TestFlags::from_args(&make_args(&["rotland", "--horse=Tame"]));
    assert_eq!(ok.horse, Some(HorseFlag::Tame));

    let bad = TestFlags::from_args(&make_args(&["rotland", "--horse=bogus"]));
    assert_eq!(bad.horse, None);
}

#[test]
fn horse_flag_find_plains_anchor_succeeds_on_seeds_42_and_7() {
    for seed in [42, 7] {
        let wgen = world_with_seed(seed);
        let anchor = find_plains_anchor(&wgen)
            .unwrap_or_else(|| panic!("seed {seed}: find_plains_anchor returned None"));
        assert_eq!(wgen.biome(anchor.x, anchor.y), BiomeId::Plains);
        assert!(wgen.rivers().water_at(anchor.x, anchor.y).is_none());
        if let Some(lake) = wgen.lake() {
            assert!(lake.shore_distance(anchor) > 12.0);
        }
        assert!(!wgen.indoors(anchor.x, anchor.y));
        if let Some((road_dist, _)) = wgen.roads().distance_to_road(anchor) {
            assert!(road_dist > 16.0, "seed {seed}: road_dist={road_dist}");
        }
        assert!(is_clear_plains_point(&wgen, anchor));
    }
}

#[test]
fn horse_flag_all_poses_stand_on_plains_and_face_anchor() {
    let wgen = world_with_seed(42);
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let expected = [
        (HorseFlag::Herd, 25.0),
        (HorseFlag::Coats, 14.0),
        (HorseFlag::Clips, 14.0),
        (HorseFlag::Approach, 10.0),
        (HorseFlag::Tame, 10.0),
        (HorseFlag::Feed, 2.0),
        (HorseFlag::Follow, 2.0),
        (HorseFlag::Stay, 2.0),
    ];
    for (flag, want_dist) in expected {
        let pose = horse_flag_pose(&wgen, flag, &ground)
            .unwrap_or_else(|| panic!("{flag:?}: horse_flag_pose returned None"));
        let stand_xz = Vec2::new(pose.pos.x, pose.pos.z);
        assert_eq!(wgen.biome(stand_xz.x, stand_xz.y), BiomeId::Plains);
        assert!(is_clear_plains_point(&wgen, stand_xz));

        let dist = stand_xz.distance(pose.anchor_xz);
        assert!(
            (dist - want_dist).abs() < 1e-3,
            "{flag:?}: dist={dist}, want {want_dist}"
        );

        let forward = game::yaw_forward(pose.yaw);
        let forward_xz = Vec2::new(forward.x, forward.z).normalize();
        let to_anchor = (pose.anchor_xz - stand_xz).normalize();
        let dot = forward_xz.dot(to_anchor);
        assert!(dot > 0.99, "{flag:?}: dot={dot}");
    }
}

#[test]
fn horse_flag_dev_buttons_unique_and_parse() {
    assert_eq!(HORSE_BUTTONS, &[("Wild herd", "herd")]);
    for (i, (label, key)) in HORSE_BUTTONS.iter().enumerate() {
        assert!(
            HorseFlag::parse(key).is_some(),
            "{label} -> {key} is not a HorseFlag"
        );
        assert!(
            HORSE_BUTTONS[i + 1..].iter().all(|(other, _)| label != other),
            "duplicate button label {label}"
        );
    }
}

/// `--horse=herd` and the F1 button stand at a REAL herd: `herd_spots_near` lists one at the anchor.
#[test]
fn horse_world_herd_flag_points_at_a_real_herd_on_seeds_42_and_7() {
    let place = world::HerdPlaceConfig::from_repo().expect("data/horse_herds.json loads");
    for seed in [42, 7] {
        let wgen = world_with_seed(seed);
        let camp = wgen
            .settlements()
            .first()
            .map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));
        let anchor = herd_anchor(&wgen, camp).unwrap_or_else(|| panic!("seed {seed}: no herd found"));
        let spots = world::herd_spots_near(&wgen, anchor, 40.0, &place);
        assert!(
            spots
                .iter()
                .any(|s| Vec2::new(s.center.x, s.center.z).distance(anchor) < 1e-3),
            "seed {seed}: no herd_spots_near entry at the herd anchor {anchor}"
        );
        assert_eq!(wgen.biome(anchor.x, anchor.y), BiomeId::Plains);
        let ground = |x: f32, z: f32| wgen.height(x, z);
        let pose = horse_flag_pose(&wgen, HorseFlag::Herd, &ground).expect("herd pose");
        assert_eq!(pose.anchor_xz, herd_anchor(&wgen, camp).expect("herd anchor"));
    }
}
