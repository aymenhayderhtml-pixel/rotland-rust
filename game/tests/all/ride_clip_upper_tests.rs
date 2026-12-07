//! ride clip upper tests.

use crate::ride_clip_tests_common::*;

#[test]
fn ride_reins_are_held_close_in_front_with_elbows_beside_the_body() {
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        for t in sample_times(c.len) {
            let hips = c.world(&glb, "hips", t);
            let (hr, hl) = (c.world(&glb, "hand_R", t), c.world(&glb, "hand_L", t));
            assert!((hr - hl).x.abs() <= HAND_GAP_M, "{name} at {t:.3} s: hands {:.3} m apart", (hr - hl).x.abs());
            assert!(hips.z - hr.z >= 0.15 && hips.z - hl.z >= 0.15, "{name} at {t:.3} s: hands are not in front of the hips");
            for elbow in ["forearm_R", "forearm_L"] {
                let out = (c.world(&glb, elbow, t).x - hips.x).abs();
                assert!(out <= ELBOW_OUT_M, "{name} {elbow} at {t:.3} s is {out:.3} m out: elbows stretched out");
            }
        }
    }
}

#[test]
fn ride_gallop_leans_forward_from_the_hips() {
    let glb = load_glb();
    let c = clip(&glb, "ride_gallop");
    for t in sample_times(c.len) {
        let x = c.bone(&glb, "spine", t).rel_x_deg();
        assert!(in_band(x, GALLOP_LEAN_DEG), "gallop spine X {x:.1} deg at {t:.3} s (band {GALLOP_LEAN_DEG:?})");
    }
}
