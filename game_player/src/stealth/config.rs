//! `data/stealth.json`: the visibility and noise numbers.

use serde::{Deserialize, Serialize};

/// Stealth tuning. Every number lives in `data/stealth.json`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StealthConfig {
    /// Visibility multiplier in full daylight (1 = fully visible).
    pub day_light_mult: f32,
    /// Visibility multiplier at night.
    pub night_light_mult: f32,
    /// Visibility multiplier while crouching.
    pub crouch_mult: f32,
    /// Below this speed the player counts as still.
    pub still_speed_mps: f32,
    /// At this speed the speed factor is at its maximum.
    pub full_speed_mps: f32,
    /// Visibility multiplier when standing still.
    pub still_speed_mult: f32,
    /// A lit flashlight makes the player at least this visible.
    pub flashlight_min: f32,
    /// Floor so a hidden player can still be noticed very close.
    pub min_visibility: f32,
    /// Noise radius in metres while walking.
    pub walk_noise_radius_m: f32,
    /// Noise radius in metres while sprinting.
    pub sprint_noise_radius_m: f32,
    /// At or above this speed footsteps count as a sprint.
    pub sprint_speed_mps: f32,
    /// Noise radius multiplier while crouching.
    pub crouch_noise_mult: f32,
}

impl Default for StealthConfig {
    fn default() -> Self {
        Self {
            day_light_mult: 1.0,
            night_light_mult: 0.45,
            crouch_mult: 0.55,
            still_speed_mps: 0.5,
            full_speed_mps: 5.5,
            still_speed_mult: 0.75,
            flashlight_min: 0.65,
            min_visibility: 0.15,
            walk_noise_radius_m: 4.0,
            sprint_noise_radius_m: 12.0,
            sprint_speed_mps: 4.5,
            crouch_noise_mult: 0.4,
        }
    }
}

impl StealthConfig {
    /// Reads `data/stealth.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/stealth.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("stealth.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Every number must be finite and sane; the speed range must not be empty.
    pub fn validate(&self) -> Result<(), String> {
        let values = [
            ("dayLightMult", self.day_light_mult),
            ("nightLightMult", self.night_light_mult),
            ("crouchMult", self.crouch_mult),
            ("stillSpeedMps", self.still_speed_mps),
            ("fullSpeedMps", self.full_speed_mps),
            ("stillSpeedMult", self.still_speed_mult),
            ("flashlightMin", self.flashlight_min),
            ("minVisibility", self.min_visibility),
            ("walkNoiseRadiusM", self.walk_noise_radius_m),
            ("sprintNoiseRadiusM", self.sprint_noise_radius_m),
            ("sprintSpeedMps", self.sprint_speed_mps),
            ("crouchNoiseMult", self.crouch_noise_mult),
        ];
        for (name, value) in values {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("{name} must be a finite number >= 0, got {value}"));
            }
        }
        if self.min_visibility > 1.0 {
            return Err(format!("minVisibility must be 0..1, got {}", self.min_visibility));
        }
        if self.flashlight_min > 1.0 {
            return Err(format!("flashlightMin must be 0..1, got {}", self.flashlight_min));
        }
        if self.full_speed_mps <= self.still_speed_mps {
            return Err(format!(
                "fullSpeedMps ({}) must be above stillSpeedMps ({})",
                self.full_speed_mps, self.still_speed_mps
            ));
        }
        Ok(())
    }
}
