use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use engine::anim::Rig;

use crate::anim_config::AnimConfig;
use crate::animator::HumanoidAnimator;
use crate::blend::{Locomotion, UPPER_BONES};
use crate::mask::{BoneMasks, MaskId};

use super::*;

#[test]
fn local_pose_into_matches_local_pose() {
    let skel = make_skeleton();
    let rig = Rig::new(&skel);
    let clip = rot_clip("walk", 1.0, 3, 0.0, FRAC_PI_2);
    let mut buf = vec![(Vec3::ZERO, Quat::IDENTITY, Vec3::ONE); rig.joint_count()];
    for t in [0.0, 0.25, 0.75, 1.35] {
        let expected = rig.local_pose(&clip, t);
        rig.local_pose_into(&clip, t, &mut buf);
        for (a, b) in expected.iter().zip(&buf) {
            assert!(a.0.abs_diff_eq(b.0, 1e-6));
            assert!(a.1.abs_diff_eq(b.1, 1e-6));
            assert!(a.2.abs_diff_eq(b.2, 1e-6));
        }
    }
}

#[test]
fn masks_match_upper_bones_and_handle_missing_or_unknown_bones() {
    let names = ["root", "hips", "spine", "chest", "head", "hand_R", "mystery_tail"];
    let masks = BoneMasks::new(&names);
    let upper = masks.weights(MaskId::Upper);
    for (name, &w) in names.iter().zip(upper) {
        let expected = if UPPER_BONES.contains(name) { 1.0 } else { 0.0 };
        assert_eq!(w, expected, "Upper mask mismatch for {name}");
    }
    // Unknown bone gets 1.0 in Full and 0.0 in every other mask.
    let unknown_idx = names.len() - 1;
    assert_eq!(masks.weights(MaskId::Full)[unknown_idx], 1.0);
    for id in [MaskId::Upper, MaskId::Lower, MaskId::Spine, MaskId::Arms, MaskId::LeftArm, MaskId::RightArm, MaskId::Head] {
        assert_eq!(masks.weights(id)[unknown_idx], 0.0, "unknown bone should be 0 in {id:?}");
    }
    // Partial skeleton missing most bones is safe.
    let tiny = BoneMasks::new(&["hips", "hand_L"]);
    assert_eq!(tiny.weights(MaskId::Upper), &[0.0, 1.0]);
    assert_eq!(tiny.weights(MaskId::LeftArm), &[0.0, 1.0]);
    assert_eq!(tiny.weights(MaskId::RightArm), &[0.0, 0.0]);
}

#[test]
fn no_nan_across_dt_values() {
    let skel = make_skeleton();
    let rig = Rig::new(&skel);
    let clips = vec![
        rot_clip("idle", 1.0, 1, 0.0, 0.2),
        rot_clip("walk", 1.0, 2, 0.0, FRAC_PI_4),
        rot_clip("run", 0.8, 2, 0.1, FRAC_PI_2),
        rot_clip("die", 1.0, 3, 0.0, FRAC_PI_2),
    ];
    let mut anim = HumanoidAnimator::with_config(&skel, &clips, AnimConfig::default());
    let mut skin = vec![Mat4::IDENTITY; rig.joint_count()];

    for dt in [0.0, 0.001, 0.5] {
        anim.update(dt, Locomotion { speed: 5.0, on_floor: true, crouching: false });
        anim.write_skin(&rig, &mut skin);
        for m in &skin {
            assert!(!m.is_nan(), "NaN skin matrix for dt={dt}");
        }
    }
    anim.play_die();
    for dt in [0.0, 0.001, 0.5] {
        anim.update(dt, Locomotion::default());
        anim.write_skin(&rig, &mut skin);
        for m in &skin {
            assert!(!m.is_nan(), "NaN skin matrix during die for dt={dt}");
        }
    }
}
