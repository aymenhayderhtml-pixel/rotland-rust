//! Unit tests for `--hit-feel=fight|gun|horde20` flag parsing (R55-01).

use engine::EngineArgs;
use glam::Vec2;
use paths::repo_path;
use world::{BiomeId, SettlementGround, WorldGenerator};

use super::hit_feel::hit_feel_plains_pose;
use super::horse::is_clear_plains_point;
use super::{HitFeelFlag, TestFlags, HIT_FEEL_FLAG_NAMES};

fn make_args(raw: &[&str]) -> EngineArgs {
    EngineArgs::parse(raw.iter().map(|s| (*s).to_string()).collect())
}

#[test]
fn hit_feel_flag_round_trip_and_unknown() {
    let names: Vec<&str> = HIT_FEEL_FLAG_NAMES.split('|').collect();
    assert_eq!(names, ["fight", "gun", "horde20"]);
    for (raw, want) in [
        ("fight", HitFeelFlag::Fight),
        ("gun", HitFeelFlag::Gun),
        ("horde20", HitFeelFlag::Horde20),
    ] {
        assert_eq!(HitFeelFlag::parse(raw), Some(want));
        assert_eq!(HitFeelFlag::parse(&format!(" {} ", raw.to_ascii_uppercase())), Some(want));
        assert_eq!(want.key(), raw);
    }
    assert_eq!(HitFeelFlag::parse("bogus"), None);
    assert_eq!(HitFeelFlag::parse(""), None);
}

#[test]
fn hit_feel_flag_from_args_parses_and_ignores_bad() {
    let ok = TestFlags::from_args(&make_args(&["rotland", "--hit-feel=horde20"]));
    assert_eq!(ok.hit_feel, Some(HitFeelFlag::Horde20));

    let bad = TestFlags::from_args(&make_args(&["rotland", "--hit-feel=bad"]));
    assert_eq!(bad.hit_feel, None);

    let none = TestFlags::from_args(&make_args(&["rotland"]));
    assert_eq!(none.hit_feel, None);
}

#[test]
fn hit_feel_plains_pose_is_outside_camp_on_open_plains_seeds_42_and_7() {
    for seed in [42, 7] {
        let wgen =
            WorldGenerator::from_data_dir(seed, repo_path("data")).expect("WorldGenerator::from_data_dir");
        let (xz, yaw) =
            hit_feel_plains_pose(&wgen).unwrap_or_else(|| panic!("seed {seed}: no plains pose"));
        assert_eq!(wgen.biome(xz.x, xz.y), BiomeId::Plains, "seed {seed}");
        assert!(is_clear_plains_point(&wgen, xz), "seed {seed}: not clear plains");
        assert!(
            !SettlementGround::in_clear_zone(
                wgen.settlements(),
                xz.x,
                xz.y,
                20.0,
                wgen.config().clear_radius,
            ),
            "seed {seed}: inside camp clear zone"
        );
        let camp = wgen
            .settlements()
            .first()
            .map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));
        let dist = xz.distance(camp);
        assert!(dist >= 120.0, "seed {seed}: too close to camp ({dist:.1} m)");
        let forward = game::yaw_forward(yaw);
        let forward_xz = Vec2::new(forward.x, forward.z).normalize();
        let out = (xz - camp).normalize();
        assert!(forward_xz.dot(out) > 0.99, "seed {seed}: not facing outward");
    }
}
