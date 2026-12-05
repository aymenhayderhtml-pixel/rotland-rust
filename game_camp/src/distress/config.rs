use std::path::Path;

use serde::{Deserialize, Serialize};

fn default_offer_count() -> usize {
    3 // data: jobs.json offerCount
}

fn default_max_accepted() -> usize {
    3 // data: jobs.json maxAccepted
}

fn default_tracker_max_rows() -> usize {
    4 // data: jobs.json trackerMaxRows
}

/// Radio Distress settings from data/jobs.json.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistressConfig {
    /// How many rescue calls are offered at each dawn.
    #[serde(default = "default_offer_count")]
    pub offer_count: usize,
    /// How many calls the player may accept at once.
    #[serde(default = "default_max_accepted")]
    pub max_accepted: usize,
}

impl Default for DistressConfig {
    fn default() -> Self {
        Self {
            offer_count: default_offer_count(),
            max_accepted: default_max_accepted(),
        }
    }
}

/// HUD tracker settings from data/jobs.json.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackerConfig {
    /// Most job rows the HUD tracker shows at once.
    #[serde(default = "default_tracker_max_rows")]
    pub max_rows: usize,
}

impl Default for TrackerConfig {
    fn default() -> Self {
        Self {
            max_rows: default_tracker_max_rows(),
        }
    }
}

#[derive(Debug)]
pub enum JobsLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
    Validation(String),
}

impl std::fmt::Display for JobsLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read jobs file: {e}"),
            Self::Parse(e) => write!(f, "could not parse jobs file: {e}"),
            Self::Validation(e) => write!(f, "invalid jobs configuration: {e}"),
        }
    }
}

impl std::error::Error for JobsLoadError {}

impl DistressConfig {
    /// Reads data/jobs.json from the repo.
    pub fn from_repo() -> Result<Self, JobsLoadError> {
        Self::load(&paths::repo_path("data/jobs.json"))
    }

    /// Reads a jobs.json file at `path`.
    pub fn load(path: &Path) -> Result<Self, JobsLoadError> {
        let text = std::fs::read_to_string(path).map_err(JobsLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses jobs.json text. Missing keys use the defaults.
    pub fn from_json(text: &str) -> Result<Self, JobsLoadError> {
        let cfg: Self = serde_json::from_str(text).map_err(JobsLoadError::Parse)?;
        if cfg.offer_count < 1 || cfg.max_accepted < 1 {
            return Err(JobsLoadError::Validation(
                "data/jobs.json needs offerCount and maxAccepted of at least 1".to_string(),
            ));
        }
        Ok(cfg)
    }
}

impl TrackerConfig {
    /// Reads data/jobs.json from the repo.
    pub fn from_repo() -> Result<Self, JobsLoadError> {
        Self::load(&paths::repo_path("data/jobs.json"))
    }

    /// Reads a jobs.json file at `path`.
    pub fn load(path: &Path) -> Result<Self, JobsLoadError> {
        let text = std::fs::read_to_string(path).map_err(JobsLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses jobs.json text. Missing keys use the defaults.
    pub fn from_json(text: &str) -> Result<Self, JobsLoadError> {
        let cfg: Self = serde_json::from_str(text).map_err(JobsLoadError::Parse)?;
        if cfg.max_rows < 1 {
            return Err(JobsLoadError::Validation(
                "data/jobs.json needs trackerMaxRows of at least 1".to_string(),
            ));
        }
        Ok(cfg)
    }
}
