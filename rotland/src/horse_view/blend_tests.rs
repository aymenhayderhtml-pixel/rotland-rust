//! Blend tests on a made-up two-bone skeleton with three clips (R51-06a). No window needed.
//! The child bone's x position is the thing to watch: idle 0, graze 2, rear -2.

use engine::anim::Rig;
use glam::{Mat4, Quat, Vec3};
use pack::{Channel, ChannelKind, Clip, Interpolation, Joint, Skeleton};

use super::blend::{Local, ClipBlend, blend_into, blend_seconds, drawn_local, ease, step_blend, Pose};

/// Root at the origin, child one metre up: bind pose equals rest pose, so no clip gives identity skins.
fn skeleton() -> Skeleton {
    let inv_child = Mat4::from_translation(Vec3::Y).inverse().to_cols_array();
    Skeleton {
        joints: vec![
            Joint {
                name: "root".into(),
                parent: None,
                inverse_bind: Mat4::IDENTITY.to_cols_array(),
                rest_translation: [0.0, 0.0, 0.0],
                rest_rotation: [0.0, 0.0, 0.0, 1.0],
                rest_scale: [1.0, 1.0, 1.0],
            },
            Joint {
                name: "child".into(),
                parent: Some(0),
                inverse_bind: inv_child,
                rest_translation: [0.0, 1.0, 0.0],
                rest_rotation: [0.0, 0.0, 0.0, 1.0],
                rest_scale: [1.0, 1.0, 1.0],
            },
        ],
    }
}

/// A one-second clip holding the child at x = `x`.
fn clip(name: &str, x: f32) -> Clip {
    Clip {
        name: name.into(),
        duration: 1.0,
        channels: vec![Channel {
            joint: 1,
            kind: ChannelKind::Translation,
            interpolation: Interpolation::Linear,
            times: vec![0.0, 1.0],
            values: vec![[x, 1.0, 0.0, 0.0], [x, 1.0, 0.0, 0.0]],
        }],
    }
}

fn clips() -> Vec<Clip> {
    vec![clip("idle", 0.0), clip("graze", 2.0), clip("rear", -2.0)]
}

fn rig() -> Rig {
    Rig::new(&skeleton())
}

/// The drawn local pose of a blend state, as a fresh vector.
fn drawn(rig: &Rig, state: &ClipBlend) -> Vec<Local> {
    let (mut scratch, mut out) = (Vec::new(), Vec::new());
    drawn_local(rig, &clips(), state.pose(), &mut scratch, &mut out);
    out
}

fn child_x(pose: &[Local]) -> f32 {
    pose[1].0.x
}

/// Frame by frame: the horse is on `clip` at `clock`, after `dt` seconds since the last frame.
fn frame(prev: Option<ClipBlend>, rig: &Rig, clip: &str, clock: f32, dt: f32) -> ClipBlend {
    step_blend(prev, rig, &clips(), clip, clock, 0.0, dt)
}

#[test]
fn horse_world_blend_just_after_change_shows_the_old_pose() {
    let rig = rig();
    let idle = frame(None, &rig, "idle", 0.5, 0.0);
    let old = drawn(&rig, &idle);
    assert_eq!(child_x(&old), 0.0);
    // The clip changes: the first drawn frame is still the old pose
    let graze = frame(Some(idle), &rig, "graze", 0.0, 0.0);
    assert!(graze.from.is_some(), "a change starts a blend");
    let now = drawn(&rig, &graze);
    assert_eq!(now, old);
}

#[test]
fn horse_world_blend_halfway_is_in_between() {
    let rig = rig();
    let idle = frame(None, &rig, "idle", 0.5, 0.0);
    let mut state = frame(Some(idle), &rig, "graze", 0.0, 0.0);
    state = frame(Some(state), &rig, "graze", 0.125, 0.125);
    let mid = drawn(&rig, &state);
    // Halfway through a 0.25 s blend the eased weight is 0.5: x = (0 + 2) / 2
    assert!((child_x(&mid) - 1.0).abs() < 1e-5, "x {}", child_x(&mid));
}

