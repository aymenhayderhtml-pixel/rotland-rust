//! Numbers for mantling and sliding, loaded from `data/mantle.json`.

use serde::Deserialize;

/// Tuning parameters for mantling onto high ledges.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MantleConfig {
    pub version: u32,
    pub probe_distance: f32,
    pub min_ledge_height: f32,
    pub max_ledge_height: f32,
    pub face_ray_height: f32,
    pub top_ray_margin: f32,
    pub clearance_above: f32,
    pub stand_depth: f32,
    pub top_tolerance: f32,
    pub landing_forward: f32,
    pub top_lift: f32,
    pub min_forward_input: f32,
    pub pull_up_seconds: f32,
    pub speed_after: f32,
    pub mantle_xp: f32,
    pub slide: SlideConfig,
}

/// Tuning parameters for the sprint slide.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideConfig {
    pub min_speed: f32,
    pub seconds: f32,
    pub start_speed: f32,
    pub end_speed: f32,
    pub cooldown_seconds: f32,
    pub xp: f32,
}

impl Default for MantleConfig {
    fn default() -> Self {
        Self {
            version: 1,             // data: mantle.json version
            probe_distance: 0.9,    // data: mantle.json probeDistance
            min_ledge_height: 1.2,  // data: mantle.json minLedgeHeight
            max_ledge_height: 2.2,  // data: mantle.json maxLedgeHeight
            face_ray_height: 0.9,   // data: mantle.json faceRayHeight
            top_ray_margin: 0.1,    // data: mantle.json topRayMargin
            clearance_above: 1.8,   // data: mantle.json clearanceAbove
            stand_depth: 0.6,       // data: mantle.json standDepth
            top_tolerance: 0.15,    // data: mantle.json topTolerance
            landing_forward: 0.4,   // data: mantle.json landingForward
            top_lift: 0.1,          // data: mantle.json topLift
            min_forward_input: 0.3, // data: mantle.json minForwardInput
            pull_up_seconds: 0.6,   // data: mantle.json pullUpSeconds
            speed_after: 2.0,       // data: mantle.json speedAfter
            mantle_xp: 4.0,         // data: mantle.json mantleXp
            slide: SlideConfig::default(),
        }
    }
}

impl Default for SlideConfig {
    fn default() -> Self {
        Self {
            min_speed: 5.0,        // data: mantle.json slide.minSpeed
            seconds: 0.6,          // data: mantle.json slide.seconds
            start_speed: 9.0,      // data: mantle.json slide.startSpeed
            end_speed: 2.5,        // data: mantle.json slide.endSpeed
            cooldown_seconds: 0.8, // data: mantle.json slide.cooldownSeconds
            xp: 2.0,               // data: mantle.json slide.xp
        }
    }
}

impl MantleConfig {
    /// Parses a mantle configuration from a JSON string.
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| format!("invalid mantle.json: {e}"))
    }

    /// Loads `data/mantle.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/mantle.json");
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }
}
