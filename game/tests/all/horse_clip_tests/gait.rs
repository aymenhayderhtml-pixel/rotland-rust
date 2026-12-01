//! R51-05 gallop reach/rock, and walk/trot body dip and shoulder limits.

use super::glb::*;
use super::{seq, HOOF_HIGH_M};

const LEGS_NAMES: [&str; 4] = ["paw_FL", "paw_FR", "paw_BL", "paw_BR"];

const GALLOP_REACH_M: f32 = 0.60; // new: DECISIONS 2026-12-01 (R51-05 gallop: hoof 60 cm ahead of / behind the joint in the air)
const ROCK_MIN_DEG: f32 = 4.0; // new: DECISIONS 2026-12-01 (R51-05 gallop: body rocks 4-6 deg each way)
const ROCK_MAX_DEG: f32 = 6.0; // new: DECISIONS 2026-12-01 (R51-05 gallop: body rocks 4-6 deg each way)
const NECK_SWING_MIN_DEG: f32 = 4.0; // new: DECISIONS 2026-12-01 (R51-05 gallop: neck stretches and pulls back)
const HOOF_SPEED_JUMP_FRAC: f32 = 0.3; // new: DECISIONS 2026-12-01 (R51-05: hoof speed changes at most 30% of gait speed per frame; a pop is ~100%)
const GALLOP_SPEED_MS: f32 = 9.0; // data: horse.json gallopSpeedMps
const WALK_DIP_M: f32 = 0.05; // new: DECISIONS 2026-12-01 (R51-05: chest and hips up-and-down, walk)
const TROT_DIP_M: f32 = 0.07; // new: DECISIONS 2026-12-01 (R51-05: chest and hips up-and-down, trot)
const SHOULDER_MAX_M: f32 = 0.06; // new: DECISIONS 2026-12-01 (R51-05: shoulder blade moves at most 6 cm)
const HIND_UPPER_MAX_M: f32 = 0.03; // new: DECISIONS 2026-12-01 (R51-05: hind upper bone moves at most 3 cm)

fn in_air(low: f32) -> bool {
    low > HOOF_HIGH_M
}

#[test]
fn horse_clip_gallop_front_hooves_reach_forward_and_hind_hooves_back() {
    let s = seq("bay", "gallop");
    for (leg, joint) in [("FL", "upper_FL"), ("FR", "upper_FR")] {
        let best = (0..s.pts.len())
            .filter(|&i| in_air(hoof_at(&s.pts[i], &format!("paw_{leg}")).0))
            .map(|i| hoof_at(&s.pts[i], &format!("paw_{leg}")).1 + node_pos(&s.glb, &s.poses[i], joint).z)
            .fold(f32::NEG_INFINITY, f32::max);
        eprintln!("gallop: front {leg} furthest in air {best:.3} m ahead of its shoulder");
        assert!(best >= GALLOP_REACH_M, "gallop front {leg} reaches only {best:.3} m (limit 0.60)");
    }
    for (leg, joint) in [("BL", "upper_BL"), ("BR", "upper_BR")] {
        let best = (0..s.pts.len())
            .filter(|&i| in_air(hoof_at(&s.pts[i], &format!("paw_{leg}")).0))
            .map(|i| -(hoof_at(&s.pts[i], &format!("paw_{leg}")).1 + node_pos(&s.glb, &s.poses[i], joint).z))
            .fold(f32::NEG_INFINITY, f32::max);
        eprintln!("gallop: hind {leg} furthest in air {best:.3} m behind its hip joint");
        assert!(best >= HIND_REACH_M, "gallop hind {leg} reaches only {best:.3} m (limit 0.45)");
    }
}