#[test]
fn horse_world_blend_ends_on_the_new_clip_and_drops_the_old_pose() {
    let rig = rig();
    let idle = frame(None, &rig, "idle", 0.5, 0.0);
    let mut state = frame(Some(idle), &rig, "graze", 0.0, 0.0);
    state = frame(Some(state), &rig, "graze", 0.125, 0.125);
    state = frame(Some(state), &rig, "graze", 0.25, 0.125);
    assert!(state.from.is_none(), "the blend has finished");
    assert_eq!(child_x(&drawn(&rig, &state)), 2.0);
}

#[test]
fn horse_world_blend_second_change_mid_blend_does_not_jump() {
    let rig = rig();
    let idle = frame(None, &rig, "idle", 0.5, 0.0);
    let mut state = frame(Some(idle), &rig, "graze", 0.0, 0.0);
    state = frame(Some(state), &rig, "graze", 0.125, 0.125);
    let before = child_x(&drawn(&rig, &state));
    // Changed again while still blending (back to idle, a normal 0.25 s blend): the next frame starts
    // from what was on screen
    state = frame(Some(state), &rig, "idle", 0.0, 0.0);
    let after = child_x(&drawn(&rig, &state));
    assert!((after - before).abs() < 1e-5, "jump {before} -> {after}");
    // A 1/20 s frame later the pose has moved a little, not a leap (eased: about 0.10 of the 1.0 gap)
    state = frame(Some(state), &rig, "idle", 0.05, 0.05);
    let next = child_x(&drawn(&rig, &state));
    assert!((next - after).abs() < 0.15, "step {after} -> {next}");
    assert!(next < after, "moving towards idle");
}

#[test]
fn horse_world_blend_slerp_takes_the_short_way_round() {
    let a: Local = (Vec3::ZERO, Quat::from_rotation_y(170f32.to_radians()), Vec3::ONE);
    let b: Local = (Vec3::ZERO, Quat::from_rotation_y(-170f32.to_radians()), Vec3::ONE);
    let mut out = Vec::new();
    blend_into(&[a], &[b], 0.5, &mut out);
    // The short way from 170 to -170 degrees passes 180; the long way would pass 0
    let angle = out[0].1.angle_between(Quat::IDENTITY);
    assert!((angle - std::f32::consts::PI).abs() < 0.05, "angle {angle}");
}

#[test]
fn horse_world_blend_no_clips_is_the_rest_pose() {
    let rig = rig();
    let none: Vec<Clip> = Vec::new();
    let (mut scratch, mut out) = (Vec::new(), Vec::new());
    let pose = Pose { clip: "gallop", clock: 0.3, phase: 0.0, from: None, elapsed: 0.0, seconds: 0.0 };
    drawn_local(&rig, &none, pose, &mut scratch, &mut out);
    assert_eq!(out.as_slice(), rig.rest_pose());
    // The rest pose skins to identity, so the horse is drawn in its bind pose
    let mut skins = vec![Mat4::ZERO; 2];
    rig.skin(&out, &mut skins);
    for m in skins {
        assert!(m.abs_diff_eq(Mat4::IDENTITY, 1e-5), "{m:?}");
    }
}

#[test]
fn horse_world_blend_lengths_and_ease() {
    assert_eq!(blend_seconds("rear"), 0.10);
    assert_eq!(blend_seconds("hurt"), 0.10);
    assert_eq!(blend_seconds("die"), 0.15);
    assert_eq!(blend_seconds("graze"), 0.25);
    assert_eq!(ease(0.0), 0.0);
    assert_eq!(ease(1.0), 1.0);
    assert_eq!(ease(0.5), 0.5);
    assert_eq!(ease(2.0), 1.0);
}

#[test]
fn horse_world_blend_spawned_horse_does_not_blend() {
    let rig = rig();
    let state = frame(None, &rig, "graze", 0.0, 0.0);
    assert!(state.from.is_none());
    assert_eq!(child_x(&drawn(&rig, &state)), 2.0);
}
