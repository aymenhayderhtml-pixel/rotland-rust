//! R51-05 rear and die: the rear lifts the body onto the hind legs; the die rolls it onto its side.

use super::glb::*;
use super::{max_pair_move, seq, FRONT_BEND_MAX_DEG, HIND_BEND_MIN_DEG, HOOF_HIGH_M, HOOF_LOW_M};

const REAR_TILT_MIN_DEG: f32 = 40.0; // new: DECISIONS 2026-12-01 (R51-05 rear: 40-45 deg at the top)
const REAR_TILT_MAX_DEG: f32 = 45.0; // new: DECISIONS 2026-12-01 (R51-05 rear: 40-45 deg at the top)
const REAR_HIPS_MIN_M: f32 = 0.95; // new: DECISIONS 2026-12-01 (R51-05 rear: hips at least 0.95 m high in every frame)
const REAR_KNEE_BEND_MIN_DEG: f32 = 60.0; // new: DECISIONS 2026-12-01 (R51-05 rear: each front knee bent 60 deg or more at the top)
const REAR_KNEE_DIFF_MIN_M: f32 = 0.02; // new: DECISIONS 2026-12-01 (R51-05 rear: one knee a little higher than the other)
const REAR_KNEE_DIFF_MAX_M: f32 = 0.25; // new: DECISIONS 2026-12-01 (R51-05 rear: one knee a little higher than the other)
const REAR_CHIN_MIN_DEG: f32 = -25.0; // new: DECISIONS 2026-12-01 (R51-05 rear: chin tucked, head pitched down 3-25 deg)
const REAR_CHIN_MAX_DEG: f32 = -3.0; // new: DECISIONS 2026-12-01 (R51-05 rear: chin tucked, head pitched down 3-25 deg)
const STANDING_TOL_M: f32 = 0.002; // new: DECISIONS 2026-12-01 (R51-05: rear starts and ends in the standing pose)
const DIE_SIDE_MIN_M: f32 = 0.10; // new: DECISIONS 2026-12-01 (R51-05 die: all four hooves on one side of the body)
// Lead decision 2026-12-01: the rig has no sideways neck bend, so the die cannot meet 5 cm for the neck
// and 45 cm for the hooves at once (see Worker notes). These two limits are the agreed values.
const DIE_HOOF_MAX_M: f32 = 0.50; // new: DECISIONS 2026-12-01 (R51-05 die: highest hoof 50 cm, lead decision; was 45)
const DIE_TOUCH_M: f32 = 0.05; // new: DECISIONS 2026-12-01 (R51-05 die: belly within 5 cm of the ground)
const DIE_NECK_TOUCH_M: f32 = 0.10; // new: DECISIONS 2026-12-01 (R51-05 die: neck and head within 10 cm, lead decision; was 5 cm)
const DIE_BEND_MIN_DEG: f32 = 10.0; // new: DECISIONS 2026-12-01 (R51-05 die: legs partly bent at the end)
const DIE_BEND_MAX_DEG: f32 = 110.0; // new: DECISIONS 2026-12-01 (R51-05 die: legs partly bent, not folded, at the end)

fn rest_points(coat: &str) -> Vec<(String, glam::Vec3)> {
    let g = load_glb(coat);
    skinned_points(&g, &pose_at(&g, &[], 0.0))
}

#[test]
fn horse_clip_rear_tilts_up_and_hips_stay_high() {
    let s = seq("bay", "rear");
    let tilt: Vec<f32> = s.poses.iter().map(|p| pitch_deg(&s.glb, p, "root")).collect();
    let top = tilt.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let hips = s.poses.iter().map(|p| node_pos(&s.glb, p, "hips").y).fold(f32::INFINITY, f32::min);
    eprintln!("rear: top tilt {top:.2} deg, lowest hips {hips:.3} m");
    assert!((REAR_TILT_MIN_DEG..=REAR_TILT_MAX_DEG).contains(&top), "rear tilts {top:.2} deg at the top (40-45)");
    assert!(hips >= REAR_HIPS_MIN_M, "rear hips drop to {hips:.3} m (limit 0.95)");
}

