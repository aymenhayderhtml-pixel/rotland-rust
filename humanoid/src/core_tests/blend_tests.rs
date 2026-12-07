use std::f32::consts::FRAC_PI_4;

use crate::blend::blend_local_poses;
use crate::pose_buffer::{add_pose_masked, blend_pose_masked, LocalTransform};

use super::*;

#[test]
fn blend_pose_masked_weights_shortest_path_and_matches_legacy() {
    let q_base = Quat::from_rotation_y(0.2).normalize();
    let q_over = Quat::from_rotation_y(1.0).normalize();
    let base_src: Vec<LocalTransform> = vec![
        (Vec3::new(1.0, 2.0, 3.0), q_base, Vec3::ONE),
        (Vec3::new(4.0, 5.0, 6.0), q_base, Vec3::ONE),
    ];
    let over: Vec<LocalTransform> = vec![
        (Vec3::new(3.0, 6.0, 9.0), q_over, Vec3::splat(2.0)),
        (Vec3::new(8.0, 10.0, 12.0), q_over, Vec3::splat(3.0)),
    ];
    let full = [1.0, 1.0];

    // Weight 0 leaves base unchanged; weight 1 equals over.
    let mut p0 = base_src.clone();
    blend_pose_masked(&mut p0, &over, 0.0, &full);
    assert!(p0[0].0.abs_diff_eq(base_src[0].0, 1e-6));

    let mut p1 = base_src.clone();
    blend_pose_masked(&mut p1, &over, 1.0, &full);
    assert!(p1[0].0.abs_diff_eq(over[0].0, 1e-6));
    assert!(p1[0].1.abs_diff_eq(over[0].1, 1e-6));

    // Weight 0.5 matches legacy blend_local_poses.
    let mut p_new = base_src.clone();
    let mut p_old = base_src.clone();
    blend_pose_masked(&mut p_new, &over, 0.5, &full);
    blend_local_poses(&mut p_old, &over, 0.5, None);
    for (a, b) in p_new.iter().zip(&p_old) {
        assert!(a.0.abs_diff_eq(b.0, 1e-5));
        assert!(a.1.abs_diff_eq(b.1, 1e-5));
        assert!(a.2.abs_diff_eq(b.2, 1e-5));
    }

    // Shortest path with a negated target quaternion matches the non-negated result.
    let over_neg = vec![(over[0].0, -q_over, over[0].2)];
    let mut p_neg = vec![base_src[0]];
    blend_pose_masked(&mut p_neg, &over_neg, 0.5, &[1.0]);
    assert!((p_neg[0].1.dot(p_new[0].1)).abs() > 0.9999);
}

#[test]
fn additive_with_rest_delta_changes_nothing() {
    let rest: Vec<LocalTransform> = vec![(Vec3::new(0.0, 0.4, 0.0), Quat::from_rotation_x(0.3), Vec3::ONE)];
    let base_orig: Vec<LocalTransform> = vec![(Vec3::new(0.1, 0.5, -0.2), Quat::from_rotation_y(FRAC_PI_4), Vec3::ONE)];
    let mut base = base_orig.clone();
    add_pose_masked(&mut base, &rest, &rest, 1.0, &[1.0]);
    assert!(base[0].0.abs_diff_eq(base_orig[0].0, 1e-6));
    assert!(base[0].1.abs_diff_eq(base_orig[0].1, 1e-6));
    assert!(base[0].2.abs_diff_eq(base_orig[0].2, 1e-6));

    // Applying a non-zero delta at weight 1.0 onto rest reproduces delta.
    let delta: Vec<LocalTransform> = vec![(Vec3::new(0.2, 0.6, 0.0), Quat::from_rotation_x(0.8), Vec3::splat(1.2))];
    let mut from_rest = rest.clone();
    add_pose_masked(&mut from_rest, &delta, &rest, 1.0, &[1.0]);
    assert!(from_rest[0].0.abs_diff_eq(delta[0].0, 1e-5));
    assert!(from_rest[0].1.abs_diff_eq(delta[0].1, 1e-5));
    assert!(from_rest[0].2.abs_diff_eq(delta[0].2, 1e-5));
}
