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
        assert!(best >= GALLOP_REACH_M, "gallop hind {leg} reaches only {best:.3} m (limit 0.60)");
    }
}

#[test]
fn horse_clip_gallop_has_a_stretched_and_a_gathered_moment_in_the_air() {
    let s = seq("bay", "gallop");
    let all_air = |i: usize| LEGS_NAMES.iter().all(|l| in_air(hoof_at(&s.pts[i], l).0));
    // forward reach of each leg from its joint: front = forward (-z), hind = backward (+z)
    let fwd = |i: usize, leg: &str, joint: &str| {
        let f = -sole_xyz(&s.pts[i], leg).z + node_pos(&s.glb, &s.poses[i], joint).z;
        if joint.starts_with("upper_F") { f } else { -f }
    };
    let stretched = (0..s.pts.len()).any(|i| all_air(i) && fwd(i, "paw_FL", "upper_FL") >= 0.5 && fwd(i, "paw_BL", "upper_BL") >= 0.5);
    // one leg at a time: a 4-beat gallop's beats are 5 cm apart in time, so no single frame holds all
    // four tucked; each leg must be within 45 cm of its joint at some frame in the air.
    let gathered = [("paw_FL", "upper_FL"), ("paw_FR", "upper_FR"), ("paw_BL", "upper_BL"), ("paw_BR", "upper_BR")]
        .iter()
        .all(|(leg, joint)| {
            (0..s.pts.len()).any(|i| {
                in_air(hoof_at(&s.pts[i], leg).0)
                    && (sole_xyz(&s.pts[i], leg) - node_pos(&s.glb, &s.poses[i], joint)).length() <= 0.45
            })
        });
    assert!(stretched, "gallop has no frame with all hooves in the air and front and hind stretched 0.5 m");
    assert!(gathered, "gallop: some leg never tucks within 45 cm of its joint while in the air");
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
