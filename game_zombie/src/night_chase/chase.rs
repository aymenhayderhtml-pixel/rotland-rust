//! One frame of the night chase (V10 W6 Z6): fill or cool the heat, pick the level and
//! the effects it gives.

use super::config::{NightChaseConfig, is_night};
use super::heat::Heat;

/// What the game knows about this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChaseInput {
    /// Frame time in seconds.
    pub dt: f32,
    /// Hour of the day, 0..24.
    pub hour: f32,
    /// A gunshot was fired this frame.
    pub gunshot: bool,
    /// The player is sprinting.
    pub sprinting: bool,
    /// Living zombies within `heat.nearRadiusM` of the player.
    pub zombies_near: usize,
    /// A zombie within `heat.seenRadiusM` is chasing or attacking the player.
    pub seen: bool,
    /// The player is inside a building.
    pub indoors: bool,
}

/// What the chase does this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChaseOutput {
    /// Night is on (the HUD shows the meter only then).
    pub is_night: bool,
    /// 0..4.
    pub level: u8,
    /// Heat as 0..1 of the maximum, for the HUD bar.
    pub heat_fraction: f32,
    /// Walk and chase speed multiplier for every night zombie.
    pub speed_mult: f32,
    /// Hearing multiplier for every night zombie.
    pub hearing_mult: f32,
    /// Radius of the call noise, 0 when there is none.
    pub call_radius_m: f32,
    /// True on the frame a call should be made (a noise that pulls zombies in).
    pub call_now: bool,
    /// Runners to spawn this frame (only when level 4 is first reached).
    pub runners: usize,
    /// XP multiplier now (2 at night).
    pub xp_multiplier: f32,
}

impl Default for ChaseOutput {
    fn default() -> Self {
        Self {
            is_night: false,
            level: 0,
            heat_fraction: 0.0,
            speed_mult: 1.0,
            hearing_mult: 1.0,
            call_radius_m: 0.0,
            call_now: false,
            runners: 0,
            xp_multiplier: 1.0,
        }
    }
}

/// The chase state carried across frames. Resets at dawn.
#[derive(Clone, Debug, Default)]
pub struct NightChase {
    heat: Heat,
    call_timer: f32,
    runners_spawned: bool,
}

