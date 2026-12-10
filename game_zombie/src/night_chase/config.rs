//! Night chase numbers (V10 W6 Z6), from `data/night_chase.json`.
//!
//! At night every XP gain doubles. Loud acts fill the chase heat; the heat gives 4 levels that
//! make night zombies faster and call more of them, and level 4 sends a runner group. Hiding,
//! staying quiet or going indoors cools it, and dawn resets it.

use serde::Deserialize;

/// The whole file: night hours, heat rules and what each level does.
///
/// Unknown keys (such as `_why` and `hud`) are ignored, so the same file can hold the HUD layout.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NightChaseConfig {
    pub night: NightRule,
    pub heat: HeatRule,
    pub levels: LevelRule,
}

/// When night is, and the XP multiplier it gives.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NightRule {
    /// Hour (0..24) when night starts.
    pub start_hour: f32,
    /// Hour (0..24) when the sun is back and the chase resets.
    pub dawn_hour: f32,
    /// XP multiplier for every gain at night.
    pub xp_multiplier: f32,
}

impl Default for NightRule {
    fn default() -> Self {
        Self {
            start_hour: 20.0,   // data: night_chase.json night.startHour
            dawn_hour: 6.0,     // data: night_chase.json night.dawnHour
            xp_multiplier: 2.0, // data: night_chase.json night.xpMultiplier
        }
    }
}

/// How fast the heat fills from loud acts and how fast it cools again.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HeatRule {
    /// Top of the meter.
    pub max: f32,
    /// Heat from one gunshot.
    pub shot_fill: f32,
    /// Heat per second while sprinting with a zombie nearby.
    pub sprint_fill_per_second: f32,
    /// Heat per second while a zombie is chasing or attacking the player.
    pub seen_fill_per_second: f32,
    /// A sprint only counts when a zombie is this close (m).
    pub near_radius_m: f32,
    /// A zombie this close (m) that chases or attacks counts as "seen".
    pub seen_radius_m: f32,
    /// A noise this loud (m radius) is a gunshot, not a footstep or a melee swing.
    pub gunshot_min_radius_m: f32,
    /// Normal cooling per second.
    pub cool_per_second: f32,
    /// Faster cooling while quiet and unseen.
    pub quiet_cool_per_second: f32,
    /// Fastest cooling while indoors.
    pub indoor_cool_per_second: f32,
    /// Heat needed for levels 1, 2, 3 and 4.
    pub level_steps: [f32; 4],
}

impl Default for HeatRule {
    fn default() -> Self {
        Self {
            max: 100.0,                            // data: night_chase.json heat.max
            shot_fill: 28.0,                       // data: night_chase.json heat.shotFill
            sprint_fill_per_second: 9.0, // data: night_chase.json heat.sprintFillPerSecond
            seen_fill_per_second: 12.0,  // data: night_chase.json heat.seenFillPerSecond
            near_radius_m: 22.0,         // data: night_chase.json heat.nearRadiusM
            seen_radius_m: 30.0,         // data: night_chase.json heat.seenRadiusM
            gunshot_min_radius_m: 25.0,  // data: night_chase.json heat.gunshotMinRadiusM
            cool_per_second: 3.0,        // data: night_chase.json heat.coolPerSecond
            quiet_cool_per_second: 8.0,  // data: night_chase.json heat.quietCoolPerSecond
            indoor_cool_per_second: 14.0, // data: night_chase.json heat.indoorCoolPerSecond
            level_steps: [20.0, 45.0, 70.0, 92.0], // data: night_chase.json heat.levelSteps
        }
    }
}

/// What each chase level (0..4) does.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LevelRule {
    /// Walk and chase speed multiplier per level (index 0 is level 0).
    pub speed_multipliers: [f32; 5],
    /// Hearing multiplier per level: higher hears the player from farther.
    pub hearing_multipliers: [f32; 5],
    /// Radius (m) of the noise that pulls zombies toward the player; 0 at level 0.
    pub call_radius_m: [f32; 5],
    /// Seconds between two calls at the same level.
    pub call_every_seconds: f32,
    /// Runners sent when a level is first reached (only level 4 is non-zero).
    pub runner_group: [usize; 5],
    /// The runner group appears on a ring this far (m) from the player.
    pub runner_ring_min_m: f32,
    pub runner_ring_max_m: f32,
}

impl Default for LevelRule {
    fn default() -> Self {
        Self {
            speed_multipliers: [1.0, 1.05, 1.1, 1.16, 1.24], // data: night_chase.json levels.speedMultipliers
            hearing_multipliers: [1.0, 1.1, 1.2, 1.32, 1.45], // data: night_chase.json levels.hearingMultipliers
            call_radius_m: [0.0, 12.0, 20.0, 30.0, 42.0], // data: night_chase.json levels.callRadiusM
            call_every_seconds: 5.0, // data: night_chase.json levels.callEverySeconds
            runner_group: [0, 0, 0, 0, 3], // data: night_chase.json levels.runnerGroup
            runner_ring_min_m: 18.0, // data: night_chase.json levels.runnerRingMinM
            runner_ring_max_m: 30.0, // data: night_chase.json levels.runnerRingMaxM
        }
    }
}

