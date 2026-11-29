use game::camera_rig::{CAMERA_BODY_HIDE_M, CameraRig, SHOULDER_OFFSET, SPRING_MARGIN, body_hidden, pulled_spring_length};
use glam::Vec3;
use physics::PhysicsWorld;

const FULL: f32 = 4.0;

#[test]
fn no_wall_keeps_the_full_spring() {
    assert_eq!(pulled_spring_length(FULL, None), FULL);
}

#[test]
fn wall_at_three_metres_stops_the_camera_one_margin_short() {
    let len = pulled_spring_length(FULL, Some(3.0));
    assert!((len - 2.9).abs() < 1e-5, "got {len}");
    assert!((SPRING_MARGIN - 0.1).abs() < 1e-6);
}

#[test]
fn wall_at_thirty_centimetres_leaves_0_2_metres() {
    let len = pulled_spring_length(FULL, Some(0.3));
    assert!((len - 0.2).abs() < 1e-5, "got {len}");
}

#[test]
fn wall_closer_than_the_margin_never_goes_negative() {
    assert_eq!(pulled_spring_length(FULL, Some(0.05)), 0.0);
}

#[test]
fn wall_beyond_the_full_spring_keeps_the_full_spring() {
    assert_eq!(pulled_spring_length(FULL, Some(6.0)), FULL);
}

#[test]
fn body_is_hidden_only_under_the_hide_distance() {
    assert_eq!(CAMERA_BODY_HIDE_M, 1.0);
    assert!(body_hidden(0.9));
    assert!(!body_hidden(1.0));
    assert!(!body_hidden(FULL));
}

/// The player capsule radius (`physics::mover`): as close as the player can stand to a wall.
const BODY_RADIUS: f32 = 0.35;

/// A world with one tall wall on the player's right (+X when facing -Z): its near face is
/// `BODY_RADIUS` away and it is `thick` metres thick.
fn wall_on_the_right(thick: f32) -> PhysicsWorld {
    let mut corners = Vec::new();
    for x in [BODY_RADIUS, BODY_RADIUS + thick] {
        for y in [-1.0, 5.0] {
            for z in [-10.0, 10.0] {
                corners.push([x, y, z]);
            }
        }
    }
    let mut world = PhysicsWorld::new();
    world.add_static(&[corners], Vec3::ZERO, 0.0, 1.0);
    world
}

/// A third-person rig facing -Z, level.
fn level_rig() -> CameraRig {
    let mut rig = CameraRig::new();
    rig.is_first_person = false;
    rig.yaw = 0.0;
    rig.pitch = 0.0;
    rig
}

#[test]
fn wall_on_the_right_keeps_the_camera_on_the_players_side() {
    // Subway wall (0.3 m), a thin fence the shoulder offset would jump right over, a house wall.
    for thick in [0.3, 0.1, 2.0] {
        let cam = level_rig().camera(&Vec3::ZERO, &wall_on_the_right(thick));
        assert!(cam.position.x <= BODY_RADIUS - SPRING_MARGIN + 1e-3, "wall {thick} m: camera x {}", cam.position.x);
    }
}

#[test]
fn wall_on_the_right_does_not_pull_the_camera_in() {
    let (rig, world) = (level_rig(), wall_on_the_right(0.3));
    let full = rig.current_spring_length;
    assert!((rig.spring_length_at(&Vec3::ZERO, &world) - full).abs() < 1e-3);
    assert!((rig.camera(&Vec3::ZERO, &world).position.z - full).abs() < 1e-3);
}

#[test]
fn open_space_keeps_the_full_shoulder_offset() {
    let cam = level_rig().camera(&Vec3::ZERO, &PhysicsWorld::new());
    assert!((cam.position.x - SHOULDER_OFFSET).abs() < 1e-4);
}
