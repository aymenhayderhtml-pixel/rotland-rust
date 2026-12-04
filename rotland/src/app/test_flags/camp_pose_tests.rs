//! Unit tests for `--camp-pose=<name>` spots, close-up targets, labels and level parsing (R57-01, R57-07).

use glam::Vec2;
use world::{CampLayoutConfigData, CampLevels};

use super::camp_pose::{
    camp_closeup_target, camp_closeup_xz, camp_pose_label, camp_pose_xz, closeup_pitch, CampPose,
    CAMP_CLOSEUP_EYE_M, CAMP_CLOSEUP_M,
};
use crate::camp::camp_upgrade_view::parse_camp_levels;

const WALL_RADIUS: f32 = 20.0;

const OUTSIDE_POSES: [CampPose; 6] = [
    CampPose::North,
    CampPose::East,
    CampPose::South,
    CampPose::West,
    CampPose::Inside,
    CampPose::Overview,
];

const CLOSEUP_POSES: [CampPose; 5] = [
    CampPose::Stall,
    CampPose::Stall2,
    CampPose::Gunsmith,
    CampPose::Floodlight,
    CampPose::Tower,
];

const MAX_LEVELS: CampLevels = CampLevels { walls: 3, guards: 3, workshop: 3, traders: 4, gunsmith: 3 };

/// The spot of an outside pose (panics only if a test passes a close-up pose by mistake).
fn outside(pose: CampPose, centre: Vec2, yaw: f32) -> (Vec2, f32) {
    camp_pose_xz(pose, centre, yaw, WALL_RADIUS).expect("outside pose")
}

#[test]
fn camp_pose_parse_accepts_any_case_and_rejects_others() {
    assert_eq!(CampPose::parse("north"), Some(CampPose::North));
    assert_eq!(CampPose::parse("EAST"), Some(CampPose::East));
    assert_eq!(CampPose::parse(" South "), Some(CampPose::South));
    assert_eq!(CampPose::parse("West"), Some(CampPose::West));
    assert_eq!(CampPose::parse("INSIDE"), Some(CampPose::Inside));
    assert_eq!(CampPose::parse("overview"), Some(CampPose::Overview));
    assert_eq!(CampPose::parse("Stall2"), Some(CampPose::Stall2));
    assert_eq!(CampPose::parse("floodlight"), Some(CampPose::Floodlight));
    assert_eq!(CampPose::parse("up"), None);
    assert_eq!(CampPose::parse(""), None);
}

#[test]
fn camp_pose_key_round_trips_through_parse() {
    for pose in OUTSIDE_POSES.into_iter().chain(CLOSEUP_POSES) {
        assert_eq!(CampPose::parse(pose.key()), Some(pose));
    }
}

#[test]
fn camp_pose_closeups_are_only_the_five_part_names() {
    for pose in CLOSEUP_POSES {
        assert!(pose.is_closeup(), "{}", pose.key());
    }
    for pose in OUTSIDE_POSES {
        assert!(!pose.is_closeup(), "{}", pose.key());
    }
}

#[test]
fn camp_pose_north_is_26m_on_minus_z_side() {
    let centre = Vec2::new(100.0, -100.0);
    let (spot, _) = outside(CampPose::North, centre, 0.0);
    assert!((spot.distance(centre) - 26.0).abs() < 0.01, "distance {}", spot.distance(centre));
    assert!(spot.y < centre.y, "north must be on the -Z side");
    assert!((spot.x - centre.x).abs() < 0.01);
}

#[test]
fn camp_pose_sides_are_ninety_degrees_apart() {
    let centre = Vec2::new(-30.0, 45.0);
    for yaw in [0.0_f32, 0.7, -2.1] {
        let offsets: Vec<Vec2> = [CampPose::North, CampPose::East, CampPose::South, CampPose::West]
            .into_iter()
            .map(|p| outside(p, centre, yaw).0 - centre)
            .collect();
        for i in 0..4 {
            let a = offsets[i];
            let b = offsets[(i + 1) % 4];
            assert!(a.normalize().dot(b.normalize()).abs() < 1e-4, "yaw {yaw}: sides {i} and next not 90 degrees");
        }
    }
}

