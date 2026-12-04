//! R59-07: the player holds E beside a downed recruit to revive it. This file holds the hold timer;
//! the prompt and the squad call live in `frame_world/recruit_revive_prompt.rs`.

/// Advances the revive hold on one downed recruit. Returns the recruit's id once `need` seconds are
/// held (the hold then clears). Letting go, or looking at another recruit, starts the hold from zero.
pub(super) fn advance_hold(
    hold: &mut Option<(String, f32)>,
    id: &str,
    held: bool,
    dt: f32,
    need: f32,
) -> Option<String> {
    if !held {
        *hold = None;
        return None;
    }
    let before = match hold.take() {
        Some((prev, secs)) if prev == id => secs,
        _ => 0.0,
    };
    let elapsed = before + dt.max(0.0);
    if elapsed >= need {
        return Some(id.to_string());
    }
    *hold = Some((id.to_string(), elapsed));
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::guild::companion::CompanionConfig;
    use game::DownedConfig;

    #[test]
    fn revive_wiring_hold_completes_after_revive_seconds() {
        let need = DownedConfig::from_repo()
            .expect("data/downed.json should load")
            .revive_seconds;
        assert!((need - 4.0).abs() < 1e-4);

        let mut hold = None;
        let mut done_at = None;
        for frame in 1..=20 {
            if advance_hold(&mut hold, "r1", true, 0.5, need).is_some() {
                done_at = Some(frame);
                break;
            }
        }
        assert_eq!(done_at, Some(8), "8 frames of 0.5 s make 4.0 s");
        assert!(hold.is_none(), "a finished hold clears");
    }

    #[test]
    fn revive_wiring_release_or_new_target_restarts_the_hold() {
        let need = 1.0;
        let mut hold = None;
        assert!(advance_hold(&mut hold, "r1", true, 0.6, need).is_none());
        assert!(advance_hold(&mut hold, "r1", false, 0.6, need).is_none());
        assert!(hold.is_none(), "letting go clears the hold");
        assert!(advance_hold(&mut hold, "r1", true, 0.6, need).is_none());
        // Looking at a different recruit starts again from zero.
        assert!(advance_hold(&mut hold, "r2", true, 0.6, need).is_none());
        assert!(advance_hold(&mut hold, "r2", true, 0.6, need).is_some());
    }

    #[test]
    fn revive_wiring_reach_comes_from_companions_data() {
        let cfg = CompanionConfig::from_repo().expect("data/companions.json should load");
        assert!((cfg.recruit_revive_reach_m - 2.5).abs() < 1e-4);
    }
}
