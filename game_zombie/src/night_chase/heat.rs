//! Chase heat (V10 W6 Z6): the meter behind the night chase levels.
//!
//! It only knows the number; the level steps and the fill/cool rates live in the config.

/// The chase heat meter, from 0 up to the configured maximum.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heat {
    value: f32,
}

impl Heat {
    pub fn new() -> Self {
        Self::default()
    }

    /// The heat right now.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Adds heat, clamped to `max`. Ignores non-finite or non-positive amounts.
    pub fn add(&mut self, amount: f32, max: f32) {
        if !amount.is_finite() || amount <= 0.0 || !max.is_finite() || max <= 0.0 {
            return;
        }
        self.value = (self.value + amount).min(max);
    }

    /// Takes heat away, never below 0. Ignores non-finite or non-positive amounts.
    pub fn cool(&mut self, amount: f32) {
        if !amount.is_finite() || amount <= 0.0 {
            return;
        }
        self.value = (self.value - amount).max(0.0);
    }

    /// Back to 0 (dawn).
    pub fn reset(&mut self) {
        self.value = 0.0;
    }

    /// 0..4: how many level steps the heat has passed.
    pub fn level(&self, steps: &[f32; 4]) -> u8 {
        steps.iter().filter(|&&step| self.value >= step).count() as u8
    }

    /// The meter as 0..1 of `max` (for the HUD bar).
    pub fn fraction(&self, max: f32) -> f32 {
        if !max.is_finite() || max <= 0.0 {
            return 0.0;
        }
        (self.value / max).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: [f32; 4] = [20.0, 45.0, 70.0, 92.0];

    #[test]
    fn add_clamps_at_the_max() {
        let mut heat = Heat::new();
        heat.add(60.0, 100.0);
        heat.add(60.0, 100.0);
        assert_eq!(heat.value(), 100.0);
    }

    #[test]
    fn bad_amounts_are_ignored() {
        let mut heat = Heat::new();
        heat.add(f32::NAN, 100.0);
        heat.add(-5.0, 100.0);
        heat.add(5.0, 0.0);
        assert_eq!(heat.value(), 0.0);
        heat.cool(f32::INFINITY);
        assert_eq!(heat.value(), 0.0);
    }

    #[test]
    fn cool_stops_at_zero() {
        let mut heat = Heat::new();
        heat.add(10.0, 100.0);
        heat.cool(25.0);
        assert_eq!(heat.value(), 0.0);
    }

    #[test]
    fn level_counts_the_steps_passed() {
        let mut heat = Heat::new();
        assert_eq!(heat.level(&STEPS), 0);
        heat.add(20.0, 100.0);
        assert_eq!(heat.level(&STEPS), 1);
        heat.add(25.0, 100.0);
        assert_eq!(heat.level(&STEPS), 2);
        heat.add(30.0, 100.0);
        assert_eq!(heat.level(&STEPS), 3);
        heat.add(30.0, 100.0);
        assert_eq!(heat.level(&STEPS), 4);
    }

    #[test]
    fn fraction_is_clamped_and_reset_clears() {
        let mut heat = Heat::new();
        heat.add(50.0, 100.0);
        assert!((heat.fraction(100.0) - 0.5).abs() < 1e-5);
        assert_eq!(heat.fraction(0.0), 0.0);
        heat.reset();
        assert_eq!(heat.value(), 0.0);
    }
}