#[test]
fn camp_pose_sides_follow_site_yaw() {
    let centre = Vec2::ZERO;
    let (north, _) = outside(CampPose::North, centre, 0.0);
    let (rotated, _) = outside(CampPose::North, centre, 1.0);
    assert!((north - rotated).length() > 1.0, "site yaw must rotate the sides");
    assert!((rotated.length() - 26.0).abs() < 0.01);
}

#[test]
fn camp_pose_inside_is_nearer_than_wall_and_overview_farther_than_26() {
    let centre = Vec2::new(5.0, 5.0);
    let (inside, _) = outside(CampPose::Inside, centre, 0.0);
    let (overview, _) = outside(CampPose::Overview, centre, 0.0);
    assert!(inside.distance(centre) < WALL_RADIUS);
    assert!((inside.distance(centre) - 8.0).abs() < 0.01);
    assert!(overview.distance(centre) > 26.0);
    assert!((overview.distance(centre) - 40.0).abs() < 0.01);
}

#[test]
fn camp_pose_every_spot_faces_the_camp_centre() {
    let centre = Vec2::new(12.0, -7.0);
    for pose in OUTSIDE_POSES {
        let (spot, yaw) = outside(pose, centre, 0.4);
        // Godot forward for a yaw is (-sin yaw, -cos yaw)
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let to_centre = (centre - spot).normalize();
        assert!(forward.dot(to_centre) > 0.999, "{} does not face the centre", pose.key());
    }
}

#[test]
fn camp_pose_closeup_has_no_fixed_outside_spot() {
    for pose in CLOSEUP_POSES {
        assert!(camp_pose_xz(pose, Vec2::ZERO, 0.0, WALL_RADIUS).is_none(), "{}", pose.key());
    }
}

#[test]
fn camp_fix_closeup_spots_stand_5_to_9_m_away_and_face_the_part() {
    let cfg = CampLayoutConfigData::load_default();
    let centre = Vec2::new(100.0, -40.0);
    for yaw in [0.0_f32, 0.9] {
        for pose in CLOSEUP_POSES {
            let (target, _aim) = camp_closeup_target(pose, centre, yaw, &cfg, MAX_LEVELS)
                .unwrap_or_else(|| panic!("{} has a target at max levels", pose.key()));
            let (spot, face) = camp_closeup_xz(target, centre, pose.closeup_from_outside());
            let dist = spot.distance(target);
            assert!((5.0..=9.0).contains(&dist), "{} at {dist} m", pose.key());
            assert!((dist - CAMP_CLOSEUP_M).abs() < 1e-3, "{} distance {dist}", pose.key());
            // Godot forward for a yaw is (-sin yaw, -cos yaw)
            let forward = Vec2::new(-face.sin(), -face.cos());
            let to_part = (target - spot).normalize();
            assert!(forward.dot(to_part) > 0.999, "{} does not face its part", pose.key());
        }
    }
}

#[test]
fn camp_fix_only_the_tower_spot_is_outside_the_wall() {
    let cfg = CampLayoutConfigData::load_default();
    let centre = Vec2::ZERO;
    // Ring half-size is the wall radius (20 m): inside spots stay within it, outside spots pass it.
    for pose in CLOSEUP_POSES {
        assert_eq!(pose.closeup_from_outside(), pose == CampPose::Tower, "{}", pose.key());
        let (target, _) = camp_closeup_target(pose, centre, 0.0, &cfg, MAX_LEVELS).expect("target");
        let (spot, _) = camp_closeup_xz(target, centre, pose.closeup_from_outside());
        let reach = spot.x.abs().max(spot.y.abs());
        if pose.closeup_from_outside() {
            assert!(reach > WALL_RADIUS, "{} spot {reach} is inside the wall", pose.key());
        } else {
            assert!(reach < WALL_RADIUS, "{} spot {reach} is outside the wall", pose.key());
        }
    }
}

