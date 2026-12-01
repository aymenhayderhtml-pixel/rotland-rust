//! R51-05: the horse clips, read straight from the exported .glb files (see glb.rs).
//! Hooves are checked on the skinned mesh (every vertex skinned to the paw bone), not on the bone alone.

mod glb;
mod graze;
mod gait;
mod rear_die;

use glam::Vec3;
use glb::*;

const CLIPS: [(&str, f32, bool); 8] = [
    ("idle", 2.0, true),
    ("graze", 3.0, true),
    ("walk", 1.0, true),
    ("trot", 0.7, true),
    ("gallop", 0.5, true),
    ("rear", 0.9, false),
    ("hurt", 0.5, false),
    ("die", 1.2, false),
];
const DUR_TOL_S: f32 = 0.02; // new: DECISIONS 2026-12-01 (R51-05: GLB length within 0.02 s of the table)
const LOOP_TOL: f32 = 2e-3; // new: DECISIONS 2026-12-01 (R51-05: first and last pose match)
const SPINE_CHEST_MAX_DEG: f32 = 3.0; // new: DECISIONS 2026-12-01 (R51-01 spine bend limit, 3 deg per joint)
const HOOF_LOW_M: f32 = -0.02; // new: DECISIONS 2026-12-01 (R51-05 mesh tolerance under the ground)
const HOOF_HIGH_M: f32 = 0.03; // new: DECISIONS 2026-12-01 (R51-05 planted hoof tolerance above the ground)
const TOUCH_M: f32 = 0.005; // new: DECISIONS 2026-12-01 (R51-05: a hoof within 5 mm of the ground is in stance)
const SLIDE_MAX_M: f32 = 0.10; // new: DECISIONS 2026-12-01 (R51-05: slide less than 0.10 m per stance)
const GRAZE_MUZZLE_MAX_M: f32 = 0.05; // new: DECISIONS 2026-12-01 (R51-05: muzzle within about 5 cm of the grass)
const WALK_SPEED: f32 = 1.6; // data: horse.json walkSpeedMps
const TROT_SPEED: f32 = 4.0; // data: horse.json trotSpeedMps
const LEGS: [&str; 4] = ["paw_FL", "paw_FR", "paw_BL", "paw_BR"];

/// One clip of one coat: every frame's pose and skinned points.
pub struct Seq {
    pub glb: Glb,
    pub times: Vec<f32>,
    pub poses: Vec<glb::Pose>,
    pub pts: Vec<Vec<(String, Vec3)>>,
}

pub fn seq(coat: &str, clip: &'static str) -> Seq {
    let glb = load_glb(coat);
    let len = CLIPS.iter().find(|c| c.0 == clip).expect("known clip").1;
    let tr = tracks(&glb, clip);
    let times = frame_times(len);
    let poses: Vec<glb::Pose> = times.iter().map(|&t| pose_at(&glb, &tr, t)).collect();
    let pts = poses.iter().map(|p| skinned_points(&glb, p)).collect();
    Seq { glb, times, poses, pts }
}

pub fn max_pair_move(a: &[(String, Vec3)], b: &[(String, Vec3)]) -> f32 {
    a.iter().zip(b).map(|((_, p), (_, q))| (*p - *q).length()).fold(0.0, f32::max)
}