impl NightChase {
    /// Advances one frame and reports the level and its effects.
    pub fn update(&mut self, input: ChaseInput, cfg: &NightChaseConfig) -> ChaseOutput {
        let night = is_night(input.hour, cfg);
        if !night {
            self.reset();
        }
        let dt = if input.dt.is_finite() {
            input.dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        if night {
            // Loud acts fill the heat.
            if input.gunshot {
                self.heat.add(cfg.heat.shot_fill, cfg.heat.max);
            }
            if input.sprinting && input.zombies_near > 0 {
                self.heat
                    .add(cfg.heat.sprint_fill_per_second * dt, cfg.heat.max);
            }
            if input.seen {
                self.heat
                    .add(cfg.heat.seen_fill_per_second * dt, cfg.heat.max);
            }
            // Hiding, staying quiet or going indoors cools it.
            let cool = if input.indoors {
                cfg.heat.indoor_cool_per_second
            } else if !input.seen && !input.sprinting && !input.gunshot {
                cfg.heat.quiet_cool_per_second
            } else {
                cfg.heat.cool_per_second
            };
            self.heat.cool(cool * dt);
            self.call_timer = (self.call_timer - dt).max(0.0);
        }

        let level = if night {
            self.heat.level(&cfg.heat.level_steps)
        } else {
            0
        };
        let index = level as usize;
        let call_now = night && level >= 1 && self.call_timer <= 0.0;
        if call_now {
            self.call_timer = cfg.levels.call_every_seconds;
        }
        let runners = if night && level == 4 && !self.runners_spawned {
            self.runners_spawned = true;
            cfg.levels.runner_group[index]
        } else {
            0
        };
        if level < 4 {
            self.runners_spawned = false;
        }
        ChaseOutput {
            is_night: night,
            level,
            heat_fraction: self.heat.fraction(cfg.heat.max),
            speed_mult: cfg.levels.speed_multipliers[index],
            hearing_mult: cfg.levels.hearing_multipliers[index],
            call_radius_m: cfg.levels.call_radius_m[index],
            call_now,
            runners,
            xp_multiplier: if night { cfg.night.xp_multiplier } else { 1.0 },
        }
    }

    /// Current level (0..4).
    pub fn level(&self, cfg: &NightChaseConfig) -> u8 {
        self.heat.level(&cfg.heat.level_steps)
    }

    /// Current heat as 0..1 of the maximum.
    pub fn heat_fraction(&self, cfg: &NightChaseConfig) -> f32 {
        self.heat.fraction(cfg.heat.max)
    }

    /// Current heat value.
    pub fn heat(&self) -> f32 {
        self.heat.value()
    }

    /// Back to a fresh night (dawn).
    pub fn reset(&mut self) {
        self.heat.reset();
        self.call_timer = 0.0;
        self.runners_spawned = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn night_input() -> ChaseInput {
        ChaseInput {
            hour: 22.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_gunshot_fills_the_heat_and_raises_the_level() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        let out = chase.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        assert_eq!(out.level, 1);
        assert!(chase.heat() >= cfg.heat.level_steps[0]);
        assert!(out.speed_mult > 1.0);
    }

    #[test]
    fn heat_cools_quietly_and_indoors_cools_faster() {
        let cfg = NightChaseConfig::default();
        let mut outside = NightChase::default();
        outside.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        let start = outside.heat();
        outside.update(
            ChaseInput {
                dt: 1.0,
                ..night_input()
            },
            &cfg,
        );
        let cooled_outside = start - outside.heat();

        let mut inside = NightChase::default();
        inside.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        inside.update(
            ChaseInput {
                dt: 1.0,
                indoors: true,
                ..night_input()
            },
            &cfg,
        );
        let cooled_inside = start - inside.heat();

        assert!(cooled_outside > 0.0);
        assert!(cooled_inside > cooled_outside);
    }

    #[test]
    fn being_seen_fills_the_heat() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        chase.update(
            ChaseInput {
                dt: 1.0,
                seen: true,
                ..night_input()
            },
            &cfg,
        );
        assert!(chase.heat() > 0.0);
    }

    #[test]
    fn sprinting_only_counts_with_a_zombie_near() {
        let cfg = NightChaseConfig::default();
        let mut alone = NightChase::default();
        alone.update(
            ChaseInput {
                dt: 1.0,
                sprinting: true,
                ..night_input()
            },
            &cfg,
        );
        assert_eq!(alone.heat(), 0.0);

        let mut near = NightChase::default();
        near.update(
            ChaseInput {
                dt: 1.0,
                sprinting: true,
                zombies_near: 2,
                ..night_input()
            },
            &cfg,
        );
        assert!(near.heat() > 0.0);
    }

    #[test]
    fn every_step_gives_the_next_level() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        let mut last = 0;
        for _ in 0..4 {
            let out = chase.update(
                ChaseInput {
                    gunshot: true,
                    ..night_input()
                },
                &cfg,
            );
            assert!(out.level >= last);
            last = out.level;
        }
        assert_eq!(last, 4);
    }

    #[test]
    fn level_four_sends_one_runner_group() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        let mut runners = 0;
        let mut level = 0;
        for _ in 0..5 {
            let out = chase.update(
                ChaseInput {
                    gunshot: true,
                    ..night_input()
                },
                &cfg,
            );
            runners += out.runners;
            level = out.level;
        }
        assert_eq!(level, 4);
        assert_eq!(runners, cfg.levels.runner_group[4]);
        let again = chase.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        assert_eq!(again.runners, 0);
    }

    #[test]
    fn a_call_comes_at_a_level_and_waits_between_calls() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        let first = chase.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        assert!(first.call_now);
        assert!(first.call_radius_m > 0.0);
        let second = chase.update(
            ChaseInput {
                dt: 0.1,
                ..night_input()
            },
            &cfg,
        );
        assert!(!second.call_now);
    }

    #[test]
    fn dawn_resets_the_heat() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        chase.update(
            ChaseInput {
                gunshot: true,
                ..night_input()
            },
            &cfg,
        );
        assert!(chase.heat() > 0.0);
        let out = chase.update(
            ChaseInput {
                hour: 7.0,
                dt: 0.1,
                ..Default::default()
            },
            &cfg,
        );
        assert_eq!(chase.heat(), 0.0);
        assert!(!out.is_night);
        assert_eq!(out.level, 0);
    }

    #[test]
    fn xp_doubles_only_at_night() {
        let cfg = NightChaseConfig::default();
        let mut chase = NightChase::default();
        let day = chase.update(
            ChaseInput {
                hour: 12.0,
                ..Default::default()
            },
            &cfg,
        );
        assert_eq!(day.xp_multiplier, 1.0);
        let night = chase.update(night_input(), &cfg);
        assert_eq!(night.xp_multiplier, cfg.night.xp_multiplier);
    }
}
