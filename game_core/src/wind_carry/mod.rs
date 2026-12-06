//! Wind carries smell and sound (R88). Pure factors: a sound reaches farther downwind and shorter
//! upwind, and the scent drop of the player drifts downwind. A light breeze (below `min_wind_mps`)
//! carries nothing, so dry weather keeps its old behaviour. Numbers: `data/wind_carry.json`.

use glam::Vec2;
use serde::Deserialize;

/// Wind carry numbers.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WindCarryConfig {
    /// Wind speed (m/s) below which nothing is carried.
    pub min_wind_mps: f32,
    /// Wind speed (m/s) at which the carry is full strength.
    pub full_wind_mps: f32,
    /// Hearing range multiplier straight downwind at full strength.
    pub downwind_noise_mul: f32,
    /// Hearing range multiplier straight upwind at full strength.
    pub upwind_noise_mul: f32,
    /// Scent drop drift per m/s of wind, metres.
    pub scent_drift_m_per_mps: f32,
    /// Most the scent drop may drift, metres.
    pub scent_drift_max_m: f32,
}

impl WindCarryConfig {
    /// Parses the JSON text and checks the numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: WindCarryConfig =
            serde_json::from_str(text).map_err(|e| format!("wind_carry.json: {e}"))?;
        let ok = cfg.full_wind_mps > cfg.min_wind_mps
            && cfg.min_wind_mps >= 0.0
            && cfg.downwind_noise_mul >= 0.0
            && cfg.upwind_noise_mul >= 0.0
            && cfg.scent_drift_m_per_mps >= 0.0
            && cfg.scent_drift_max_m >= 0.0;
        if !ok {
            return Err("wind_carry.json: a number is out of range".into());
        }
        Ok(cfg)
    }

    /// Loads `data/wind_carry.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/wind_carry.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Multiplier on a sound's hearing radius for a listener at `listener` when the sound came
    /// from `source` (both on the ground plane, x and z). 1.0 when the wind is too light.
    pub fn noise_factor(&self, wind: Vec2, source: Vec2, listener: Vec2) -> f32 {
        let Some((dir, strength)) = self.carry(wind) else {
            return 1.0;
        };
        let to = listener - source;
        let dist = to.length();
        if dist < 1e-3 || !dist.is_finite() {
            return 1.0;
        }
        // +1 when the listener is straight downwind of the sound, -1 straight upwind.
        let along = (to / dist).dot(dir) * strength;
        let factor = if along >= 0.0 {
            1.0 + (self.downwind_noise_mul - 1.0) * along
        } else {
            1.0 + (1.0 - self.upwind_noise_mul) * along
        };
        factor.max(0.0)
    }

    /// Where a scent drop made at the player's feet ends up: pushed downwind (ground plane).
    pub fn scent_drift(&self, wind: Vec2) -> Vec2 {
        let Some((dir, strength)) = self.carry(wind) else {
            return Vec2::ZERO;
        };
        let speed = wind.length();
        let metres = (speed * self.scent_drift_m_per_mps).min(self.scent_drift_max_m);
        dir * metres * strength
    }

    /// Unit wind direction and strength 0..1 (or None for a light breeze).
    fn carry(&self, wind: Vec2) -> Option<(Vec2, f32)> {
        let speed = wind.length();
        if !speed.is_finite() || speed < self.min_wind_mps || speed <= 0.0 {
            return None;
        }
        let strength = (speed / self.full_wind_mps).clamp(0.0, 1.0);
        Some((wind / speed, strength))
    }
}

#[cfg(test)]
mod tests;
