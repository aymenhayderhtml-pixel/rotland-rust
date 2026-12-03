//! Clip choice and clip time for the horse models (pure, no GPU).

/// Clips that play once and hold their last frame.
const ONE_SHOT: [&str; 3] = ["rear", "hurt", "die"];

/// Fallback clip when the wanted one is missing.
const FALLBACK: &str = "idle";

/// True for clips that play once (`rear`, `hurt`, `die`).
pub fn is_one_shot(name: &str) -> bool {
    ONE_SHOT.contains(&name)
}

/// The clip to play: `wanted` if the model has it, else `idle`, else `None` (draw the rest pose).
pub fn pick_clip<'a>(names: &[String], wanted: &'a str) -> Option<&'a str> {
    let has = |n: &str| names.iter().any(|c| c == n);
    if has(wanted) {
        Some(wanted)
    } else if has(FALLBACK) {
        Some(FALLBACK)
    } else {
        None
    }
}

/// Time into a looping clip: the clock plus the horse's phase, wrapped to the clip length.
pub fn loop_time(clock: f32, duration: f32, phase: f32) -> f32 {
    if duration <= 0.0 {
        return 0.0;
    }
    (clock + phase * duration).rem_euclid(duration)
}

/// Time into a one-shot clip: starts at 0 and holds the last frame.
pub fn one_shot_time(clock: f32, duration: f32) -> f32 {
    clock.min(duration - 0.01).max(0.0)
}

/// Time into a clip for its kind: one-shot clips start at 0, looping clips wrap with the phase.
pub fn clip_time(name: &str, clock: f32, duration: f32, phase: f32) -> f32 {
    if is_one_shot(name) { one_shot_time(clock, duration) } else { loop_time(clock, duration, phase) }
}

/// Seconds the rear clip shows after the first bad hurt (the length of `rear`).
// new: DECISIONS 2026-12-03 (rear clip length from tools/blender/animals/horse_poses.py, R53-07)
const REAR_SECONDS: f32 = 0.9;

/// The clip a hurt or dead horse shows (R53-07), or None to keep the gait clip: `die` when dead,
/// `rear` in the first moments of a flee (the first bad hurt), `hurt` while the hurt cooldown runs,
/// `gallop` while it flees.
pub fn danger_clip(dead: bool, fleeing: bool, flee_s: f32, hurt_cd: f32) -> Option<&'static str> {
    if dead {
        Some("die")
    } else if fleeing && flee_s < REAR_SECONDS {
        Some("rear")
    } else if hurt_cd > 0.0 {
        Some("hurt")
    } else if fleeing {
        Some("gallop")
    } else {
        None
    }
}

/// Spreads horses over their loops: the phase is 0..1 from the horse's uid, so a herd does not move in step.
pub fn phase_of(uid: u64) -> f32 {
    // new: DECISIONS 2026-12-01 (golden-ratio spread of loop phases, no tuning value)
    (uid as f32 * 0.618_034).fract()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horse_world_clip_choice_falls_back_then_rest_pose() {
        let full: Vec<String> = ["idle", "walk", "die"].iter().map(|s| s.to_string()).collect();
        assert_eq!(pick_clip(&full, "walk"), Some("walk"));
        assert_eq!(pick_clip(&full, "gallop"), Some("idle"));
        let no_idle: Vec<String> = vec!["walk".to_string()];
        assert_eq!(pick_clip(&no_idle, "gallop"), None);
        assert_eq!(pick_clip(&[], "idle"), None);
    }

    #[test]
    fn horse_world_one_shot_holds_last_frame_and_loops_wrap() {
        assert!(is_one_shot("die") && !is_one_shot("walk"));
        assert_eq!(one_shot_time(0.2, 1.2), 0.2);
        assert!((one_shot_time(9.0, 1.2) - 1.19).abs() < 1e-5);
        assert!((loop_time(0.9, 1.0, 0.0) - 0.9).abs() < 1e-5);
        assert!((loop_time(0.9, 1.0, 0.5) - 0.4).abs() < 1e-5);
        assert_eq!(loop_time(3.0, 0.0, 0.5), 0.0);
    }

    #[test]
    fn horse_reactions_clip_follows_the_health() {
        assert_eq!(danger_clip(true, false, 0.0, 0.0), Some("die"));
        assert_eq!(danger_clip(false, true, 0.2, 0.0), Some("rear"), "first moments of a flee");
        assert_eq!(danger_clip(false, true, 3.0, 0.0), Some("gallop"));
        assert_eq!(danger_clip(false, false, 0.0, 0.5), Some("hurt"));
        assert_eq!(danger_clip(false, false, 0.0, 0.0), None, "healthy: keep the gait");
    }

    #[test]
    fn horse_world_herd_phases_differ_between_horses() {
        let a = phase_of(1001);
        let b = phase_of(1002);
        assert!((0.0..1.0).contains(&a) && (0.0..1.0).contains(&b));
        assert!((a - b).abs() > 0.1, "phases {a} and {b} too close");
    }
}