#[test]
fn camp_fix_closeup_targets_follow_the_layout_data() {
    let cfg = CampLayoutConfigData::load_default();
    let centre = Vec2::ZERO;
    let (stall, _) = camp_closeup_target(CampPose::Stall, centre, 0.0, &cfg, MAX_LEVELS).expect("stall");
    assert!((stall - Vec2::new(cfg.trader_stall_offset[0], cfg.trader_stall_offset[1])).length() < 1e-4);
    let (stall2, _) = camp_closeup_target(CampPose::Stall2, centre, 0.0, &cfg, MAX_LEVELS).expect("stall2");
    assert!((stall2 - Vec2::new(cfg.second_stall_offset[0], cfg.second_stall_offset[1])).length() < 1e-4);
    let (bench, _) = camp_closeup_target(CampPose::Gunsmith, centre, 0.0, &cfg, MAX_LEVELS).expect("gunsmith");
    assert!((bench - Vec2::new(cfg.gunsmith_offset[0], cfg.gunsmith_offset[1])).length() < 1e-4);
    // Floodlight: the last floodlight corner (corner 2 at (17.5, 17.5)), aimed at the lamp height.
    let (lamp, lamp_y) = camp_closeup_target(CampPose::Floodlight, centre, 0.0, &cfg, MAX_LEVELS).expect("floodlight");
    assert!((lamp - Vec2::new(17.5, 17.5)).length() < 1e-4);
    assert!((lamp_y - cfg.floodlight_lens[1]).abs() < 1e-6);
}

#[test]
fn camp_fix_tower_closeup_aims_at_the_platform_for_its_guard_level() {
    let cfg = CampLayoutConfigData::load_default();
    let centre = Vec2::ZERO;
    // Level 1-2: the wood tower (corner 1 at (17.5, -17.5)) with its platform height plus a guard.
    let wood = CampLevels { guards: 2, ..MAX_LEVELS };
    let (xz, y) = camp_closeup_target(CampPose::Tower, centre, 0.0, &cfg, wood).expect("wood tower");
    assert!((xz - Vec2::new(17.5, -17.5)).length() < 1e-4);
    assert!((y - (cfg.tower_wood_platform_y + 0.9)).abs() < 1e-5, "wood aim {y}");
    // Level 3: the metal tower with its own platform height.
    let (_, y3) = camp_closeup_target(CampPose::Tower, centre, 0.0, &cfg, MAX_LEVELS).expect("metal tower");
    assert!((y3 - (cfg.tower_metal_platform_y + 0.9)).abs() < 1e-5, "metal aim {y3}");
    // No guard towers at guards level 0: no target.
    let none = CampLevels { guards: 0, ..MAX_LEVELS };
    assert!(camp_closeup_target(CampPose::Tower, centre, 0.0, &cfg, none).is_none());
}

#[test]
fn camp_fix_closeup_pitch_looks_up_at_a_higher_part() {
    // A lamp 5.36 m up, seen from 1.6 m, 7 m away: looks up. A bench at chest height: level or slightly down.
    let up = closeup_pitch(CAMP_CLOSEUP_EYE_M, 5.36, 7.0);
    assert!(up > 0.4 && up < 0.6, "lamp pitch {up}");
    let level = closeup_pitch(CAMP_CLOSEUP_EYE_M, 1.2, 7.0);
    assert!(level < 0.0 && level > -0.1, "chest pitch {level}");
}

#[test]
fn camp_pose_label_lists_all_five_levels() {
    let levels = CampLevels {
        walls: 1,
        guards: 2,
        workshop: 0,
        traders: 3,
        gunsmith: 0,
    };
    assert_eq!(camp_pose_label(CampPose::North, levels), "Camp pose north, levels W1 G2 K0 T3 S0");
    assert_eq!(camp_pose_label(CampPose::Tower, levels), "Camp pose tower, levels W1 G2 K0 T3 S0");
}

#[test]
fn camp_pose_max_levels_match_camp_config() {
    let max = parse_camp_levels("max").expect("max parses");
    assert_eq!(max, MAX_LEVELS);
}

#[test]
fn camp_pose_old_level_forms_still_parse() {
    assert_eq!(
        parse_camp_levels("1,2,0,3"),
        Some(CampLevels {
            walls: 1,
            guards: 2,
            workshop: 0,
            traders: 3,
            gunsmith: 0,
        })
    );
    assert_eq!(parse_camp_levels("1,2,0,3,1").map(|l| l.gunsmith), Some(1));
}