#[test]
fn horse_clip_rear_starts_and_ends_standing_with_front_hooves_down() {
    let s = seq("bay", "rear");
    let rest = rest_points("bay");
    let first = max_pair_move(&s.pts[0], &rest);
    let last = max_pair_move(&s.pts[s.pts.len() - 1], &rest);
    eprintln!("rear: start vs standing {first:.4} m, end vs standing {last:.4} m");
    assert!(first <= STANDING_TOL_M, "rear starts {first:.4} m from the standing pose");
    assert!(last <= STANDING_TOL_M, "rear ends {last:.4} m from the standing pose");
    for joint in ["paw_FL", "paw_FR"] {
        let (low, _) = hoof_at(s.pts.last().unwrap(), joint);
        assert!((HOOF_LOW_M..=HOOF_HIGH_M).contains(&low), "rear ends with {joint} at {low:.3} m");
    }
}

#[test]
fn horse_clip_rear_folds_the_forelegs_and_tucks_the_chin() {
    let s = seq("bay", "rear");
    let top_i = (0..s.poses.len())
        .max_by(|&a, &b| pitch_deg(&s.glb, &s.poses[a], "root").total_cmp(&pitch_deg(&s.glb, &s.poses[b], "root")))
        .unwrap();
    let p = &s.poses[top_i];
    let (kl, kr) = (pitch_deg(&s.glb, p, "lower_FL").abs(), pitch_deg(&s.glb, p, "lower_FR").abs());
    let diff = (node_pos(&s.glb, p, "lower_FL").y - node_pos(&s.glb, p, "lower_FR").y).abs();
    let chin = pitch_deg(&s.glb, p, "head");
    eprintln!("rear top: knee bend FL {kl:.1} FR {kr:.1} deg, knee height difference {diff:.3} m, head {chin:+.1} deg");
    assert!(kl >= REAR_KNEE_BEND_MIN_DEG && kr >= REAR_KNEE_BEND_MIN_DEG, "rear knees bend {kl:.1}/{kr:.1} deg (60+)");
    assert!((REAR_KNEE_DIFF_MIN_M..=REAR_KNEE_DIFF_MAX_M).contains(&diff), "rear knees differ by {diff:.3} m (2-25 cm)");
    assert!((REAR_CHIN_MIN_DEG..=REAR_CHIN_MAX_DEG).contains(&chin), "rear head pitch {chin:+.1} deg (chin tuck -25..-3)");
}

#[test]
fn horse_clip_die_ends_on_one_side_with_all_legs_together() {
    let s = seq("bay", "die");
    let p = &s.poses[s.poses.len() - 1];
    let pts = s.pts.last().unwrap();
    let hips_x = node_pos(&s.glb, p, "hips").x;
    let offs: Vec<f32> = LEGS_OF_DIE.iter().map(|l| sole_xyz(pts, l).x - hips_x).collect();
    let highest = LEGS_OF_DIE.iter().map(|l| hoof_at(pts, l).0).fold(0.0, f32::max);
    eprintln!("die end: hoof side offsets {offs:+.3?} m, highest hoof {highest:.3} m");
    let same = offs.iter().all(|&o| o > DIE_SIDE_MIN_M) || offs.iter().all(|&o| o < -DIE_SIDE_MIN_M);
    assert!(same, "die hooves are not all on one side of the body: {offs:?}");
    assert!(highest <= DIE_HOOF_MAX_M, "die hoof {highest:.3} m high (limit 0.45)");
}

const LEGS_OF_DIE: [&str; 4] = ["paw_FL", "paw_FR", "paw_BL", "paw_BR"];

#[test]
fn horse_clip_die_neck_head_and_belly_touch_the_ground() {
    let s = seq("bay", "die");
    let pts = s.pts.last().unwrap();
    let head = lowest_of(pts, &["neck", "head", "jaw"]);
    let belly = lowest_of(pts, &["spine", "chest", "hips"]);
    eprintln!("die end: lowest neck/head {head:.3} m, lowest belly {belly:.3} m");
    assert!(head <= DIE_NECK_TOUCH_M, "die neck/head {head:.3} m above the ground (10 cm)");
    assert!(belly <= DIE_TOUCH_M, "die belly {belly:.3} m above the ground (5 cm)");
}

#[test]
fn horse_clip_die_legs_are_partly_bent_at_the_end() {
    let s = seq("bay", "die");
    let p = &s.poses[s.poses.len() - 1];
    let bend = LEGS_OF_DIE
        .iter()
        .map(|l| pitch_deg(&s.glb, p, &format!("lower_{}", &l[4..])).abs())
        .fold(0.0, f32::max);
    eprintln!("die end: largest lower-leg bend {bend:.1} deg");
    assert!((DIE_BEND_MIN_DEG..=DIE_BEND_MAX_DEG).contains(&bend), "die legs bend {bend:.1} deg (partly bent: 10-110)");
}

