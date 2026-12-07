//! Closed-form damped-spring recoil and per-bone pitch application.

use glam::Quat;

use super::{APPLY_EPS, HALF, PITCH_SIGN, SPRING_CRIT_EPS, TWO};
use crate::pose_buffer::LocalTransform;

pub(super) fn apply_pitch_x(local: &mut [LocalTransform], joint: Option<usize>, angle_rad: f32) {
    if angle_rad.abs() <= APPLY_EPS {
        return;
    }
    if let Some(idx) = joint
        && idx < local.len()
    {
        let rot = Quat::from_rotation_x(PITCH_SIGN * angle_rad);
        local[idx].1 = (rot * local[idx].1).normalize(); // moved: humanoid/src/aim.rs
    }
}

/// Exact analytical step for a damped harmonic oscillator `x'' + c x' + k x = 0`.
/// Unconditionally stable and frame-rate independent for all `dt > 0`.
pub(super) fn step_spring_exact(x0: f32, v0: f32, stiffness: f32, damping: f32, dt: f32) -> (f32, f32) {
    if !stiffness.is_finite() || stiffness <= 0.0 {
        return (0.0, 0.0);
    }
    let c = if damping.is_finite() { damping.max(0.0) } else { 0.0 };
    let alpha = c * HALF;
    let disc = alpha * alpha - stiffness;

    if disc < -SPRING_CRIT_EPS {
        let omega = (-disc).sqrt();
        let decay = (-alpha * dt).exp();
        let (s, co) = (omega * dt).sin_cos();
        let b = (v0 + alpha * x0) / omega;
        let x = decay * (x0 * co + b * s);
        let v = decay * ((b * omega - x0 * alpha) * co - (x0 * omega + b * alpha) * s);
        (x, v)
    } else if disc <= SPRING_CRIT_EPS {
        let decay = (-alpha * dt).exp();
        let b = v0 + alpha * x0;
        let x = decay * (x0 + b * dt);
        let v = decay * (b - alpha * (x0 + b * dt));
        (x, v)
    } else {
        let gamma = disc.sqrt();
        let r1 = -alpha + gamma;
        let r2 = -alpha - gamma;
        let denom = TWO * gamma;
        let c1 = (v0 - r2 * x0) / denom;
        let c2 = (r1 * x0 - v0) / denom;
        let e1 = (r1 * dt).exp();
        let e2 = (r2 * dt).exp();
        let x = c1 * e1 + c2 * e2;
        let v = c1 * r1 * e1 + c2 * r2 * e2;
        (x, v)
    }
}
