//! Rider and saddle look tests (R52-07b). Names contain `ride_look`, so `tools/gate.sh --test ride_look`
//! runs them.

use game::horses::ride::{Gait, RideConfig};
use glam::{Mat4, Vec3};
use humanoid::ride_anim::{RIDE_GALLOP, RIDE_IDLE_CLIP, RIDE_TROT, RIDE_WALK, ride_clip_for};

use super::camera::picture_camera;
use super::motion::{flat_forward, flat_right};
use super::picture::{CamSide, controls_for};
use super::rider::rider_world;

/// The stirrup tread centres in saddle-local metres (x right, y forward, z up), measured on the saddle model.
// data: horse_saddle stirrup tread centres x +/-0.30, y +0.04, z -0.60 (measured in R52-07b)
const STIRRUP_X_M: f32 = 0.30;
const STIRRUP_FWD_M: f32 = 0.04;
const STIRRUP_DOWN_M: f32 = -0.60;

fn cfg() -> RideConfig {
    RideConfig::from_repo().expect("data/horse_ride.json loads")
}

/// Game-space point of a stirrup tread for a saddle at `saddle`. Saddle-local Blender forward maps
/// to game -Z, and up to +Y.
fn stirrup_point(saddle: Mat4, x: f32) -> Vec3 {
    saddle.transform_point3(Vec3::new(x, STIRRUP_DOWN_M, -STIRRUP_FWD_M))
}

#[test]
fn ride_look_rider_root_puts_the_soles_on_the_stirrups() {
    let cfg = cfg();
    let rider = rider_world(Mat4::IDENTITY, &cfg);
    let root = rider.transform_point3(Vec3::ZERO);
    // The soles sit 0.70 m below the pelvis (ride_idle) and the pelvis 0.10 m above the saddle,
    // so the feet end level with the stirrups, 0.60 m below the saddle, within 1 cm.
    assert!((root.y - STIRRUP_DOWN_M).abs() < 0.01, "root height {} vs stirrup {}", root.y, STIRRUP_DOWN_M);
    assert!((root.z + STIRRUP_FWD_M).abs() < 0.01, "root forward {}", root.z);
    assert!(root.x.abs() < 0.001, "root sits on the centre line");
    let left = stirrup_point(Mat4::IDENTITY, -STIRRUP_X_M);
    assert!((left.y - root.y).abs() < 0.01, "the left stirrup is level with the root");
    assert!((left.x + STIRRUP_X_M).abs() < 0.001, "the left stirrup is 0.30 m left");
}

#[test]
fn ride_look_rider_follows_the_saddle_joint_when_the_horse_moves() {
    let cfg = cfg();
    let saddle = Mat4::from_translation(Vec3::new(12.0, 0.3, -7.0)) * Mat4::from_rotation_y(0.7);
    let root = rider_world(saddle, &cfg).transform_point3(Vec3::ZERO);
    let expected = saddle.transform_point3(Vec3::from_array(cfg.rider_seat_offset_m));
    assert!(root.distance(expected) < 1e-4, "rider {root:?} vs saddle-based {expected:?}");
    // Moving the saddle by 1 m moves the rider by 1 m (the same step, not a stale position)
    let step = Mat4::from_translation(Vec3::X);
    let moved = rider_world(saddle * step, &cfg).transform_point3(Vec3::ZERO);
    assert!(((moved - root).length() - 1.0).abs() < 1e-3, "the rider moves with the saddle");
}

#[test]
fn ride_look_each_gait_plays_its_rider_clip() {
    assert_eq!(ride_clip_for(Gait::Idle.clip()), RIDE_IDLE_CLIP);
    assert_eq!(ride_clip_for(Gait::Walk.clip()), RIDE_WALK);
    assert_eq!(ride_clip_for(Gait::Trot.clip()), RIDE_TROT);
    assert_eq!(ride_clip_for(Gait::Gallop.clip()), RIDE_GALLOP);
}

#[test]
fn ride_look_picture_keys_give_the_gait_back() {
    for gait in [Gait::Idle, Gait::Walk, Gait::Trot, Gait::Gallop] {
        assert_eq!(controls_for(gait).wanted_gait(), gait, "{gait:?} must be ridden with its own keys");
    }
    assert!(controls_for(Gait::Walk).walk && !controls_for(Gait::Walk).sprint);
    assert!(controls_for(Gait::Gallop).sprint && !controls_for(Gait::Gallop).walk);
}

#[test]
fn ride_look_camera_sides_face_the_right_way() {
    let cfg = cfg();
    let (pos, yaw) = (Vec3::new(3.0, 0.0, 4.0), 0.4);
    let fwd = flat_forward(yaw);
    let right = flat_right(yaw);
    let (eye_side, _) = picture_camera(pos, yaw, &cfg, CamSide::Side);
    let (eye_front, _) = picture_camera(pos, yaw, &cfg, CamSide::Front);
    let (eye_back, _) = picture_camera(pos, yaw, &cfg, CamSide::Back);
    assert!((eye_side - pos).dot(right) > 4.0, "the side eye is beside the horse");
    assert!((eye_front - pos).dot(fwd) > 4.0, "the front eye is ahead of the horse");
    assert!((eye_back - pos).dot(fwd) < -4.0, "the back eye is behind the horse");
    for eye in [eye_side, eye_front, eye_back] {
        assert!(eye.y > pos.y + 2.0, "the camera is above the horse");
    }
}

