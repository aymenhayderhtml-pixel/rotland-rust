//! The grip table parsed from `data/grips.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;

use super::GripClass;
use super::{DEFAULT_FADE_RATE, DEFAULT_MAX_FINGERS_DEG, DEFAULT_MAX_THUMB_DEG};

/// Target curl fractions (`0.0..=1.0`) for each hand's thumb and fingers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GripPose {
    pub right_thumb: f32,
    pub right_fingers: f32,
    pub left_thumb: f32,
    pub left_fingers: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawGripsFile {
    #[serde(default)]
    version: u32,
    #[serde(default = "default_fade_rate")]
    fade_rate: f32,
    #[serde(default = "default_max_fingers_deg")]
    max_fingers_curl_deg: f32,
    #[serde(default = "default_max_thumb_deg")]
    max_thumb_curl_deg: f32,
    classes: HashMap<String, GripPose>,
}

fn default_fade_rate() -> f32 {
    DEFAULT_FADE_RATE
}
fn default_max_fingers_deg() -> f32 {
    DEFAULT_MAX_FINGERS_DEG
}
fn default_max_thumb_deg() -> f32 {
    DEFAULT_MAX_THUMB_DEG
}

/// Parsed grip table loaded from `data/grips.json`.
#[derive(Clone, Debug)]
pub struct GripTable {
    pub(super) fade_rate: f32,
    pub(super) max_fingers_rad: f32,
    pub(super) max_thumb_rad: f32,
    classes: HashMap<String, GripPose>,
}

impl Default for GripTable {
    fn default() -> Self {
        Self {
            fade_rate: DEFAULT_FADE_RATE,
            max_fingers_rad: DEFAULT_MAX_FINGERS_DEG.to_radians(),
            max_thumb_rad: DEFAULT_MAX_THUMB_DEG.to_radians(),
            classes: HashMap::new(),
        }
    }
}

impl GripTable {
    /// Parses a `grips.json` document into a `GripTable`.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let raw: RawGripsFile = serde_json::from_str(text)?;
        let _ = raw.version;
        let classes = raw
            .classes
            .into_iter()
            .map(|(k, v)| {
                (
                    k,
                    GripPose {
                        right_thumb: v.right_thumb.clamp(0.0, 1.0),
                        right_fingers: v.right_fingers.clamp(0.0, 1.0),
                        left_thumb: v.left_thumb.clamp(0.0, 1.0),
                        left_fingers: v.left_fingers.clamp(0.0, 1.0),
                    },
                )
            })
            .collect();
        Ok(Self {
            fade_rate: raw.fade_rate.max(0.0),
            max_fingers_rad: raw.max_fingers_curl_deg.to_radians(),
            max_thumb_rad: raw.max_thumb_curl_deg.to_radians(),
            classes,
        })
    }

    /// Cached with `OnceLock` from `paths::repo_path("data/grips.json")`.
    pub fn load_shared() -> &'static GripTable {
        static SHARED: OnceLock<GripTable> = OnceLock::new();
        SHARED.get_or_init(|| {
            let path = paths::repo_path("data/grips.json");
            match std::fs::read_to_string(&path) {
                Ok(text) => Self::from_json(&text).unwrap_or_else(|err| {
                    log::warn!("failed to parse {}: {err}; using defaults", path.display());
                    Self::default()
                }),
                Err(err) => {
                    log::warn!("failed to read {}: {err}; using defaults", path.display());
                    Self::default()
                }
            }
        })
    }

    /// Returns the configured grip pose for `class`, or all zeros if missing.
    pub fn for_class(&self, class: GripClass) -> GripPose {
        self.classes.get(class.key()).copied().unwrap_or_default()
    }
}
