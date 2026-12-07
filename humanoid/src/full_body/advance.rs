//! Helper stages of `FullBodyState::advance`.

use super::{FullBodyPhase, FullBodyState, FullBodyStep};

/// Advances the outgoing crossfade clip and drops it once its fade is done.
pub(super) fn advance_prev(state: &mut FullBodyState, dt: f32) {
    if let Some(p) = &mut state.prev {
        p.elapsed += dt;
        if p.duration > 0.0 {
            let next = p.clip_time + dt * p.speed;
            p.clip_time = if p.looping {
                next.rem_euclid(p.duration)
            } else {
                next.min(p.duration)
            };
        }
        if p.elapsed >= p.fade_duration {
            state.prev = None;
        }
    }
}

/// Advances the current clip time and returns the unclamped next time.
pub(super) fn advance_current_time(state: &mut FullBodyState, dt: f32) -> f32 {
    let raw_next_time = if dt > 0.0 {
        state.just_started = false;
        state.elapsed += dt;
        if state.phase == FullBodyPhase::Holding {
            state.clip_time
        } else {
            state.clip_time + dt * state.options.speed
        }
    } else {
        state.clip_time
    };

    if state.options.looping && state.duration > 0.0 {
        state.clip_time = raw_next_time.rem_euclid(state.duration);
    } else {
        state.clip_time = raw_next_time.min(state.duration);
    }
    raw_next_time
}

/// Applies an explicit stop fade-out, returning the step when one is active.
pub(super) fn apply_stop_fade(
    state: &mut FullBodyState,
    dt: f32,
    prev_time: f32,
    raw_next_time: f32,
    just_started: bool,
) -> Option<FullBodyStep> {
    if let Some(sf) = &mut state.stop_fade {
        sf.elapsed += dt;
        let frac = (sf.elapsed / sf.duration).clamp(0.0, 1.0);
        state.weight = (sf.start_weight * (1.0 - frac)).clamp(0.0, 1.0);
        state.phase = FullBodyPhase::FadingOut;
        let finished = sf.elapsed >= sf.duration;
        return Some(FullBodyStep {
            prev_time,
            raw_next_time,
            duration: state.duration,
            looping: state.options.looping,
            just_started,
            finished,
        });
    }
    None
}

/// Updates fade-in/out weight and phase for normal playback. Returns `finished`.
pub(super) fn update_playback_weight(state: &mut FullBodyState, dt: f32, raw_next_time: f32) -> bool {
    let in_w = if state.options.fade_in > 0.0 {
        let frac = (state.elapsed / state.options.fade_in).clamp(0.0, 1.0);
        (state.start_weight + (1.0 - state.start_weight) * frac).clamp(0.0, 1.0)
    } else {
        1.0
    };

    if state.options.looping {
        state.weight = in_w;
        state.phase = if state.options.fade_in > 0.0 && state.elapsed < state.options.fade_in && state.start_weight < 1.0 {
            FullBodyPhase::FadingIn
        } else {
            FullBodyPhase::Playing
        };
        false
    } else if state.options.hold_last {
        state.weight = in_w;
        if state.clip_time >= state.duration && state.duration > 0.0 {
            state.phase = FullBodyPhase::Holding;
        } else if state.options.fade_in > 0.0 && state.elapsed < state.options.fade_in && state.start_weight < 1.0 {
            state.phase = FullBodyPhase::FadingIn;
        } else {
            state.phase = FullBodyPhase::Playing;
        }
        false
    } else {
        let remaining = ((state.duration - raw_next_time) / state.options.speed).max(0.0);
        let out_w = if state.options.fade_out > 0.0 {
            (remaining / state.options.fade_out).clamp(0.0, 1.0)
        } else if raw_next_time < state.duration {
            1.0
        } else {
            0.0
        };
        state.weight = in_w.min(out_w).clamp(0.0, 1.0);
        let done = dt > 0.0 && raw_next_time >= state.duration;
        if state.options.fade_out > 0.0 && remaining < state.options.fade_out {
            state.phase = FullBodyPhase::FadingOut;
        } else if state.options.fade_in > 0.0 && state.elapsed < state.options.fade_in && state.start_weight < 1.0 {
            state.phase = FullBodyPhase::FadingIn;
        } else {
            state.phase = FullBodyPhase::Playing;
        }
        done
    }
}
