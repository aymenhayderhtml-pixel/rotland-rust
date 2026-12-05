//! Sharpness of the upscale for lower render scales (R75). Numbers in `data/upscale.json`;
//! a missing or broken file falls back to the built-in value.

use std::sync::OnceLock;

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct UpscaleData {
    /// Sharpness in stops: 0 = sharpest, larger = softer.
    pub sharpness_stops: f32,
}

impl Default for UpscaleData {
    /// The value as written in `data/upscale.json` (used if the file cannot be read).
    fn default() -> Self {
        Self { sharpness_stops: 0.2 } // data: upscale.json sharpness_stops
    }
}

impl UpscaleData {
    /// Reads `data/upscale.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/upscale.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }
}

/// The sharpness read once per run.
pub fn sharpness_stops() -> f32 {
    static LOOK: OnceLock<f32> = OnceLock::new();
    *LOOK.get_or_init(|| match UpscaleData::from_repo() {
        Ok(d) => d.sharpness_stops,
        Err(e) => {
            log::warn!("upscale.json: {e}; using built-in value");
            UpscaleData::default().sharpness_stops
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_file_matches_the_built_in_value() {
        assert_eq!(UpscaleData::from_repo().expect("data/upscale.json reads"), UpscaleData::default());
    }
}
