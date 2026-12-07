//! Aim configuration types and loading from `data/aim.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use super::{
    DEFAULT_CARRY_PITCH_FRACTION, DEFAULT_MAX_KICK_DEG, DEFAULT_MAX_PITCH_DOWN_DEG,
    DEFAULT_MAX_PITCH_UP_DEG, DEFAULT_PITCH_CHEST, DEFAULT_PITCH_HEAD, DEFAULT_PITCH_NECK,
    DEFAULT_PITCH_RATE, DEFAULT_PITCH_SPINE, DEFAULT_VERSION,
};
use crate::stance::StanceClass;

/// Per-bone pitch distribution weights from `data/aim.json`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PitchBones {
    pub spine: f32,
    pub chest: f32,
    pub neck: f32,
    pub head: f32,
}

impl Default for PitchBones {
    fn default() -> Self {
        Self {
            spine: DEFAULT_PITCH_SPINE,
            chest: DEFAULT_PITCH_CHEST,
            neck: DEFAULT_PITCH_NECK,
            head: DEFAULT_PITCH_HEAD,
        }
    }
}

/// Per-weapon-class recoil spring tuning and optional reload clip name.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AimClassConfig {
    pub kick_deg: f32,
    pub kick_back: f32,
    pub stiffness: f32,
    pub damping: f32,
    #[serde(default)]
    pub reload_clip: Option<String>,
}

/// Parsed configuration from `data/aim.json`.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AimConfig {
    #[serde(default = "default_version")]
    pub version: u32,
    pub max_pitch_up_deg: f32,
    pub max_pitch_down_deg: f32,
    pub pitch_bones: PitchBones,
    pub carry_pitch_fraction: f32,
    pub pitch_rate: f32,
    pub classes: HashMap<String, AimClassConfig>,
    pub max_kick_deg: f32,
}

impl Default for AimConfig {
    fn default() -> Self {
        Self {
            version: DEFAULT_VERSION,
            max_pitch_up_deg: DEFAULT_MAX_PITCH_UP_DEG,
            max_pitch_down_deg: DEFAULT_MAX_PITCH_DOWN_DEG,
            pitch_bones: PitchBones::default(),
            carry_pitch_fraction: DEFAULT_CARRY_PITCH_FRACTION,
            pitch_rate: DEFAULT_PITCH_RATE,
            classes: HashMap::new(),
            max_kick_deg: DEFAULT_MAX_KICK_DEG,
        }
    }
}

impl AimConfig {
    /// Parses an `aim.json` document.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Cached with `OnceLock` from `paths::repo_path("data/aim.json")`.
    /// Logs once and falls back to defaults if the file is missing or invalid.
    pub fn load_shared() -> &'static AimConfig {
        static SHARED: OnceLock<AimConfig> = OnceLock::new();
        SHARED.get_or_init(|| {
            let path = paths::repo_path("data/aim.json");
            match std::fs::read_to_string(&path) {
                Ok(text) => match Self::from_json(&text) {
                    Ok(cfg) => cfg,
                    Err(err) => {
                        log::warn!(
                            "failed to parse {}: {err}; using default aim config",
                            path.display()
                        );
                        Self::default()
                    }
                },
                Err(err) => {
                    log::warn!(
                        "failed to read {}: {err}; using default aim config",
                        path.display()
                    );
                    Self::default()
                }
            }
        })
    }

    /// Looks up recoil and reload settings for a `StanceClass`.
    pub fn class_for(&self, class: StanceClass) -> Option<&AimClassConfig> {
        self.classes.get(stance_class_key(class))
    }
}

const fn default_version() -> u32 {
    DEFAULT_VERSION
}

fn stance_class_key(class: StanceClass) -> &'static str {
    match class {
        StanceClass::Pistol => "pistol",
        StanceClass::Rifle => "rifle",
        StanceClass::Shotgun => "shotgun",
        StanceClass::Melee1H => "melee_1h",
        StanceClass::Melee2H => "melee_2h",
        StanceClass::Spear => "spear",
        StanceClass::Bow => "bow",
        StanceClass::Rod => "rod",
    }
}