// ---- R51-05 second rework: rear leg shape (side view) ----
const HOCK_MIN_M: f32 = 0.38; // new: DECISIONS 2026-12-01 (R51-05 rear: both hocks at least 38 cm high)
const CANNON_MAX_DEG: f32 = 40.0; // new: DECISIONS 2026-12-01 (R51-05 rear: cannons within 40 deg of vertical)
const TOP_HIPS_BEHIND_MAX_M: f32 = 0.25; // new: DECISIONS 2026-12-01 (R51-05 rear: hips at most 25 cm behind the hind hooves at the top)
const TOP_HIPS_AHEAD_MAX_M: f32 = 0.15; // new: DECISIONS 2026-12-01 (R51-05 rear: hips at most 15 cm ahead of the hind hooves at the top)

#[test]
fn horse_clip_rear_hocks_stay_high_and_cannons_upright() {
    let s = seq("bay", "rear");
    let mut lowest_hock = f32::INFINITY;
    let mut worst_cannon = 0.0f32;
    for p in &s.poses {
        for (hock, paw) in [("lower_BL", "paw_BL"), ("lower_BR", "paw_BR")] {
            lowest_hock = lowest_hock.min(node_pos(&s.glb, p, hock).y);
            worst_cannon = worst_cannon.max(from_vertical_deg(side(node_pos(&s.glb, p, hock)), side(node_pos(&s.glb, p, paw))));
        }
    }
    eprintln!("rear: lowest hock {lowest_hock:.3} m, largest cannon angle from vertical {worst_cannon:.1} deg");
    assert!(lowest_hock >= HOCK_MIN_M, "rear hock drops to {lowest_hock:.3} m (38 cm)");
    assert!(worst_cannon <= CANNON_MAX_DEG, "rear cannon tilts {worst_cannon:.1} deg from vertical (40)");
}

#[test]
fn horse_clip_rear_hips_sit_over_the_hind_hooves_at_the_top() {
    let s = seq("bay", "rear");
    let top_i = (0..s.poses.len())
        .max_by(|&a, &b| pitch_deg(&s.glb, &s.poses[a], "root").total_cmp(&pitch_deg(&s.glb, &s.poses[b], "root")))
        .unwrap();
    let hips = side(node_pos(&s.glb, &s.poses[top_i], "hips")).0;
    let hooves = (sole_xyz(&s.pts[top_i], "paw_BL").z + sole_xyz(&s.pts[top_i], "paw_BR").z) / 2.0;
    let rel = hips - (-hooves); // hips forward minus hind hooves forward
    eprintln!("rear top: hips {rel:+.3} m forward of the hind hooves (-0.25 .. +0.15)");
    assert!((-TOP_HIPS_BEHIND_MAX_M..=TOP_HIPS_AHEAD_MAX_M).contains(&rel), "rear top hips {rel:+.3} m from the hind hooves (-0.25..+0.15)");
}

#[test]
fn horse_clip_die_knees_fold_back_and_hocks_fold_forward() {
    // The die rolls the body, so the side view can't show the legs. Each lower bone is compared with its
    // rest pose about its own X axis: a front knee may only fold back (at most +2 deg), a hock may only
    // fold forward (at least -2 deg). Die is the only clip checked this way.
    let s = seq("bay", "die");
    let (mut worst_front, mut worst_hind) = (f32::NEG_INFINITY, f32::INFINITY);
    let (mut at_front, mut at_hind) = (0usize, 0usize);
    for (i, p) in s.poses.iter().enumerate() {
        for leg in ["FL", "FR"] {
            let b = local_bend_deg(&s.glb, p, &format!("lower_{leg}"));
            if b > worst_front {
                worst_front = b;
                at_front = i;
            }
        }
        for leg in ["BL", "BR"] {
            let b = local_bend_deg(&s.glb, p, &format!("lower_{leg}"));
            if b < worst_hind {
                worst_hind = b;
                at_hind = i;
            }
        }
    }
    eprintln!("die bend vs rest: front knee max {worst_front:+.1} (frame {at_front}), hock min {worst_hind:+.1} (frame {at_hind})");
    assert!(worst_front <= FRONT_BEND_MAX_DEG, "die front knee folds forward {worst_front:+.1} deg at frame {at_front} (limit +2)");
    assert!(worst_hind >= HIND_BEND_MIN_DEG, "die hock folds backward {worst_hind:+.1} deg at frame {at_hind} (limit -2)");
}
