//! Unit tests for `--horse=` flags, plains anchor finder, and F1 horse buttons (R51-04).

use engine::EngineArgs;
use glam::Vec2;
use paths::repo_path;
use world::{BiomeId, WorldGenerator};

use crate::dev_panel::horse_spots::HORSE_BUTTONS;

use super::{HorseWeapon, TestFlags};
use super::horse::{
    HORSE_FLAG_NAMES, HorseCam, HorseFlag, HorseGait, find_plains_anchor, herd_anchor,
    horse_flag_pose, is_clear_plains_point,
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
    assert_eq!(names.len(), 19);
    assert!(names.ends_with(&["danger", "hurt", "dead", "fight"]));
    for name in names {
        let parsed = HorseFlag::parse(name).unwrap_or_else(|| panic!("parse {name}"));
        assert_eq!(parsed.key(), name);
        let upper = HorseFlag::parse(&format!("  {}  ", name.to_ascii_uppercase()));
        assert_eq!(upper, Some(parsed));
    }
    assert_eq!(HorseFlag::parse(""), None);
    assert_eq!(HorseFlag::parse("horse"), None);
    assert_eq!(HorseFlag::parse("ridd"), None);
    assert_eq!(HorseFlag::parse("dangr"), None);
}

#[test]
fn danger_flag_parse_and_key() {
    assert_eq!(HorseFlag::parse("Danger"), Some(HorseFlag::Danger));
    assert_eq!(HorseFlag::parse("HURT"), Some(HorseFlag::Hurt));
    assert_eq!(HorseFlag::parse("dead"), Some(HorseFlag::Dead));
    assert_eq!(HorseFlag::parse("fight"), Some(HorseFlag::Fight));
    assert_eq!(HorseFlag::Danger.key(), "danger");
    assert_eq!(HorseFlag::Fight.key(), "fight");
}

#[test]
fn horse_weapon_parse() {
    assert_eq!(HorseWeapon::parse("bat"), Some(HorseWeapon::Bat));
    assert_eq!(HorseWeapon::parse("BAT"), Some(HorseWeapon::Bat));
    assert_eq!(HorseWeapon::parse("pistol"), Some(HorseWeapon::Pistol));
    assert_eq!(HorseWeapon::parse("knife"), Some(HorseWeapon::Knife));
    assert_eq!(HorseWeapon::parse("spear"), Some(HorseWeapon::Spear));
    assert_eq!(HorseWeapon::parse("axe"), None);
}

#[test]
fn horse_hp_and_weapon_cli_flags() {
    let out_of_range = TestFlags::from_args(&make_args(&["rotland", "--horse=hurt", "--horse-hp=150"]));
    assert_eq!(out_of_range.horse_hp, None);
    let ok = TestFlags::from_args(&make_args(&["rotland", "--horse=hurt", "--horse-hp=35"]));
    assert_eq!(ok.horse_hp, Some(35.0));
    let weapon = TestFlags::from_args(&make_args(&["rotland", "--horse=fight", "--horse-weapon=bat"]));
    assert_eq!(weapon.horse_weapon, Some(HorseWeapon::Bat));
    let bad_weapon = TestFlags::from_args(&make_args(&["rotland", "--horse=fight", "--horse-weapon=axe"]));
    assert_eq!(bad_weapon.horse_weapon, None);
    // Without --horse both are ignored (with a warning)
    let no_spot = TestFlags::from_args(&make_args(&["rotland", "--horse-hp=35", "--horse-weapon=bat"]));
    assert_eq!(no_spot.horse_hp, None);
    assert_eq!(no_spot.horse_weapon, None);
}

/// R53 danger, hurt, dead and fight spots stand on open plains (seeds 42 and 7), 14 m back for
/// danger and fight, 2 m for hurt and dead, facing the anchor. A town or water spot would fail.
#[test]
fn horse_r53_flag_poses_stand_on_plains_seeds_42_and_7() {
    let expected = [
        (HorseFlag::Danger, 14.0),
        (HorseFlag::Hurt, 2.0),
        (HorseFlag::Dead, 6.0), // R53-11: the body is 6 m off, not touching the player
        (HorseFlag::Fight, 14.0),
    ];
    for seed in [42, 7] {
        let wgen = world_with_seed(seed);
        let ground = |x: f32, z: f32| wgen.height(x, z);
        for (flag, want_dist) in expected {
            let pose = horse_flag_pose(&wgen, flag, &ground)
                .unwrap_or_else(|| panic!("seed {seed} {flag:?}: no pose"));
            let stand_xz = Vec2::new(pose.pos.x, pose.pos.z);
            assert_eq!(wgen.biome(stand_xz.x, stand_xz.y), BiomeId::Plains, "seed {seed} {flag:?}");
            assert!(is_clear_plains_point(&wgen, stand_xz), "seed {seed} {flag:?}: not clear");
            let dist = stand_xz.distance(pose.anchor_xz);
            assert!(
                (dist - want_dist).abs() < 1e-3,
                "seed {seed} {flag:?}: dist={dist}, want {want_dist}"
            );
            let forward = game::yaw_forward(pose.yaw);
            let forward_xz = Vec2::new(forward.x, forward.z).normalize();
            let to_anchor = (pose.anchor_xz - stand_xz).normalize();
            assert!(forward_xz.dot(to_anchor) > 0.99, "seed {seed} {flag:?}: not facing");
        }
    }
}

