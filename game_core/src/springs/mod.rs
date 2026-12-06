//! Pure spring and damper maths (R85, S9). Deterministic: the same inputs always give the same
//! output, and the step is split into small sub-steps so a large frame time stays stable.
//!
//! A spring pulls its position back to 0 with `accel = -2 zeta omega vel - omega^2 pos`.
//! `zeta = 1` is critically damped (returns smoothly, no overshoot); `zeta < 1` is under-damped
//! (overshoots a little, then settles).

mod config;
mod shove;
#[cfg(test)]
mod tests;

pub use config::{SpringConfig, SpringConfigError};
pub use shove::{shove_kick, step_shove};

/// Largest integration step (seconds). Keeps `omega * step` small so the spring stays stable.
pub const MAX_SUBSTEP_SEC: f32 = 1.0 / 240.0; // new: DECISIONS 2026-12-06 (R85 integrator step)
/// Most sub-steps in one call, so a huge frame time cannot stall the game.
pub const MAX_SUBSTEPS: u32 = 64; // new: DECISIONS 2026-12-06 (R85 integrator step)

/// Number of equal sub-steps for `dt` seconds (0 for a non-positive or non-finite `dt`).
pub fn substeps(dt: f32) -> u32 {
    if !dt.is_finite() || dt <= 0.0 {
        return 0;
    }
    ((dt / MAX_SUBSTEP_SEC).ceil() as u32).clamp(1, MAX_SUBSTEPS)
}

/// One-dimensional spring toward 0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring1 {
    pub pos: f32,
    pub vel: f32,
}

impl Spring1 {
    /// Adds a velocity change (an impulse, per unit mass).
    pub fn kick(&mut self, impulse: f32) {
        if impulse.is_finite() {
            self.vel += impulse;
        }
    }

    /// Moves the spring forward by `dt` seconds with the given `omega` and `zeta`.
    pub fn step(&mut self, dt: f32, omega: f32, zeta: f32) {
        let n = substeps(dt);
        if n == 0 || !omega.is_finite() || omega <= 0.0 {
            return;
        }
        let h = dt / n as f32;
        for _ in 0..n {
            let acc = -2.0 * zeta * omega * self.vel - omega * omega * self.pos;
            self.vel += acc * h;
            self.pos += self.vel * h;
        }
    }

    /// True when the spring is at rest (within `eps` in both position and speed).
    pub fn settled(&self, eps: f32) -> bool {
        self.pos.abs() <= eps && self.vel.abs() <= eps
    }
}

/// Three-dimensional spring toward the origin (same maths per axis).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spring3 {
    pub pos: glam::Vec3,
    pub vel: glam::Vec3,
}

impl Spring3 {
    /// Adds a velocity change along `impulse`.
    pub fn kick(&mut self, impulse: glam::Vec3) {
        if impulse.is_finite() {
            self.vel += impulse;
        }
    }

    /// Moves the spring forward by `dt` seconds.
    pub fn step(&mut self, dt: f32, omega: f32, zeta: f32) {
        let n = substeps(dt);
        if n == 0 || !omega.is_finite() || omega <= 0.0 {
            return;
        }
        let h = dt / n as f32;
        for _ in 0..n {
            let acc = -self.vel * (2.0 * zeta * omega) - self.pos * (omega * omega);
            self.vel += acc * h;
            self.pos += self.vel * h;
        }
    }
}
