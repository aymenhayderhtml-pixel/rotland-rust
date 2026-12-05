//! Tuning for the one HUD job tracker, read from data/jobs.json.

use serde::Deserialize;

/// Tracker tuning. Missing keys fall back to the defaults below.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct TrackerConfig {
    /// Most rows the HUD tracker draws at once.
    #[serde(rename = "trackerMaxRows")]
    pub max_rows: usize,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        Self {
            max_rows: 4, // data: jobs.json trackerMaxRows
        }
    }
}

impl TrackerConfig {
    /// Parses jobs.json text. A file with no keys gives the defaults.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads the tracker tuning from `data/jobs.json` in the repository.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let path = paths::repo_path("data/jobs.json");
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
    }
}