impl NightChaseConfig {
    /// Reads the numbers from JSON text and checks them.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|err| err.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Reads `data/night_chase.json`.
    pub fn load_default() -> Result<Self, String> {
        let path = paths::repo_path("data/night_chase.json");
        let text =
            std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        Self::from_json(&text)
    }

    /// Checks the numbers are usable: a sane night window, a meter that can reach every step,
    /// and level effects that never go down as the level goes up.
    pub fn validate(&self) -> Result<(), String> {
        let hours_ok = |h: f32| h.is_finite() && (0.0..24.0).contains(&h);
        if !hours_ok(self.night.start_hour) || !hours_ok(self.night.dawn_hour) {
            return Err("night startHour/dawnHour must be in 0..24".into());
        }
        if (self.night.start_hour - self.night.dawn_hour).abs() < f32::EPSILON {
            return Err("night startHour and dawnHour must differ".into());
        }
        if !self.night.xp_multiplier.is_finite() || self.night.xp_multiplier < 1.0 {
            return Err("night xpMultiplier must be at least 1".into());
        }
        if !self.heat.max.is_finite() || self.heat.max <= 0.0 {
            return Err("heat max must be above 0".into());
        }
        let mut last = 0.0;
        for (i, step) in self.heat.level_steps.iter().enumerate() {
            if !step.is_finite() || *step <= last || *step > self.heat.max {
                return Err(format!(
                    "heat levelSteps[{i}] must rise above the one before and stay within max"
                ));
            }
            last = *step;
        }
        if !self.levels.call_every_seconds.is_finite() || self.levels.call_every_seconds <= 0.0 {
            return Err("levels callEverySeconds must be above 0".into());
        }
        if self.levels.runner_ring_min_m < 0.0
            || self.levels.runner_ring_max_m < self.levels.runner_ring_min_m
        {
            return Err("levels runner ring must satisfy 0 <= min <= max".into());
        }
        for i in 1..5 {
            if self.levels.speed_multipliers[i] < self.levels.speed_multipliers[i - 1] {
                return Err("levels speedMultipliers must not go down".into());
            }
            if self.levels.hearing_multipliers[i] < self.levels.hearing_multipliers[i - 1] {
                return Err("levels hearingMultipliers must not go down".into());
            }
            if self.levels.call_radius_m[i] < self.levels.call_radius_m[i - 1] {
                return Err("levels callRadiusM must not go down".into());
            }
        }
        if self.levels.speed_multipliers[0] < 1.0 {
            return Err("levels speedMultipliers[0] must be at least 1".into());
        }
        Ok(())
    }
}

/// True when `hour` (0..24) is inside the night window (it wraps past midnight).
pub fn is_night(hour: f32, cfg: &NightChaseConfig) -> bool {
    if !hour.is_finite() {
        return false;
    }
    let hour = hour.rem_euclid(24.0);
    let (start, dawn) = (cfg.night.start_hour, cfg.night.dawn_hour);
    if start <= dawn {
        hour >= start && hour < dawn
    } else {
        hour >= start || hour < dawn
    }
}

/// The XP multiplier at `hour`: the night bonus at night, plain 1 by day.
pub fn night_xp_multiplier(hour: f32, cfg: &NightChaseConfig) -> f32 {
    if is_night(hour, cfg) {
        cfg.night.xp_multiplier
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_wraps_past_midnight() {
        let cfg = NightChaseConfig::default();
        assert!(!is_night(12.0, &cfg));
        assert!(!is_night(19.99, &cfg));
        assert!(is_night(20.0, &cfg));
        assert!(is_night(0.0, &cfg));
        assert!(is_night(5.99, &cfg));
        assert!(!is_night(6.0, &cfg));
    }

    #[test]
    fn xp_doubles_only_at_night() {
        let cfg = NightChaseConfig::default();
        assert_eq!(night_xp_multiplier(12.0, &cfg), 1.0);
        assert_eq!(night_xp_multiplier(23.0, &cfg), cfg.night.xp_multiplier);
    }

    #[test]
    fn the_repo_file_loads_and_validates() {
        let cfg = NightChaseConfig::load_default().expect("data/night_chase.json must load");
        assert_eq!(cfg.night.xp_multiplier, 2.0);
        assert_eq!(cfg.heat.level_steps.len(), 4);
    }

    #[test]
    fn bad_steps_are_refused() {
        let mut heat = NightChaseConfig::default().heat;
        heat.level_steps = [50.0, 40.0, 70.0, 92.0];
        let cfg = NightChaseConfig {
            heat,
            ..Default::default()
        };
        assert!(cfg.validate().is_err());
    }
}
