//! Numbers for footprints from `data/footprints.json` (R88).

use serde::Deserialize;

use super::pool::Surface;

/// Footprint settings.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FootprintConfig {
    /// Most prints alive at once (a ring: the oldest is replaced).
    pub max_footprints: usize,
    /// Seconds a print stays before it is gone.
    pub lifetime_sec: f32,
    /// Seconds at the end of the lifetime when a print fades out.
    pub fade_sec: f32,
    /// Distance walked between two steps, metres.
    pub stride_m: f32,
    /// Distance between two steps while sprinting, metres.
    pub sprint_stride_m: f32,
    /// How far a print sits to the side of the walking line, metres.
    pub side_offset_m: f32,
    /// Radius of a drawn print, metres.
    pub size_m: f32,
    /// Lift of a drawn print above the ground, metres.
    pub lift_m: f32,
    /// Zombies farther than this from the player leave no prints, metres.
    pub far_skip_m: f32,
    /// Wetness from which bare ground also takes prints.
    pub wet_ground_min: f32,
}

impl FootprintConfig {
    /// Parses the JSON text and checks the numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: FootprintConfig =
            serde_json::from_str(text).map_err(|e| format!("footprints.json: {e}"))?;
        if cfg.stride_m <= 0.0 || cfg.sprint_stride_m <= 0.0 || cfg.lifetime_sec < 0.0 {
            return Err("footprints.json: stride and lifetime must be positive".into());
        }
        Ok(cfg)
    }

    /// What a step leaves on this ground: snow and swamp always, other ground when `wetness` is high enough.
    pub fn surface_for(&self, biome_key: &str, wetness: f32) -> Option<Surface> {
        match biome_key {
            "snow" => Some(Surface::Snow),
            "swamp" => Some(Surface::Mud),
            _ => (wetness >= self.wet_ground_min).then_some(Surface::Mud),
        }
    }

    /// Loads `data/footprints.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/footprints.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}
