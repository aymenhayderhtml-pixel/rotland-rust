//! Configuration for the Blood Moon loaded from `data/blood_moon.json`.

use serde::{Deserialize, Serialize};

/// Heat numbers: what running generators and gunfire at the camp add.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BloodHeatConfig {
    /// Extra zombies per second per running generator.
    pub generator_per_sec: f32,
    /// Extra zombies per gunshot at the camp.
    pub gunshot: f32,
    /// Heat lost per second.
    pub decay_per_sec: f32,
    /// Heat cap (so the extra zombies stay fair).
    pub max: f32,
}

impl Default for BloodHeatConfig {
    fn default() -> Self {
        Self {
            generator_per_sec: 0.5, // data: blood_moon.json heat.generatorPerSec
            gunshot: 1.0,          // data: blood_moon.json heat.gunshot
            decay_per_sec: 0.15,   // data: blood_moon.json heat.decayPerSec
            max: 12.0,             // data: blood_moon.json heat.max
        }
    }
}

/// One item of the dawn reward crate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BloodRewardEntry {
    pub item: String,
    pub count: u32,
}

impl Default for BloodRewardEntry {
    fn default() -> Self {
        Self { item: String::new(), count: 1 }
    }
}

/// Tuning loaded from `data/blood_moon.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BloodMoonConfig {
    /// A Blood Moon every this many nights (7 = every 7th night).
    pub every_nights: i32,
    /// Dusk hour: the red sky starts and the warning shows.
    pub dusk_hour: f32,
    /// Dawn hour: the Blood Moon ends and the reward crate appears.
    pub dawn_hour: f32,
    /// Waves in one Blood Moon night.
    pub waves: u32,
    /// Base zombies per wave (wave 1, 2, 3; the last entry repeats).
    pub wave_size: Vec<usize>,
    /// Extra zombies per wave per day survived.
    pub grow_per_day: f32,
    /// Hard cap of awake Blood Moon zombies; the rest queue.
    pub max_awake: usize,
    /// Special zombies join from this wave (1 = the first wave).
    pub special_from_wave: u32,
    /// Share of a wave that is special zombies (later waves).
    pub special_share: f32,
    /// Special zombie kinds used by the later waves.
    pub special_kinds: Vec<String>,
    /// How far from the camp a wave spawns (m).
    pub spawn_dist_m: f32,
    /// Heat from generators and gunfire.
    pub heat: BloodHeatConfig,
    /// Red colour the sky and fog mix toward.
    pub sky_tint: [f32; 3],
    /// How strongly `sky_tint` colours the sky (0..1).
    pub sky_strength: f32,
    /// Items dropped in the reward crate at the camp gate at dawn.
    pub reward: Vec<BloodRewardEntry>,
}

impl Default for BloodMoonConfig {
    fn default() -> Self {
        Self {
            every_nights: 7,          // data: blood_moon.json everyNights
            dusk_hour: 19.0,           // data: blood_moon.json duskHour
            dawn_hour: 6.0,            // data: blood_moon.json dawnHour
            waves: 3,                 // data: blood_moon.json waves
            wave_size: vec![8, 12, 16], // data: blood_moon.json waveSize
            grow_per_day: 1.0,        // data: blood_moon.json growPerDay
            max_awake: 40,            // data: blood_moon.json maxAwake
            special_from_wave: 2,     // data: blood_moon.json specialFromWave
            special_share: 0.3,       // data: blood_moon.json specialShare
            special_kinds: vec![
                "spitter".to_string(), // data: blood_moon.json specialKinds
                "riot".to_string(),    // data: blood_moon.json specialKinds
                "stalker".to_string(), // data: blood_moon.json specialKinds
            ],
            spawn_dist_m: 60.0,       // data: blood_moon.json spawnDistM
            heat: BloodHeatConfig::default(),
            sky_tint: [0.55, 0.08, 0.08], // data: blood_moon.json skyTint
            sky_strength: 0.85,          // data: blood_moon.json skyStrength
            reward: vec![
                BloodRewardEntry { item: "bandage".to_string(), count: 2 }, // data: blood_moon.json reward
                BloodRewardEntry { item: "pistol_ammo".to_string(), count: 18 }, // data: blood_moon.json reward
                BloodRewardEntry { item: "medkit".to_string(), count: 1 }, // data: blood_moon.json reward
            ],
        }
    }
}

impl BloodMoonConfig {
    /// Parses Blood Moon configuration from JSON text.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Loads Blood Moon configuration from `data/blood_moon.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/blood_moon.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text).map_err(|e| format!("failed to parse {}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blood_moon_json_parses_and_matches_defaults() {
        let json = include_str!("../../../data/blood_moon.json");
        let data = BloodMoonConfig::from_json(json).expect("data/blood_moon.json must parse");
        assert_eq!(data, BloodMoonConfig::default(), "code defaults must match the data file");
        assert_eq!(data.every_nights, 7);
        assert_eq!(data.waves, 3);
        assert_eq!(data.max_awake, 40);
        assert_eq!(data.wave_size, vec![8, 12, 16]);
        assert_eq!(data.special_kinds.len(), 3);
        assert!(!data.reward.is_empty());
    }

    #[test]
    fn empty_json_gets_the_defaults() {
        let empty = BloodMoonConfig::from_json("{}").expect("{} must load defaults");
        assert_eq!(empty, BloodMoonConfig::default());
    }
}
