//! R51-05 graze: the horse stands with its body tilted nose-down, neck reaching the grass.

use super::glb::*;
use super::{seq, HOOF_HIGH_M, HOOF_LOW_M};

const KNEE_MIN_M: f32 = 0.40; // new: DECISIONS 2026-12-01 (R51-05 graze: both front knees at least 40 cm high)
const HIPS_MIN_M: f32 = 1.18; // new: DECISIONS 2026-12-01 (R51-05 graze: hips at least 1.18 m, no crouch)
const TILT_MIN_DEG: f32 = 4.0; // new: DECISIONS 2026-12-01 (R51-05 graze: nose-down tilt 4 to 7 deg, all frames)
const TILT_MAX_DEG: f32 = 7.0; // new: DECISIONS 2026-12-01 (R51-05 graze: at most 7 deg of body tilt)
const MUZZLE_MIN_M: f32 = 0.0; // new: DECISIONS 2026-12-01 (R51-05 graze: muzzle at or above the grass)
const MUZZLE_MAX_M: f32 = 0.06; // new: DECISIONS 2026-12-01 (R51-05 graze: muzzle within 6 cm of the grass)
const FORE_AHEAD_MIN_M: f32 = 0.40; // new: DECISIONS 2026-12-01 (R51-05 graze, rework 2: forehoof ahead 40-45 cm so its knee reaches 140 deg; brief said 28-35 cm, which gives 118-132 deg)
const FORE_AHEAD_MAX_M: f32 = 0.45; // new: DECISIONS 2026-12-01 (R51-05 graze, rework 2: forehoof ahead 40-45 cm)
const FORE_BEHIND_MIN_M: f32 = 0.28; // new: DECISIONS 2026-12-01 (R51-05 graze, rework 2: rear forehoof 28-33 cm behind its shoulder so the leg straightens)
const FORE_BEHIND_MAX_M: f32 = 0.33; // new: DECISIONS 2026-12-01 (R51-05 graze, rework 2: rear forehoof 28-33 cm behind its shoulder)
const KNEE_ANGLE_LO_DEG: f32 = 140.0; // new: DECISIONS 2026-12-01 (R51-05 graze: front knee between 140 and 175 deg, neither folded nor locked)
const KNEE_ANGLE_HI_DEG: f32 = 175.0; // new: DECISIONS 2026-12-01 (R51-05 graze: front knee between 140 and 175 deg)

#[test]
fn horse_clip_graze_every_frame_stays_in_the_grazing_pose() {
    let s = seq("bay", "graze");
    let (mut worst_knee, mut worst_hips) = (f32::INFINITY, f32::INFINITY);
    let (mut tilt_lo, mut tilt_hi) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut worst_muzzle = (f32::INFINITY, f32::NEG_INFINITY);
    for (i, pose) in s.poses.iter().enumerate() {
        let knee = node_pos(&s.glb, pose, "lower_FL").y.min(node_pos(&s.glb, pose, "lower_FR").y);
        let hips = node_pos(&s.glb, pose, "hips").y;
        let tilt = pitch_deg(&s.glb, pose, "root");
        let muzzle = lowest_of(&s.pts[i], &["head", "jaw"]);
        worst_knee = worst_knee.min(knee);
        worst_hips = worst_hips.min(hips);
        tilt_lo = tilt_lo.min(tilt);
        tilt_hi = tilt_hi.max(tilt);
        worst_muzzle = (worst_muzzle.0.min(muzzle), worst_muzzle.1.max(muzzle));
        assert!(knee >= KNEE_MIN_M, "graze frame {i}: front knee {knee:.3} m (limit 0.40)");
        assert!(hips >= HIPS_MIN_M, "graze frame {i}: hips {hips:.3} m (limit 1.18)");
        assert!((MUZZLE_MIN_M..=MUZZLE_MAX_M).contains(&muzzle), "graze frame {i}: muzzle {muzzle:.3} m");
        for joint in ["paw_FL", "paw_FR", "paw_BL", "paw_BR"] {
            let (low, _) = hoof_at(&s.pts[i], joint);
            assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "graze frame {i}: {joint} at {low:.3} m");
        }
    }
    eprintln!("graze: knee min {worst_knee:.3}, hips min {worst_hips:.3}, tilt {tilt_lo:.2}..{tilt_hi:.2}, muzzle {:.3}..{:.3}",
        worst_muzzle.0, worst_muzzle.1);
    assert!((-TILT_MAX_DEG..=-TILT_MIN_DEG).contains(&tilt_lo) && (-TILT_MAX_DEG..=-TILT_MIN_DEG).contains(&tilt_hi),
        "graze body tilt {tilt_lo:.2}..{tilt_hi:.2} deg (nose-down 4 to 7 deg, every frame)");
}

#[test]
fn horse_clip_graze_front_hooves_are_staggered_about_the_shoulders() {
    let s = seq("bay", "graze");
    let pose = &s.poses[0];
    let pts = &s.pts[0];
    let off = |leg: &str, shoulder: &str| {
        let (_, sole_f) = hoof_at(pts, leg);
        sole_f + node_pos(&s.glb, pose, shoulder).z // forward of the shoulder (forward = -z)
    };
    let (fl, fr) = (off("paw_FL", "upper_FL"), off("paw_FR", "upper_FR"));
    eprintln!("graze: front hoof offsets from shoulders FL {fl:+.3} FR {fr:+.3} m");
    let (ahead, behind) = if fl > fr { (fl, fr) } else { (fr, fl) };
    assert!((FORE_AHEAD_MIN_M..=FORE_AHEAD_MAX_M).contains(&ahead), "graze forehoof ahead {ahead:+.3} m (20-35 cm)");
    assert!((-FORE_BEHIND_MAX_M..=-FORE_BEHIND_MIN_M).contains(&behind), "graze rear forehoof {behind:+.3} m from its shoulder (28-33 cm behind)");
}


#[test]
fn horse_clip_graze_front_knees_are_neither_folded_nor_locked() {
    let s = seq("bay", "graze");
    let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
    for (i, p) in s.poses.iter().enumerate() {
        for (k, leg) in ["FL", "FR"].iter().enumerate() {
            let joint = side(node_pos(&s.glb, p, &format!("upper_{leg}")));
            let knee = side(node_pos(&s.glb, p, &format!("lower_{leg}")));
            let fetlock = side(node_pos(&s.glb, p, &format!("paw_{leg}")));
            let a = joint_angle_deg(joint, knee, fetlock);
            lo[k] = lo[k].min(a);
            hi[k] = hi[k].max(a);
            let _ = i;
        }
    }
    eprintln!("graze knee angles: FL {:.1}..{:.1}, FR {:.1}..{:.1} deg", lo[0], hi[0], lo[1], hi[1]);
    for k in 0..2 {
        assert!(lo[k] >= KNEE_ANGLE_LO_DEG && hi[k] <= KNEE_ANGLE_HI_DEG, "graze front knee {k} angle {:.1}..{:.1} deg (140-175)", lo[k], hi[k]);
    }
}
