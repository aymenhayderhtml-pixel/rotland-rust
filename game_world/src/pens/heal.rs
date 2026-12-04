//! Heal per second for an animal standing in its pen. Pure: no game state.

/// Adds `per_second * dt` health, capped at `max`. A dead animal (hp <= 0) stays dead.
/// Negative or non-finite `dt` or `per_second` gives `hp` back unchanged.
pub fn pen_heal(hp: f32, max: f32, per_second: f32, dt: f32) -> f32 {
    let inputs_ok = per_second.is_finite() && per_second >= 0.0 && dt.is_finite() && dt >= 0.0;
    if !inputs_ok || hp.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return hp;
    }
    (hp + per_second * dt).min(max).max(hp)
}