#[test]
fn horse_clip_every_glb_has_all_clips_and_saddle() {
    for coat in COATS {
        let glb = load_glb(coat);
        let names: Vec<&str> = glb.json["animations"].as_array().unwrap().iter().filter_map(|a| a["name"].as_str()).collect();
        for (clip, _, _) in CLIPS {
            assert!(names.contains(&clip), "horse_{coat}.glb has no {clip} clip");
        }
        let joints: Vec<&str> = glb.json["skins"][0]["joints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|j| glb.json["nodes"][j.as_u64().unwrap() as usize]["name"].as_str().unwrap())
            .collect();
        assert!(joints.contains(&"saddle"), "horse_{coat}.glb has no saddle joint");
    }
}

#[test]
fn horse_clip_lengths_are_not_scaled() {
    for coat in COATS {
        let glb = load_glb(coat);
        for (clip, len, _) in CLIPS {
            let end = clip_length(&glb, clip);
            assert!((end - len).abs() <= DUR_TOL_S, "horse_{coat} {clip}: {end:.3} s, table {len} s");
        }
    }
}

#[test]
fn horse_clip_loops_close_on_the_same_pose() {
    for coat in COATS {
        let glb = load_glb(coat);
        for (clip, len, looping) in CLIPS {
            if !looping {
                continue;
            }
            let tr = tracks(&glb, clip);
            let a = pose_at(&glb, &tr, 0.0);
            let b = pose_at(&glb, &tr, len);
            for (i, (x, y)) in a.world.iter().zip(&b.world).enumerate() {
                let diff = x.to_cols_array().iter().zip(y.to_cols_array()).map(|(p, q)| (p - q).abs()).fold(0.0, f32::max);
                assert!(diff <= LOOP_TOL, "horse_{coat} {clip} node {i} first/last differ by {diff}");
            }
        }
    }
}

#[test]
fn horse_clip_loops_move_smoothly_across_the_wrap() {
    // Frames 0..n-1 with frame n-1 equal to frame 0. Compare each neighbouring pair of skinned points.
    for coat in COATS {
        for (clip, _, looping) in CLIPS {
            if !looping {
                continue;
            }
            let s = seq(coat, clip);
            let n = s.pts.len();
            let moves: Vec<f32> = (0..n - 1).map(|k| max_pair_move(&s.pts[k], &s.pts[k + 1])).collect();
            let wrap = [moves[n - 2], moves[0]];
            let wrap_max = wrap.iter().copied().fold(0.0, f32::max);
            let others = moves[1..n - 2].iter().copied().fold(0.0, f32::max);
            if clip == "idle" || clip == "graze" {
                let worst = moves.iter().copied().fold(0.0, f32::max);
                assert!(worst <= 0.02, "horse_{coat} {clip}: a point moves {worst:.4} m in one frame (limit 0.02)");
            } else {
                assert!(
                    wrap_max <= 1.25 * others,
                    "horse_{coat} {clip}: wrap move {wrap_max:.4} m vs {others:.4} m elsewhere (limit 1.25x)"
                );
            }
        }
    }
}

#[test]
fn horse_clip_spine_and_chest_pitch_within_limit() {
    for coat in COATS {
        for (clip, _, _) in CLIPS {
            let s = seq(coat, clip);
            for joint in ["spine", "chest"] {
                let p = s.poses.iter().map(|q| pitch_deg(&s.glb, q, joint).abs()).fold(0.0, f32::max);
                assert!(p <= SPINE_CHEST_MAX_DEG + 0.05, "horse_{coat} {clip} {joint} pitches {p:.2} deg");
            }
        }
    }
}

#[test]
fn horse_clip_walk_and_trot_hooves_stand_and_do_not_slide() {
    for (clip, speed) in [("walk", WALK_SPEED), ("trot", TROT_SPEED)] {
        let s = seq("bay", clip);
        for joint in LEGS {
            let hoof: Vec<(f32, f32)> = s.pts.iter().map(|p| hoof_at(p, joint)).collect();
            let planted: Vec<bool> = hoof.iter().map(|h| h.0 <= TOUCH_M).collect();
            for (i, &(low, _)) in hoof.iter().enumerate() {
                if planted[i] {
                    assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "{clip} {joint} frame {i}: planted at {low:.3} m");
                }
            }
            let mut i = 0;
            while i < s.times.len() {
                if !planted[i] {
                    i += 1;
                    continue;
                }
                let start = i;
                while i + 1 < s.times.len() && planted[i + 1] {
                    i += 1;
                }
                if i > start {
                    let dt = s.times[i] - s.times[start];
                    let moved = hoof[i].1 - hoof[start].1;
                    let slide = (moved + speed * dt).abs();
                    assert!(slide < SLIDE_MAX_M, "{clip} {joint}: stance {:.2}-{:.2} s slides {slide:.3} m", s.times[start], s.times[i]);
                }
                i += 1;
            }
        }
    }
}

#[test]
fn horse_clip_gallop_hooves_touch_once_per_stride_and_never_sink() {
    let s = seq("bay", "gallop");
    for joint in LEGS {
        let low: Vec<f32> = s.pts.iter().map(|p| hoof_at(p, joint).0).collect();
        assert!(low.iter().all(|&h| h >= HOOF_LOW_M), "gallop {joint} sinks below the ground");
        // one stride = frames 0..n-1 (the last frame repeats frame 0); count touchdowns around the loop
        let stride = &low[..low.len() - 1];
        let touches = (0..stride.len())
            .filter(|&i| stride[i] > HOOF_HIGH_M && stride[(i + 1) % stride.len()] <= HOOF_HIGH_M)
            .count();
        assert_eq!(touches, 1, "gallop {joint} touches the ground {touches} times per stride");
    }
}

