//! ride clip mount tests.

use crate::ride_clip_tests_common::*;

#[test]
fn ride_mount_ends_in_the_ride_idle_pose() {
    let glb = load_glb();
    let (mount, idle) = (clip(&glb, "ride_mount"), clip(&glb, "ride_idle"));
    for bone in BONES {
        let (end, start) = (mount.bone(&glb, bone, mount.len), idle.bone(&glb, bone, 0.0));
        let d = angle_deg(end.rot, start.rot);
        assert!(d <= LOOP_TOL_DEG, "ride_mount ends {d:.2} deg away from ride_idle frame 0 on {bone}");
    }
}

#[test]
fn ride_dismount_ends_standing_on_the_feet() {
    let glb = load_glb();
    let c = clip(&glb, "ride_dismount");
    let hips = c.bone(&glb, "hips", c.len);
    assert!((hips.pos.y - hips.rest_pos.y).abs() <= POS_TOL_M, "dismount ends with hips {:.3} m off standing", hips.pos.y - hips.rest_pos.y);
    for leg in ["thigh_R", "shin_R", "thigh_L", "shin_L"] {
        let x = c.bone(&glb, leg, c.len).rel_x_deg();
        assert!(x.abs() <= STAND_LEG_DEG, "dismount ends with {leg} at {x:.1} deg");
    }
}