/// The bay horse's saddle joint rig and clips, from the baked pack (R52-07b orientation tests).
fn horse_saddle_rig() -> (engine::anim::Rig, Vec<pack::Clip>, usize) {
    let pack = pack::ModelPack::load(paths::repo_path("assets/models.pack")).expect("load models.pack");
    let name = game::horses::HorseCoat::all()[0].model_name();
    let m = pack.find(name).expect("horse model is in the pack");
    let skel = m.skeleton.as_ref().expect("horse has a skeleton");
    let rig = engine::anim::Rig::new(skel);
    let joint = rig.joint_index("saddle").expect("horse has a saddle joint");
    (rig, m.clips.clone(), joint)
}

/// The skin matrices of the horse at `clip`/`time` (rest pose when `clip` is None).
fn horse_skin(rig: &engine::anim::Rig, clips: &[pack::Clip], clip: Option<&str>, time: f32) -> Vec<Mat4> {
    let mut skin = vec![Mat4::IDENTITY; rig.joint_count()];
    if let Some(c) = clip.and_then(|n| clips.iter().find(|c| c.name == n)) {
        rig.sample(c, time, &mut skin);
    }
    skin
}

/// True when `v` is within `deg` degrees of `target` (unit directions).
fn within_deg(v: Vec3, target: Vec3, deg: f32) -> bool {
    v.normalize().dot(target) >= deg.to_radians().cos()
}

/// Checks the saddle and the rider stand upright and face the horse's forward (game -Z).
fn assert_upright_and_facing_forward(saddle: Mat4, rider: Mat4, what: &str) {
    let up = saddle.transform_vector3(Vec3::Y);
    let fwd = saddle.transform_vector3(Vec3::NEG_Z);
    assert!(within_deg(up, Vec3::Y, 15.0), "{what}: saddle up {up:?} is not up");
    assert!(within_deg(fwd, Vec3::NEG_Z, 15.0), "{what}: saddle forward {fwd:?} is not the horse's forward");
    let rup = rider.transform_vector3(Vec3::Y);
    let rfwd = rider.transform_vector3(Vec3::NEG_Z);
    assert!(within_deg(rup, Vec3::Y, 15.0), "{what}: rider up {rup:?} is not up");
    assert!(within_deg(rfwd, Vec3::NEG_Z, 15.0), "{what}: rider forward {rfwd:?} is not the horse's forward");
}

#[test]
fn ride_look_saddle_and_rider_are_upright_at_rest() {
    let cfg = cfg();
    let (rig, clips, j) = horse_saddle_rig();
    let rest = rig.joint_model_matrix(&horse_skin(&rig, &clips, None, 0.0), j);
    let saddle = crate::horse_ride::rider::saddle_world(Mat4::IDENTITY, Mat4::IDENTITY, rest);
    let rider = rider_world(saddle, &cfg);
    assert_upright_and_facing_forward(saddle, rider, "rest");
    // The rider's pelvis sits 0.10 m above the saddle joint (soles 0.70 m below the pelvis)
    let joint_pos = saddle.transform_point3(Vec3::ZERO);
    let pelvis = rider.transform_point3(Vec3::Y * 0.70);
    assert!(pelvis.distance(joint_pos + Vec3::Y * 0.10) < 0.15, "pelvis {pelvis:?} vs joint {joint_pos:?}");
}

#[test]
fn ride_look_saddle_and_rider_stay_upright_in_a_gallop_frame() {
    let cfg = cfg();
    let (rig, clips, j) = horse_saddle_rig();
    let skin = horse_skin(&rig, &clips, Some("gallop"), 0.3);
    let rest = rig.joint_model_matrix(&horse_skin(&rig, &clips, None, 0.0), j);
    let saddle = crate::horse_ride::rider::saddle_world(Mat4::IDENTITY, skin[j], rest);
    assert_upright_and_facing_forward(saddle, rider_world(saddle, &cfg), "gallop");
}

#[test]
fn ride_look_the_old_world_matrix_was_not_upright() {
    // The old code used the joint's posed world matrix, which includes the bone's own rest rotation.
    // The saddle mesh is authored in model axes, so that matrix tilts it. This pins the reason.
    let (rig, clips, j) = horse_saddle_rig();
    let old = rig.joint_model_matrix(&horse_skin(&rig, &clips, None, 0.0), j);
    let up = old.transform_vector3(Vec3::Y);
    assert!(!within_deg(up, Vec3::Y, 15.0), "the bone rest rotation tilts the old matrix (up {up:?})");
}
