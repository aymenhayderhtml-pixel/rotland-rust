//! Unit tests for `--camp-pose=<side>` spots, labels and level parsing (R57-01).

use glam::Vec2;
use world::CampLevels;

use super::camp_pose::{camp_pose_label, camp_pose_xz, CampPose};
use crate::camp::camp_upgrade_view::parse_camp_levels;

const WALL_RADIUS: f32 = 20.0;

const ALL_POSES: [CampPose; 6] = [
    CampPose::North,
    CampPose::East,
    CampPose::South,
    CampPose::West,
    CampPose::Inside,
    CampPose::Overview,
];

#[test]
fn camp_pose_parse_accepts_any_case_and_rejects_others() {
    assert_eq!(CampPose::parse("north"), Some(CampPose::North));
    assert_eq!(CampPose::parse("EAST"), Some(CampPose::East));
    assert_eq!(CampPose::parse(" South "), Some(CampPose::South));
    assert_eq!(CampPose::parse("West"), Some(CampPose::West));
    assert_eq!(CampPose::parse("INSIDE"), Some(CampPose::Inside));
    assert_eq!(CampPose::parse("overview"), Some(CampPose::Overview));
    assert_eq!(CampPose::parse("up"), None);
    assert_eq!(CampPose::parse(""), None);
}

#[test]
fn camp_pose_key_round_trips_through_parse() {
    for pose in ALL_POSES {
        assert_eq!(CampPose::parse(pose.key()), Some(pose));
    }
}

#[test]
fn camp_pose_north_is_26m_on_minus_z_side() {
    let centre = Vec2::new(100.0, -100.0);
    let (spot, _) = camp_pose_xz(CampPose::North, centre, 0.0, WALL_RADIUS);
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
            .map(|p| camp_pose_xz(p, centre, yaw, WALL_RADIUS).0 - centre)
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
    let (north, _) = camp_pose_xz(CampPose::North, centre, 0.0, WALL_RADIUS);
    let (rotated, _) = camp_pose_xz(CampPose::North, centre, 1.0, WALL_RADIUS);
    assert!((north - rotated).length() > 1.0, "site yaw must rotate the sides");
    assert!((rotated.length() - 26.0).abs() < 0.01);
}

#[test]
fn camp_pose_inside_is_nearer_than_wall_and_overview_farther_than_26() {
    let centre = Vec2::new(5.0, 5.0);
    let (inside, _) = camp_pose_xz(CampPose::Inside, centre, 0.0, WALL_RADIUS);
    let (overview, _) = camp_pose_xz(CampPose::Overview, centre, 0.0, WALL_RADIUS);
    assert!(inside.distance(centre) < WALL_RADIUS);
    assert!((inside.distance(centre) - 8.0).abs() < 0.01);
    assert!(overview.distance(centre) > 26.0);
    assert!((overview.distance(centre) - 40.0).abs() < 0.01);
}

#[test]
fn camp_pose_every_spot_faces_the_camp_centre() {
    let centre = Vec2::new(12.0, -7.0);
    for pose in ALL_POSES {
        let (spot, yaw) = camp_pose_xz(pose, centre, 0.4, WALL_RADIUS);
        // Godot forward for a yaw is (-sin yaw, -cos yaw)
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let to_centre = (centre - spot).normalize();
        assert!(forward.dot(to_centre) > 0.999, "{} does not face the centre", pose.key());
    }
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
}

#[test]
fn camp_pose_max_levels_match_camp_config() {
    let max = parse_camp_levels("max").expect("max parses");
    assert_eq!(
        max,
        CampLevels {
            walls: 3,
            guards: 3,
            workshop: 3,
            traders: 4,
            gunsmith: 3,
        }
    );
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
