//! Keeps living herd-mates `min_spacing_m` apart. When a frame's moves would bring two horses
//! closer than that, both horses stay where they started this frame (their turn is kept).
//! Nothing is pushed, so no horse ever moves farther than its own AI step allows (the speed limit)
//! and no horse is ever pushed into a blocked spot.

use glam::Vec3;

use super::{WildHorse, WildHorseState};
use super::motion::flat;

/// Cancels this frame's move for horses that would end up closer than `min_spacing_m`.
/// `starts` holds each living member's `(index into horses, position at frame start)`.
/// Start positions must already respect the spacing, which spawning and this function guarantee.
pub(super) fn cancel_crowding_moves(horses: &mut [WildHorse], starts: &[(usize, Vec3)], min_spacing_m: f32) {
    if min_spacing_m <= 0.0 || starts.len() < 2 {
        return;
    }
    let min_sq = min_spacing_m * min_spacing_m;
    // Each pass reverts at least one moved horse, so the loop ends after at most `starts.len()` passes.
    loop {
        let mut reverted = false;
        for i in 0..starts.len() {
            for j in (i + 1)..starts.len() {
                let (ia, sa) = starts[i];
                let (ib, sb) = starts[j];
                let gap = flat(horses[ia].position - horses[ib].position);
                if gap.length_squared() >= min_sq {
                    continue;
                }
                for (idx, start) in [(ia, sa), (ib, sb)] {
                    if horses[idx].position != start {
                        revert_move(&mut horses[idx], start);
                        reverted = true;
                    }
                }
            }
        }
        if !reverted {
            break;
        }
    }
}

/// Puts a horse back at its frame-start spot and stops it for this frame.
fn revert_move(horse: &mut WildHorse, start: Vec3) {
    horse.position = start;
    horse.speed = 0.0;
    if horse.state == WildHorseState::Wander {
        // Pick a new wander target next frame, so two wanderers facing each other don't stall forever.
        horse.ai.has_wander = false;
    }
    if horse.ai.hurt_timer <= 0.0 && !matches!(horse.clip.as_str(), "hurt" | "die") {
        horse.clip = "idle".to_string();
    }
}