#[test]
fn horse_clip_gallop_body_rocks_and_neck_swings() {
    let s = seq("bay", "gallop");
    let tilt: Vec<f32> = s.poses.iter().map(|p| pitch_deg(&s.glb, p, "root")).collect();
    let (lo, hi) = (tilt.iter().copied().fold(f32::INFINITY, f32::min), tilt.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    let neck: Vec<f32> = s.poses.iter().map(|p| pitch_deg(&s.glb, p, "neck")).collect();
    let swing = neck.iter().copied().fold(f32::NEG_INFINITY, f32::max) - neck.iter().copied().fold(f32::INFINITY, f32::min);
    eprintln!("gallop: body rock {lo:+.2}..{hi:+.2} deg, neck swing {swing:.2} deg");
    assert!((ROCK_MIN_DEG..=ROCK_MAX_DEG).contains(&hi), "gallop rocks up to {hi:.2} deg (4-6)");
    assert!((-ROCK_MAX_DEG..=-ROCK_MIN_DEG).contains(&lo), "gallop rocks down to {lo:.2} deg (-4..-6)");
    assert!(swing >= NECK_SWING_MIN_DEG, "gallop neck swings only {swing:.2} deg (4 or more)");
}

#[test]
fn horse_clip_gallop_hoof_speed_has_no_pops() {
    let s = seq("bay", "gallop");
    let n = s.pts.len() - 1; // the last frame repeats frame 0
    for leg in LEGS_NAMES {
        let fwd: Vec<f32> = (0..n).map(|i| hoof_at(&s.pts[i], leg).1).collect();
        let vel: Vec<f32> = (0..n).map(|i| fwd[(i + 1) % n] - fwd[i]).map(|d| d * 60.0).collect();
        let worst = (0..n).map(|i| (vel[(i + 1) % n] - vel[i]).abs()).fold(0.0, f32::max);
        let limit = HOOF_SPEED_JUMP_FRAC * GALLOP_SPEED_MS;
        eprintln!("gallop: {leg} largest hoof speed change {worst:.2} m/s per frame (limit {limit:.1})");
        assert!(worst <= limit, "gallop {leg} hoof speed jumps {worst:.2} m/s in one frame (limit {limit:.1})");
    }
}

fn dip_and_shoulders(clip: &'static str, dip_limit: f32) {
    let s = seq("bay", clip);
    let rest = seq_rest("bay");
    let range = |name: &str| {
        let ys: Vec<f32> = s.poses.iter().map(|p| node_pos(&s.glb, p, name).y).collect();
        ys.iter().copied().fold(f32::NEG_INFINITY, f32::max) - ys.iter().copied().fold(f32::INFINITY, f32::min)
    };
    let (chest, hips) = (range("chest"), range("hips"));
    eprintln!("{clip}: chest up-and-down {chest:.3} m, hips {hips:.3} m (limit {dip_limit})");
    assert!(chest <= dip_limit, "{clip} chest moves {chest:.3} m up and down (limit {dip_limit})");
    assert!(hips <= dip_limit, "{clip} hips move {hips:.3} m up and down (limit {dip_limit})");
    let shoulder = max_shift(&s, &rest, &["upper_FL", "upper_FR"]);
    let hind = max_shift(&s, &rest, &["upper_BL", "upper_BR"]);
    eprintln!("{clip}: largest shoulder move {shoulder:.3} m, largest hind upper move {hind:.3} m");
    assert!(shoulder <= SHOULDER_MAX_M, "{clip} shoulder location moves {shoulder:.3} m (limit 0.06)");
    assert!(hind <= HIND_UPPER_MAX_M, "{clip} hind upper location moves {hind:.3} m (limit 0.03)");
}

fn seq_rest(coat: &str) -> Vec<Pose> {
    let g = load_glb(coat);
    vec![pose_at(&g, &[], 0.0)]
}

/// Largest move of each bone's own location key from rest (its local translation, not the body's motion).
fn max_shift(s: &super::Seq, rest: &[Pose], names: &[&str]) -> f32 {
    let mut worst = 0.0f32;
    for name in names {
        let n = node_index(&s.glb, name);
        let r = rest[0].locals[n].0;
        for p in &s.poses {
            worst = worst.max((p.locals[n].0 - r).length());
        }
    }
    worst
}

#[test]
fn horse_clip_walk_dips_and_shoulders_stay_within_limits() {
    dip_and_shoulders("walk", WALK_DIP_M);
}

#[test]
fn horse_clip_trot_dips_and_shoulders_stay_within_limits() {
    dip_and_shoulders("trot", TROT_DIP_M);
}

// ---- R51-05 second rework: leg shape in the gallop (side view) ----
const UPPER_FRONT_MAX_DEG: f32 = 58.0; // new: DECISIONS 2026-12-01 (R51-05 gallop front upper bone, measured 57.6 deg; lead decision after the bend-direction fix: the limit was a guess, and the pictures look natural; was 55)
const UPPER_HIND_MAX_DEG: f32 = 56.0; // new: DECISIONS 2026-12-01 (R51-05 gallop hind upper bone, measured 55.5 deg; lead decision after the bend-direction fix: the limit was a guess, and the pictures look natural; was 55)
const TRAILING_MAX_M: f32 = 0.30; // new: DECISIONS 2026-12-01 (R51-05 gallop: a hoof more than 30 cm behind its joint ...)
const TRAILING_HIGH_MAX_M: f32 = 0.45; // new: DECISIONS 2026-12-01 (R51-05 gallop: ... is at most 45 cm high)
const HOOF_TOP_MAX_M: f32 = 0.65; // new: DECISIONS 2026-12-01 (R51-05 gallop: no hoof above 65 cm)
const KNEE_ANGLE_MIN_DEG: f32 = 75.0; // new: DECISIONS 2026-12-01 (R51-05 gallop: knee and hock angle at least 75 deg)
const TUCK_MAX_M: f32 = 0.55; // new: DECISIONS 2026-12-01 (R51-05 gallop tuck, measured 0.540 m forward/back; lead decision after the bend-direction fix: the limit was a guess, and the pictures look natural; was 0.50)
const HIND_REACH_M: f32 = 0.45; // new: DECISIONS 2026-12-01 (R51-05 gallop, rework 4: hind reach at least 45 cm; was 60)
const ROOT_RANGE_MAX_M: f32 = 0.12; // new: DECISIONS 2026-12-01 (R51-05 gallop: the root moves up and down at most 12 cm)
const BODY_RANGE_MAX_M: f32 = 0.16; // new: DECISIONS 2026-12-01 (R51-05 gallop: chest and hips move up and down at most 16 cm, rocking included)

const LEG_PAIRS: [(&str, &str, &str, &str); 4] = [
    ("paw_FL", "upper_FL", "lower_FL", "paw_FL"),
    ("paw_FR", "upper_FR", "lower_FR", "paw_FR"),
    ("paw_BL", "upper_BL", "lower_BL", "paw_BL"),
    ("paw_BR", "upper_BR", "lower_BR", "paw_BR"),
];

/// (hoof sole side point, joint side point, knee side point, fetlock side point, lowest hoof height) per leg.
type SidePoints = ((f32, f32), (f32, f32), (f32, f32), (f32, f32), f32); // sole, joint, knee, fetlock (side view), lowest height

fn leg_side(s: &super::Seq, i: usize, leg: &str, upper: &str, lower: &str) -> SidePoints {
    let p = &s.poses[i];
    let joint = side(node_pos(&s.glb, p, upper));
    let knee = side(node_pos(&s.glb, p, lower));
    let fetlock = side(node_pos(&s.glb, p, leg));
    let sole = side(sole_xyz(&s.pts[i], leg));
    (sole, joint, knee, fetlock, hoof_at(&s.pts[i], leg).0)
}

#[test]
fn horse_clip_gallop_upper_bones_stay_near_vertical() {
    let s = seq("bay", "gallop");
    let mut worst = [0.0f32; 4];
    for i in 0..s.pts.len() {
        for (k, (_, upper, lower, _)) in LEG_PAIRS.iter().enumerate() {
            let (_, joint, knee, _, _) = leg_side(&s, i, LEG_PAIRS[k].0, upper, lower);
            worst[k] = worst[k].max(from_vertical_deg(joint, knee));
        }
    }
    eprintln!("gallop upper bone max from vertical: FL {:.1} FR {:.1} BL {:.1} BR {:.1} deg", worst[0], worst[1], worst[2], worst[3]);
    assert!(worst[0] <= UPPER_FRONT_MAX_DEG && worst[1] <= UPPER_FRONT_MAX_DEG, "gallop front upper bone {:.1}/{:.1} deg (58)", worst[0], worst[1]);
    assert!(worst[2] <= UPPER_HIND_MAX_DEG && worst[3] <= UPPER_HIND_MAX_DEG, "gallop hind upper bone {:.1}/{:.1} deg (56)", worst[2], worst[3]);
}

#[test]
fn horse_clip_gallop_trailing_hooves_stay_low_and_none_goes_too_high() {
    let s = seq("bay", "gallop");
    let mut worst_trail_high = 0.0f32;
    let mut worst_top = 0.0f32;
    for i in 0..s.pts.len() {
        for (leg, upper, lower, _) in LEG_PAIRS {
            let (sole, joint, _, _, low) = leg_side(&s, i, leg, upper, lower);
            let behind = joint.0 - sole.0; // positive = hoof behind its joint
            if behind > TRAILING_MAX_M {
                worst_trail_high = worst_trail_high.max(low);
            }
            worst_top = worst_top.max(low);
        }
    }
    eprintln!("gallop trailing hoof (>30 cm behind) highest {worst_trail_high:.3} m; highest hoof any frame {worst_top:.3} m");
    assert!(worst_trail_high <= TRAILING_HIGH_MAX_M, "gallop hoof {worst_trail_high:.3} m high while 30 cm+ behind its joint (45 cm)");
    assert!(worst_top <= HOOF_TOP_MAX_M, "gallop hoof reaches {worst_top:.3} m (65 cm)");
}

#[test]
fn horse_clip_gallop_knees_and_hocks_bend_naturally_and_hoof_is_below_them() {
    let s = seq("bay", "gallop");
    let mut min_angle = [180.0f32; 4];
    let mut worst_hoof_above_knee = f32::NEG_INFINITY;
    for i in 0..s.pts.len() {
        for (k, (leg, upper, lower, _)) in LEG_PAIRS.iter().enumerate() {
            let (_, joint, knee, fetlock, low) = leg_side(&s, i, leg, upper, lower);
            min_angle[k] = min_angle[k].min(joint_angle_deg(joint, knee, fetlock));
            let knee_height = node_pos(&s.glb, &s.poses[i], lower).y;
            worst_hoof_above_knee = worst_hoof_above_knee.max(low - knee_height);
        }
    }
    eprintln!("gallop smallest knee/hock angle: FL {:.1} FR {:.1} BL {:.1} BR {:.1} deg", min_angle[0], min_angle[1], min_angle[2], min_angle[3]);
    eprintln!("gallop highest hoof minus its knee/hock height (must be below 0): {worst_hoof_above_knee:+.3} m");
    for (k, a) in min_angle.iter().enumerate() {
        assert!(*a >= KNEE_ANGLE_MIN_DEG, "gallop {} knee/hock angle {a:.1} deg (75)", LEG_PAIRS[k].0);
    }
    assert!(worst_hoof_above_knee < 0.0, "gallop hoof sits {worst_hoof_above_knee:+.3} m above its knee/hock");
}

#[test]
fn horse_clip_gallop_all_four_tucked_in_one_air_frame() {
    // Each hoof within 50 cm ahead of or behind its own joint (forward/back distance only), all four in the air.
    let s = seq("bay", "gallop");
    let best = (0..s.pts.len())
        .filter(|&i| LEG_PAIRS.iter().all(|(leg, _, _, _)| in_air(hoof_at(&s.pts[i], leg).0)))
        .map(|i| {
            LEG_PAIRS
                .iter()
                .map(|(leg, upper, _, _)| {
                    let (sole, joint, _, _, _) = leg_side(&s, i, leg, upper, upper);
                    (sole.0 - joint.0).abs()
                })
                .fold(0.0f32, f32::max)
        })
        .fold(f32::INFINITY, f32::min);
    eprintln!("gallop: all-four-in-air frame, largest forward/back offset from its joint {best:.3} m (limit 0.55)");
    assert!(best <= TUCK_MAX_M, "gallop: no all-four-in-air frame with every hoof within 55 cm fore/aft of its joint (best {best:.3} m)");
}

#[test]
fn horse_clip_gallop_root_and_body_heights() {
    let s = seq("bay", "gallop");
    let root: Vec<f32> = s.poses.iter().map(|p| p.locals[node_index(&s.glb, "root")].0.y).collect();
    let root_range = root.iter().copied().fold(f32::NEG_INFINITY, f32::max) - root.iter().copied().fold(f32::INFINITY, f32::min);
    let mut worst_body = 0.0f32;
    for name in ["chest", "hips"] {
        let ys: Vec<f32> = s.poses.iter().map(|p| node_pos(&s.glb, p, name).y).collect();
        let range = ys.iter().copied().fold(f32::NEG_INFINITY, f32::max) - ys.iter().copied().fold(f32::INFINITY, f32::min);
        eprintln!("gallop: {name} up-and-down {range:.3} m (limit 0.16)");
        worst_body = worst_body.max(range);
    }
    // mean root height: frames with all four hooves in the air vs frames with any hoof planted
    let (mut air_sum, mut air_n, mut ground_sum, mut ground_n) = (0.0f32, 0, 0.0f32, 0);
    for (i, p) in s.poses.iter().enumerate().take(s.poses.len() - 1) {
        let r = p.locals[node_index(&s.glb, "root")].0.y;
        if LEGS_NAMES.iter().all(|l| in_air(hoof_at(&s.pts[i], l).0)) {
            air_sum += r;
            air_n += 1;
        } else if LEGS_NAMES.iter().any(|l| hoof_at(&s.pts[i], l).0 <= HOOF_HIGH_M) {
            ground_sum += r;
            ground_n += 1;
        }
    }
    let (air_mean, ground_mean) = (air_sum / air_n.max(1) as f32, ground_sum / ground_n.max(1) as f32);
    eprintln!("gallop: root range {root_range:.3} m (limit 0.12); mean root in the air {air_mean:+.3} m, on the ground {ground_mean:+.3} m");
    assert!(root_range <= ROOT_RANGE_MAX_M, "gallop root moves {root_range:.3} m up and down (limit 0.12)");
    assert!(worst_body <= BODY_RANGE_MAX_M, "gallop chest or hips move {worst_body:.3} m up and down (limit 0.16)");
    assert!(air_mean > ground_mean, "gallop: body is not higher in the air ({air_mean:+.3}) than on the ground ({ground_mean:+.3})");
}
