use std::path::Path;

use serde::Deserialize;

use super::MAX_ACTIVE;

/// Data-driven explosion visual and camera-shake parameters (`data/effects.json`).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExplosionConfig {
    pub flash_duration_sec: f32,
    pub flash_radius_mul: f32,
    pub flash_energy: f32,
    pub flash_color: [f32; 3],
    pub fireball_grow_sec: f32,
    pub fireball_radius_mul: f32,
    pub smoke_duration_sec: f32,
    pub smoke_rise_speed: f32,
    pub scorch_duration_sec: f32,
    pub scorch_radius_mul: f32,
    pub shake_radius_mul: f32,
    pub shake_max_trauma: f32,
    pub shake_decay_per_sec: f32,
    pub shake_max_offset_m: f32,
    pub max_active: usize,
}

#[derive(Deserialize)]
struct EffectsFile {
    explosion: ExplosionConfig,
}

impl Default for ExplosionConfig {
    fn default() -> Self {
        Self {
            flash_duration_sec: 0.25, // data: data/effects.json flashDurationSec
            flash_radius_mul: 3.0,    // data: data/effects.json flashRadiusMul
            flash_energy: 8.0,        // data: data/effects.json flashEnergy
            flash_color: [1.0, 0.58, 0.2], // data: data/effects.json flashColor
            fireball_grow_sec: 0.15,  // data: data/effects.json fireballGrowSec
            fireball_radius_mul: 0.6, // data: data/effects.json fireballRadiusMul
            smoke_duration_sec: 2.0,  // data: data/effects.json smokeDurationSec
            smoke_rise_speed: 2.5,    // data: data/effects.json smokeRiseSpeed
            scorch_duration_sec: 20.0, // data: data/effects.json scorchDurationSec
            scorch_radius_mul: 0.75,  // data: data/effects.json scorchRadiusMul
            shake_radius_mul: 3.0,    // data: data/effects.json shakeRadiusMul
            shake_max_trauma: 0.8,    // data: data/effects.json shakeMaxTrauma
            shake_decay_per_sec: 2.0, // data: data/effects.json shakeDecayPerSec
            shake_max_offset_m: 0.25, // data: data/effects.json shakeMaxOffsetM
            max_active: MAX_ACTIVE,   // data: data/effects.json maxActive
        }
    }
}

impl ExplosionConfig {
    /// Loads `explosion` from `data/effects.json`, falling back to defaults if missing/invalid.
    pub fn load_from_file(path: impl AsRef<Path>) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else {
            return Self::default();
        };
        serde_json::from_str::<EffectsFile>(&text)
            .map(|f| f.explosion)
            .unwrap_or_default()
    }

    pub(super) fn total_duration(&self) -> f32 {
        self.scorch_duration_sec
            .max(self.fireball_grow_sec + self.smoke_duration_sec)
            .max(self.flash_duration_sec)
    }
}
