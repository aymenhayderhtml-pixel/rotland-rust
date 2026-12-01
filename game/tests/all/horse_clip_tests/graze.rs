//! R51-05 graze: the horse stands with its body tilted nose-down, neck reaching the grass.

use super::glb::*;
use super::{seq, HOOF_HIGH_M, HOOF_LOW_M};

const KNEE_MIN_M: f32 = 0.40; // new: DECISIONS 2026-12-01 (R51-05 graze: both front knees at least 40 cm high)
const HIPS_MIN_M: f32 = 1.18; // new: DECISIONS 2026-12-01 (R51-05 graze: hips at least 1.18 m, no crouch)
const TILT_MIN_DEG: f32 = 4.0; // new: DECISIONS 2026-12-01 (R51-05 graze: nose-down tilt 4 to 7 deg, all frames)
const TILT_MAX_DEG: f32 = 7.0; // new: DECISIONS 2026-12-01 (R51-05 graze: at most 7 deg of body tilt)
const MUZZLE_MIN_M: f32 = 0.0; // new: DECISIONS 2026-12-01 (R51-05 graze: muzzle at or above the grass)
const MUZZLE_MAX_M: f32 = 0.06; // new: DECISIONS 2026-12-01 (R51-05 graze: muzzle within 6 cm of the grass)
const FORE_AHEAD_MIN_M: f32 = 0.20; // new: DECISIONS 2026-12-01 (R51-05 graze: one forehoof 20-35 cm ahead of its shoulder; 40 cm would lock the leg)
const FORE_AHEAD_MAX_M: f32 = 0.35; // new: DECISIONS 2026-12-01 (R51-05 graze: one forehoof 20-35 cm ahead of its shoulder)
const FORE_BEHIND_MAX_M: f32 = 0.05; // new: DECISIONS 2026-12-01 (R51-05 graze: the other forehoof at most 5 cm behind its shoulder, keeps the knee at 40 cm)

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
    assert!(behind <= FORE_BEHIND_MAX_M, "graze other forehoof {behind:+.3} m from its shoulder (at most 5 cm behind)");
}

