//! Numbers for bullet holes from `data/impact_marks.json` (R85).

use serde::Deserialize;

/// Bullet hole settings.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImpactMarksConfig {
    pub version: u32,
    /// Most holes alive at once (a ring: the oldest is replaced).
    pub max_bullet_holes: usize,
    /// Seconds a hole stays before it is gone.
    pub hole_lifetime_sec: f32,
    /// Seconds at the end of the lifetime when a hole fades out.
    pub hole_fade_sec: f32,
    /// Radius of the drawn hole in metres.
    pub hole_radius_m: f32,
    /// Lift off the surface in metres (keeps the hole from z-fighting the wall).
    pub hole_lift_m: f32,
}

impl ImpactMarksConfig {
    /// Parses the JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("impact_marks.json: {e}"))
    }

    /// Loads `data/impact_marks.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/impact_marks.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}
