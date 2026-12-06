//! Recoil spring (R85, S9): the view kick (pitch, yaw, climb) returns to level with a critically
//! damped spring, so a shot kicks and settles without bounce. Strengths: `data/springs.json`.

use game_core::springs::{Spring1, SpringConfig};

use crate::gun_feel::GunFeelState;

impl GunFeelState {
    /// Moves the view kick back toward level by `dt` seconds using the recoil spring.
    pub fn step_kick_spring(&mut self, dt: f32, cfg: &SpringConfig) {
        let omega = cfg.recoil_omega;
        let zeta = cfg.recoil_zeta;
        let axes = [
            &mut self.pitch_deg,
            &mut self.yaw_deg,
            &mut self.climb_deg,
        ];
        for (i, pos) in axes.into_iter().enumerate() {
            let mut s = Spring1 { pos: *pos, vel: self.kick_vel[i] };
            s.step(dt, omega, zeta);
            *pos = s.pos;
            self.kick_vel[i] = s.vel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> SpringConfig {
        SpringConfig {
            version: 1,
            recoil_omega: 22.0,
            recoil_zeta: 1.0,
            hit_shove_omega: 17.0,
            hit_shove_zeta: 0.35,
            hit_shove_max_m: 0.22,
            hit_shove_impulse_m: 0.16,
            hit_shove_knock_ref_m: 4.0,
        }
    }

    #[test]
    fn kick_settles_to_level_without_crossing_zero() {
        let mut g = GunFeelState { pitch_deg: 2.0, ..GunFeelState::default() };
        for _ in 0..120 {
            g.step_kick_spring(1.0 / 60.0, &cfg());
            assert!(g.pitch_deg >= -1e-4);
        }
        assert!(g.pitch_deg.abs() < 1e-3);
        assert!(g.kick_vel[0].abs() < 1e-3);
    }

    #[test]
    fn zero_dt_keeps_the_kick() {
        let mut g = GunFeelState { yaw_deg: 0.7, ..GunFeelState::default() };
        g.step_kick_spring(0.0, &cfg());
        assert_eq!(g.yaw_deg, 0.7);
    }
}