#[test]
fn horse_gait_parse_and_default() {
    assert_eq!(HorseGait::parse("gallop"), Some(HorseGait::Gallop));
    assert_eq!(HorseGait::parse("GALLOP"), Some(HorseGait::Gallop));
    assert_eq!(HorseGait::parse("idle"), Some(HorseGait::Idle));
    assert_eq!(HorseGait::parse("trot"), Some(HorseGait::Trot));
    assert_eq!(HorseGait::parse("run"), None);
    assert_eq!(HorseGait::default(), HorseGait::Walk);
}

#[test]
fn horse_cam_parse_and_default() {
    assert_eq!(HorseCam::parse("back"), Some(HorseCam::Back));
    assert_eq!(HorseCam::parse(" Front "), Some(HorseCam::Front));
    assert_eq!(HorseCam::parse("side"), Some(HorseCam::Side));
    assert_eq!(HorseCam::parse("top"), None);
    assert_eq!(HorseCam::default(), HorseCam::Side);
}

#[test]
fn horse_gait_and_cam_cli_flags() {
    let ok = TestFlags::from_args(&make_args(&[
        "rotland",
        "--horse=gaits",
        "--horse-gait=trot",
        "--horse-cam=front",
    ]));
    assert_eq!(ok.horse, Some(HorseFlag::Gaits));
    assert_eq!(ok.horse_gait, Some(HorseGait::Trot));
    assert_eq!(ok.horse_cam, Some(HorseCam::Front));

    let bad_gait = TestFlags::from_args(&make_args(&["rotland", "--horse=gaits", "--horse-gait=run"]));
    assert_eq!(bad_gait.horse_gait, None);

    // A camera side with no --horse spot is ignored (with a warning)
    let no_spot = TestFlags::from_args(&make_args(&["rotland", "--horse-cam=back"]));
    assert_eq!(no_spot.horse, None);
    assert_eq!(no_spot.horse_cam, None);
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
    assert_eq!(
        HORSE_BUTTONS,
        &[
            ("Wild herd", "herd"),
            ("Ride pose", "gaits"),
            ("Mount", "mount"),
            ("Solid", "solid"),
            ("Zombies at horse", "danger"),
            ("Badly hurt", "hurt"),
            ("Dead horse", "dead"),
            ("Fight from saddle", "fight"),
        ]
    );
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

/// R52 spots (ride, mount, gaits, solid, care) stand on open plains at their stated distance,
/// facing the anchor, on seeds 42 and 7. A town or water spot would fail `is_clear_plains_point`.
#[test]
fn horse_ride_flag_new_poses_stand_on_plains_seeds_42_and_7() {
    let expected = [
        (HorseFlag::Ride, 14.0),
        (HorseFlag::Mount, 2.0),
        (HorseFlag::Gaits, 14.0),
        (HorseFlag::Solid, 14.0),
        (HorseFlag::Care, 2.0),
    ];
    for seed in [42, 7] {
        let wgen = world_with_seed(seed);
        let ground = |x: f32, z: f32| wgen.height(x, z);
        for (flag, want_dist) in expected {
            let pose = horse_flag_pose(&wgen, flag, &ground)
                .unwrap_or_else(|| panic!("seed {seed} {flag:?}: no pose"));
            let stand_xz = Vec2::new(pose.pos.x, pose.pos.z);
            assert_eq!(wgen.biome(stand_xz.x, stand_xz.y), BiomeId::Plains, "seed {seed} {flag:?}");
            assert!(is_clear_plains_point(&wgen, stand_xz), "seed {seed} {flag:?}: not clear");
            assert!(is_clear_plains_point(&wgen, pose.anchor_xz), "seed {seed} {flag:?}: anchor");

            let dist = stand_xz.distance(pose.anchor_xz);
            assert!(
                (dist - want_dist).abs() < 1e-3,
                "seed {seed} {flag:?}: dist={dist}, want {want_dist}"
            );
            let forward = game::yaw_forward(pose.yaw);
            let forward_xz = Vec2::new(forward.x, forward.z).normalize();
            let to_anchor = (pose.anchor_xz - stand_xz).normalize();
            assert!(forward_xz.dot(to_anchor) > 0.99, "seed {seed} {flag:?}: not facing");
        }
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

/// R53-10: the danger, hurt, dead and fight pictures parse, and the fight picture holds the weapon asked for.
#[test]
fn danger_checks() {
    use super::apply::fight_weapon_id;
    assert_eq!(HorseFlag::parse("danger"), Some(HorseFlag::Danger));
    assert_eq!(HorseFlag::parse("hurt"), Some(HorseFlag::Hurt));
    assert_eq!(HorseFlag::parse("dead"), Some(HorseFlag::Dead));
    assert_eq!(HorseFlag::parse("fight"), Some(HorseFlag::Fight));
    assert_eq!(fight_weapon_id(None), "pistol");
    assert_eq!(fight_weapon_id(Some(HorseWeapon::Knife)), "knife");
    assert_eq!(fight_weapon_id(Some(HorseWeapon::Bat)), "bat");
    assert_eq!(fight_weapon_id(Some(HorseWeapon::Spear)), "spear");
    // The hurt picture: a 25 hp horse is badly hurt and fleeing from its first second (flee timer at 0)
    let cfg = game::horses::danger::DangerConfig::from_repo().expect("data/horse_danger.json");
    let mut health = game::horses::danger::HorseHealth::new(&cfg);
    let _ = health.take_hit(cfg.max_health - 25.0, false, &cfg);
    assert!(health.is_fleeing());
    assert_eq!(health.flee_s, 0.0);
}
