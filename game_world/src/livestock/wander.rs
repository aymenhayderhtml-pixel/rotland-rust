//! Wild animal roaming rules: pick a wander spot, walk toward it, hop while walking, and lure.
//! Pure functions on flat (x, z) metres; the frame code in `rotland` moves the animals.

use glam::Vec2;

/// A wander spot inside a circle of `radius` around `home`. `roll_angle` and `roll_dist` are
/// random values in 0..1 (the distance is square-rooted so spots spread evenly over the disc).
pub fn wander_target(home: Vec2, radius: f32, roll_angle: f32, roll_dist: f32) -> Vec2 {
    let angle = roll_angle.clamp(0.0, 1.0) * std::f32::consts::TAU;
    let dist = radius.max(0.0) * roll_dist.clamp(0.0, 1.0).sqrt();
    home + Vec2::new(angle.cos(), angle.sin()) * dist
}

/// Moves `pos` toward `target` by at most `speed * dt`. Lands exactly on the target when close.
pub fn step_toward(pos: Vec2, target: Vec2, speed: f32, dt: f32) -> Vec2 {
    let delta = target - pos;
    let len = delta.length();
    let max_step = speed.max(0.0) * dt.max(0.0);
    if !len.is_finite() || len <= max_step {
        return if len.is_finite() { target } else { pos };
    }
    pos + delta / len * max_step
}

/// Height above the ground of a hop at time `t` (seconds). Always 0..=`height`.
pub fn hop_height(t: f32, period: f32, height: f32) -> f32 {
    if !t.is_finite() || period <= 0.0 || height <= 0.0 {
        return 0.0;
    }
    let phase = (t / period).fract().abs();
    height * (phase * std::f32::consts::PI).sin().abs()
}

/// True when food in hand is close enough to lure an animal.
pub fn lure_in_range(dist_m: f32, range_m: f32) -> bool {
    dist_m.is_finite() && dist_m >= 0.0 && dist_m <= range_m
}

/// Height offset of the small idle bob of one animal at `clock` seconds:
/// rabbits hop up, chickens dip to peck, goats sway gently.
pub fn idle_bob(species: &str, clock: f32, hop_height_m: f32, hop_period_s: f32) -> f32 {
    let hop = hop_height(clock, hop_period_s, hop_height_m);
    match species {
        "rabbit" => hop,
        // new: DECISIONS 2026-12-11 (a peck dips half a hop at twice the hop rate; the goat bob is a quarter hop)
        "chicken" => -hop_height(clock * 2.0, hop_period_s, hop_height_m) * 0.5,
        _ => hop * 0.25,
    }
}
