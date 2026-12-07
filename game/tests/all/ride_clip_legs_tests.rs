//! ride clip legs tests.

use crate::ride_clip_tests_common::*;

#[test]
fn ride_seated_knees_and_soles_hang_within_the_targets() {
    // Positions from the pelvis joint (hips). Right is +X (sign 1), left is -X (sign -1). Ahead is -Z.
    // ride_idle meets the bands exactly; walk, trot and gallop may move the feet 0.05 m.
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        let margin = if name == "ride_idle" { 0.0 } else { WALK_MARGIN_M };
        for t in sample_times(c.len) {
            let hip = c.world(&glb, "hips", t);
            for (side, sign) in [("R", 1.0_f32), ("L", -1.0)] {
                let knee = c.world(&glb, &format!("shin_{side}"), t) - hip;
                let sole = c.world_mat(&glb, &format!("foot_{side}"), t).transform_point3(SOLE_LOCAL) - hip;
                let (kx, sx) = (knee.x * sign, sole.x * sign);
                assert!(in_band_margin(kx, KNEE_LAT_M, margin), "{name} knee_{side} at {t:.3} s: lateral {kx:.3} m (needs {KNEE_LAT_M:?})");
                assert!(in_band_margin(sx, SOLE_LAT_M, margin), "{name} sole_{side} at {t:.3} s: lateral {sx:.3} m (needs {SOLE_LAT_M:?})");
                assert!(in_band_margin(-sole.y, SOLE_DOWN_M, margin), "{name} sole_{side} at {t:.3} s: {:.3} m below the pelvis (needs {SOLE_DOWN_M:?})", -sole.y);
                assert!(in_band_margin(sole.z, SOLE_FWD_M, margin), "{name} sole_{side} at {t:.3} s: fore-aft {:.3} m (needs {SOLE_FWD_M:?}, ahead is negative)", sole.z);
            }
        }
    }
}

#[test]
fn ride_seated_shins_hang_about_vertical_and_knees_stay_bent() {
    let glb = load_glb();
    for name in SEATED {
        let c = clip(&glb, name);
        let margin = if name == "ride_idle" { 0.0 } else { SHIN_MARGIN_DEG };
        for t in sample_times(c.len) {
            let hip = c.world(&glb, "hips", t);
            for side in ["R", "L"] {
                let knee = c.world(&glb, &format!("shin_{side}"), t) - hip;
                let ankle = c.world(&glb, &format!("foot_{side}"), t) - hip;
                let hip_joint = c.world(&glb, &format!("thigh_{side}"), t) - hip;
                let shin = ankle - knee;
                let back = shin.z.atan2(-shin.y).to_degrees();
                assert!(in_band_margin(back, SHIN_BACK_DEG, margin), "{name} shin_{side} at {t:.3} s leans {back:+.1} deg back (needs {SHIN_BACK_DEG:?})");
                let up = hip_joint - knee;
                let bend = up.angle_between(shin).to_degrees();
                assert!(bend <= KNEE_BEND_MAX_DEG, "{name} knee_{side} at {t:.3} s bends {bend:.1} deg between thigh and shin (max {KNEE_BEND_MAX_DEG})");
            }
        }
    }
}

#[test]
fn ride_mount_and_dismount_knees_pass_over_or_outside_the_barrel() {
    // The saddle top is the seated pelvis height (ride_idle frame 0). A knee below it must be CLEAR_M outside.
    let glb = load_glb();
    let saddle_y = clip(&glb, "ride_idle").world(&glb, "hips", 0.0).y;
    for name in ["ride_mount", "ride_dismount"] {
        let c = clip(&glb, name);
        for t in sample_times(c.len) {
            let hips = c.world(&glb, "hips", t);
            for knee in ["shin_R", "shin_L"] {
                let k = c.world(&glb, knee, t);
                let side = (k.x - hips.x).abs();
                assert!(
                    k.y >= saddle_y || side >= CLEAR_M,
                    "{name} {knee} at {t:.3} s: {side:.3} m from the pelvis centre and {:.3} m below the saddle top",
                    saddle_y - k.y
                );
            }
        }
    }
}