#[test]
fn horse_clip_rear_keeps_both_hind_hooves_planted() {
    let s = seq("bay", "rear");
    for (i, p) in s.pts.iter().enumerate() {
        for joint in ["paw_BL", "paw_BR"] {
            let (low, _) = hoof_at(p, joint);
            assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "rear {joint} at {low:.3} m at {:.2} s", s.times[i]);
        }
    }
}

#[test]
fn horse_clip_graze_muzzle_reaches_the_grass_and_never_below() {
    let s = seq("bay", "graze");
    let lowest = s.pts.iter().map(|p| lowest_of(p, &["head", "jaw"])).fold(f32::INFINITY, f32::min);
    assert!(lowest >= HOOF_LOW_M, "graze muzzle sinks to {lowest:.3} m");
    assert!(lowest <= GRAZE_MUZZLE_MAX_M, "graze muzzle stays {lowest:.3} m above the grass");
}

#[test]
fn horse_clip_die_lies_on_the_ground_and_never_sinks() {
    let s = seq("bay", "die");
    let mut last_low = 0.0;
    for (i, p) in s.pts.iter().enumerate() {
        let low = p.iter().map(|(_, v)| v.y).fold(f32::INFINITY, f32::min);
        assert!(low >= HOOF_LOW_M, "die sinks to {low:.3} m at {:.2} s", s.times[i]);
        last_low = low;
    }
    assert!(last_low <= HOOF_HIGH_M, "die ends {last_low:.3} m above the ground");
}

pub const FRONT_BEND_MAX_DEG: f32 = 2.0; // new: DECISIONS 2026-12-01 (R51-05 signed bend: a front knee only folds back; rest -2.7, limit +2)
pub const HIND_BEND_MIN_DEG: f32 = -2.0; // new: DECISIONS 2026-12-01 (R51-05 signed bend: a hock keeps the cannon forward; rest +24.7, limit -2)

/// Signed bend (side view) of the four legs, for one pose: (front FL, front FR, hind BL, hind BR).
pub fn leg_bends(s_glb: &Glb, p: &glb::Pose) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for (k, leg) in ["FL", "FR", "BL", "BR"].iter().enumerate() {
        let joint = side(node_pos(s_glb, p, &format!("upper_{leg}")));
        let knee = side(node_pos(s_glb, p, &format!("lower_{leg}")));
        let paw = side(node_pos(s_glb, p, &format!("paw_{leg}")));
        out[k] = signed_bend_deg(joint, knee, paw);
    }
    out
}

#[test]
fn horse_clip_knees_fold_back_and_hocks_fold_forward_in_every_frame() {
    // Signed bend per leg: front knees at most +2 deg (they fold back), hocks at least -2 deg (cannon forward).
    // Die is checked separately (its legs roll, so the side view cannot show it).
    let mut failures: Vec<String> = Vec::new();
    for coat in COATS {
        for (clip, _, _) in CLIPS {
            if clip == "die" {
                continue;
            }
            let s = seq(coat, clip);
            let mut worst = [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY];
            let mut frame = [0usize; 4];
            for (i, p) in s.poses.iter().enumerate() {
                let b = leg_bends(&s.glb, p);
                for k in 0..2 {
                    if b[k] > worst[k] {
                        worst[k] = b[k];
                        frame[k] = i;
                    }
                }
                for k in 2..4 {
                    if b[k] < worst[k] {
                        worst[k] = b[k];
                        frame[k] = i;
                    }
                }
            }
            eprintln!(
                "bend horse_{coat} {clip}: FL max {:+.1} (frame {}), FR max {:+.1} (frame {}), BL min {:+.1} (frame {}), BR min {:+.1} (frame {})",
                worst[0], frame[0], worst[1], frame[1], worst[2], frame[2], worst[3], frame[3]
            );
            if worst[0] > FRONT_BEND_MAX_DEG || worst[1] > FRONT_BEND_MAX_DEG {
                failures.push(format!("horse_{coat} {clip}: a front knee folds forward (FL {:+.1}, FR {:+.1} deg, limit +2)", worst[0], worst[1]));
            }
            if worst[2] < HIND_BEND_MIN_DEG || worst[3] < HIND_BEND_MIN_DEG {
                failures.push(format!("horse_{coat} {clip}: a hock folds backward (BL {:+.1}, BR {:+.1} deg, limit -2)", worst[2], worst[3]));
            }
        }
    }
    assert!(failures.is_empty(), "wrong-way bends:\n{}", failures.join("\n"));
}
