//! ride clip shape tests.

use crate::ride_clip_tests_common::*;

#[test]
fn ride_clips_exist_on_the_player_model() {
    let glb = load_glb();
    for (name, _, _) in CLIPS {
        assert!(load_clip(&glb, name).is_some(), "human_player.glb has no {name} clip");
    }
}

#[test]
fn ride_clip_lengths_match_spec_within_one_frame() {
    let glb = load_glb();
    for (name, spec, _) in CLIPS {
        let c = clip(&glb, name);
        assert!((c.len - spec).abs() <= DUR_TOL_S, "{name}: {:.4} s, spec {spec} s", c.len);
    }
}

#[test]
fn ride_loop_clips_close_on_the_same_pose() {
    let glb = load_glb();
    for (name, _, looping) in CLIPS {
        if !looping {
            continue;
        }
        let c = clip(&glb, name);
        for bone in BONES {
            let (a, b) = (c.bone(&glb, bone, 0.0), c.bone(&glb, bone, c.len));
            let d = angle_deg(a.rot, b.rot);
            assert!(d <= LOOP_TOL_DEG, "{name} {bone}: first and last frame differ by {d:.2} deg");
            assert!((a.pos - b.pos).length() <= POS_TOL_M, "{name} {bone}: first and last position differ");
        }
    }
}
