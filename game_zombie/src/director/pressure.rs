//! Director pressure (R78 S1): one 0..1 level from recent kills, recent noise, zombies close to the
//! player and night. Kills and noise fade over `memorySeconds`, so a quiet spell brings the level down.
//! The level scales the spawn rate up or down and makes calm periods longer or shorter. The caps
//! (`maxActiveMultiplier`), camp safety and siege rules are not touched here.
//! Numbers: `data/director.json` block `pressure`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PressureConfig {
    /// How long kills and noise are remembered (seconds, exponential fade).
    pub memory_seconds: f32,
    /// The count at which kills / noise / nearby zombies give their full share.
    pub kills_full: f32,
    pub noise_full: f32,
    pub near_full: f32,
    /// Shares of the level (they add up to 1 at most).
    pub kills_weight: f32,
    pub noise_weight: f32,
    pub near_weight: f32,
    pub night_weight: f32,
    /// Spawn rate factor at level 0 and at level 1. Level 0 is the Godot rate (1.0): a quiet level changes nothing.
    pub spawn_min: f32,
    pub spawn_max: f32,
    /// Calm period length factor at level 0 (1.0 = the Godot length) and at level 1 (short).
    pub calm_longest: f32,
    pub calm_shortest: f32,
}

impl Default for PressureConfig {
    fn default() -> Self {
        Self {
            memory_seconds: 60.0,
            kills_full: 10.0,
            noise_full: 3.0,
            near_full: 12.0,
            kills_weight: 0.3,
            noise_weight: 0.3,
            near_weight: 0.3,
            night_weight: 0.1,
            spawn_min: 1.0,
            spawn_max: 1.4,
            calm_longest: 1.0,
            calm_shortest: 0.7,
        }
    }
}

/// Recent kills and noise, faded each tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressureMemory {
    pub kills: f32,
    pub noise: f32,
}

impl PressureMemory {
    /// Fades the memory by `dt` and adds this tick's new kills and noise.
    pub fn tick(&mut self, dt: f32, cfg: &PressureConfig, new_kills: u32, new_noise: f32) {
        let keep = if cfg.memory_seconds > 0.0 {
            (-dt.max(0.0) / cfg.memory_seconds).exp()
        } else {
            0.0
        };
        self.kills = self.kills * keep + new_kills as f32;
        self.noise = self.noise * keep + new_noise.max(0.0);
    }

    /// The 0..1 pressure level now.
    pub fn level(&self, cfg: &PressureConfig, zombies_near: usize, is_night: bool) -> f32 {
        let share = |value: f32, full: f32| {
            if full > 0.0 { (value / full).clamp(0.0, 1.0) } else { 0.0 }
        };
        let level = cfg.kills_weight * share(self.kills, cfg.kills_full)
            + cfg.noise_weight * share(self.noise, cfg.noise_full)
            + cfg.near_weight * share(zombies_near as f32, cfg.near_full)
            + cfg.night_weight * if is_night { 1.0 } else { 0.0 };
        level.clamp(0.0, 1.0)
    }
}

/// Linear blend from `low` (level 0) to `high` (level 1).
pub fn blend(level: f32, low: f32, high: f32) -> f32 {
    low + (high - low) * level.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> PressureConfig {
        PressureConfig::default()
    }

    #[test]
    fn quiet_level_is_zero_by_day() {
        let m = PressureMemory::default();
        assert_eq!(m.level(&cfg(), 0, false), 0.0);
    }

    #[test]
    fn level_never_leaves_zero_to_one() {
        let mut m = PressureMemory::default();
        m.tick(1.0, &cfg(), 500, 500.0);
        assert!(m.level(&cfg(), 500, true) <= 1.0);
        assert!(m.level(&cfg(), 0, false) >= 0.0);
    }

    #[test]
    fn kills_raise_the_level_then_it_fades() {
        let c = cfg();
        let mut m = PressureMemory::default();
        m.tick(0.1, &c, 10, 0.0);
        let hot = m.level(&c, 0, false);
        assert!(hot > 0.25, "hot {hot}");
        // one memory time constant (60 s) leaves 37%; five (300 s) leaves under 1%
        for _ in 0..3000 {
            m.tick(0.1, &c, 0, 0.0);
        }
        assert!(m.level(&c, 0, false) < 0.01, "not faded: {}", m.level(&c, 0, false));
    }

    #[test]
    fn noise_and_nearby_zombies_add_pressure() {
        let c = cfg();
        let mut m = PressureMemory::default();
        m.tick(0.1, &c, 0, 3.0);
        let noisy = m.level(&c, 0, false);
        assert!((noisy - c.noise_weight).abs() < 0.01, "noise share {noisy}");
        let empty = PressureMemory::default();
        let crowd = empty.level(&c, 12, false);
        assert!((crowd - c.near_weight).abs() < 1e-5, "near share {crowd}");
    }

    #[test]
    fn night_adds_its_share() {
        let c = cfg();
        let m = PressureMemory::default();
        assert!((m.level(&c, 0, true) - c.night_weight).abs() < 1e-5);
    }

    #[test]
    fn spawn_and_calm_factors_follow_the_level() {
        let c = cfg();
        assert!((blend(0.0, c.spawn_min, c.spawn_max) - 1.0).abs() < 1e-5);
        assert!((blend(1.0, c.spawn_min, c.spawn_max) - 1.4).abs() < 1e-5);
        // calm is the Godot length when quiet and shorter when hot
        assert!((blend(0.0, c.calm_longest, c.calm_shortest) - 1.0).abs() < 1e-5);
        assert!(blend(0.0, c.calm_longest, c.calm_shortest) > blend(1.0, c.calm_longest, c.calm_shortest));
        assert!(blend(2.0, 1.0, 3.0) == 3.0, "level is clamped");
    }

    #[test]
    fn zero_memory_drops_old_values_at_once() {
        let mut c = cfg();
        c.memory_seconds = 0.0;
        let mut m = PressureMemory::default();
        m.tick(0.5, &c, 4, 0.0);
        m.tick(0.5, &c, 1, 0.0);
        assert_eq!(m.kills, 1.0);
    }
}
