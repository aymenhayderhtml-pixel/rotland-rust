//! Touching the heart: the mystery flag, then a white fade, then the ending choice (hooked by the caller).

use game::mystery::MysteryState;

/// Sets the mystery flag. Called once when E is pressed at the heart.
pub fn reach(mystery: &mut MysteryState) {
    mystery.reached_heart = true;
}

/// The white fade after the heart. `tick` returns the overlay alpha (0 to 1) and `done` turns
/// true when the fade is over and the ending choice may open.
#[derive(Debug, Clone, Default)]
pub struct HeartFade {
    elapsed: f32,
    fade_s: f32,
    active: bool,
}

impl HeartFade {
    pub fn start(&mut self, fade_s: f32) {
        self.elapsed = 0.0;
        self.fade_s = fade_s.max(0.001);
        self.active = true;
    }

    /// Steps the fade by `dt` seconds and returns the white alpha for this frame.
    pub fn tick(&mut self, dt: f32) -> f32 {
        if !self.active {
            return 0.0;
        }
        self.elapsed += dt.max(0.0);
        (self.elapsed / self.fade_s).clamp(0.0, 1.0)
    }

    pub fn done(&self) -> bool {
        self.active && self.elapsed >= self.fade_s
    }

    /// The white alpha now (0 to 1) without stepping the fade.
    pub fn alpha(&self) -> f32 {
        if !self.active {
            return 0.0;
        }
        (self.elapsed / self.fade_s).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reach_sets_the_flag() {
        let mut m = MysteryState::default();
        reach(&mut m);
        assert!(m.reached_heart);
    }

    #[test]
    fn fade_runs_to_full_white_then_done() {
        let mut f = HeartFade::default();
        assert_eq!(f.tick(1.0), 0.0);
        f.start(2.0);
        assert!((f.tick(1.0) - 0.5).abs() < 1e-6);
        assert!(!f.done());
        assert_eq!(f.tick(5.0), 1.0);
        assert!(f.done());
    }
}
