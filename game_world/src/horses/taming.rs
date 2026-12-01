//! Pure wild-horse taming, feeding, calm approach, and scare rules.

use glam::Vec3;

use game_core::items::Inventory;

use super::config::HorseConfig;
use super::state::{TameOutcome, WildTameState};

/// Applies a scare event to a wild horse.
///
/// Trust is deducted only once per scare window (`fleeSeconds + calmDownSec`).
/// Subsequent scares while already spooked only refresh `spook_timer` and interrupt eating.
pub fn scare(
    state: &mut WildTameState,
    loss: f32,
    dist: f32,
    cfg: &HorseConfig,
) -> TameOutcome {
    if !state.spooked {
        state.trust = (state.trust - loss).clamp(0.0, 100.0);
        state.spooked = true;
    }
    state.eat_timer = 0.0;
    state.spook_timer = cfg.flee_seconds + cfg.calm_down_sec;
    TameOutcome::Spooked {
        rear: dist <= cfg.rear_range_m,
        trust: state.trust,
    }
}

/// Applies gunshot scare directly when a shot hits or passes near a wild horse.
///
/// Call this BEFORE `tame_tick` on the frame of a gunshot so the shot's noise in
/// `noises` refreshes the timer without deducting `scare_trust_loss` on top of `shot_trust_loss`.
pub fn apply_shot_scare(
    state: &mut WildTameState,
    dist: f32,
    cfg: &HorseConfig,
) -> TameOutcome {
    scare(state, cfg.shot_trust_loss, dist, cfg)
}

/// Attempts to feed one accepted food item (`apple`, `carrot`, `wheat`) from `bag` to a wild horse.
///
/// Feeding remains allowed after `feeds_needed` is reached so a scared horse can always be won back.
pub fn try_feed(
    state: &mut WildTameState,
    dist: f32,
    bag: &mut Inventory,
    cfg: &HorseConfig,
) -> Result<String, &'static str> {
    if dist > cfg.feed_range_m {
        return Err("Too far to feed horse");
    }
    if state.spooked {
        return Err("Horse is spooked");
    }
    if state.eat_timer > 0.0 {
        return Err("Horse is still eating");
    }
    if state.feed_cooldown > 0.0 {
        return Err("Horse is not ready for food yet");
    }

    let Some(item_id) = cfg.food_items.iter().find(|id| bag.has(id, 1)).cloned() else {
        return Err("No horse food in bag");
    };
    if !bag.remove(&item_id, 1) {
        return Err("No horse food in bag");
    }

    state.feeds += 1;
    state.eat_timer = cfg.eat_seconds;
    state.feed_cooldown = cfg.feed_cooldown_sec;
    state.trust = (state.trust + cfg.feed_trust_gain).clamp(0.0, 100.0);
    Ok(item_id)
}

/// Advances one simulation step of wild-horse taming: timers, scares, calm approach trust, and completion.
#[allow(clippy::too_many_arguments)]
pub fn tame_tick(
    state: &mut WildTameState,
    horse_pos: Vec3,
    player_pos: Vec3,
    crouching: bool,
    sprinting: bool,
    speed: f32,
    noises: &[(Vec3, f32)],
    dt: f32,
    cfg: &HorseConfig,
) -> TameOutcome {
    let dt = dt.max(0.0);

    // Eat pause runs first; feed cooldown only starts ticking down after eating ends.
    if state.eat_timer > 0.0 {
        let used = dt.min(state.eat_timer);
        state.eat_timer = (state.eat_timer - used).max(0.0);
        let leftover = dt - used;
        if state.eat_timer <= 0.0 && leftover > 0.0 && state.feed_cooldown > 0.0 {
            state.feed_cooldown = (state.feed_cooldown - leftover).max(0.0);
        }
    } else if state.feed_cooldown > 0.0 {
        state.feed_cooldown = (state.feed_cooldown - dt).max(0.0);
    }

    if state.spook_timer > 0.0 {
        state.spook_timer = (state.spook_timer - dt).max(0.0);
        if state.spook_timer <= 0.0 {
            state.spooked = false;
        }
    } else if state.spooked {
        state.spooked = false;
    }

    let dist = horse_pos.distance(player_pos);

    // Scares are checked even while the horse is eating.
    if sprinting && speed > cfg.sprint_threshold_mps && dist <= cfg.scare_sprint_range_m {
        return scare(state, cfg.scare_trust_loss, dist, cfg);
    }
    if noises.iter().any(|&(noise_pos, radius)| {
        radius >= cfg.loud_noise_min_radius_m && horse_pos.distance(noise_pos) <= radius
    }) {
        return scare(state, cfg.scare_trust_loss, dist, cfg);
    }

    if state.eat_timer > 0.0 {
        return TameOutcome::Eating;
    }

    // Calm approach builds trust up to calm_trust_max in total.
    if !state.spooked && !sprinting && dist <= cfg.approach_range_m {
        let rate = if crouching {
            cfg.crouch_trust_per_sec
        } else {
            cfg.walk_trust_per_sec
        };
        let calm_room = (cfg.calm_trust_max - state.calm_trust).max(0.0);
        let trust_room = (100.0 - state.trust).max(0.0);
        let gain = (rate * dt).min(calm_room).min(trust_room);
        if gain > 0.0 {
            state.calm_trust = (state.calm_trust + gain).min(cfg.calm_trust_max);
            state.trust = (state.trust + gain).clamp(0.0, 100.0);
            if state.trust >= 100.0 - 1e-4 {
                state.trust = 100.0;
            }
        }
    }

    if !state.spooked && state.feeds >= cfg.feeds_needed && state.trust >= 100.0 {
        return TameOutcome::Tamed;
    }

    TameOutcome::None
}
