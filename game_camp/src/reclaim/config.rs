//! Town reclaim numbers (V10 N6) from data/reclaim.json.

use serde::Deserialize;

/// One item line of a supply drop.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropLoot {
    pub item: String,
    pub count: u32,
}

/// Reclaim numbers: kills and nests needed, the threat a freed town starts at, and the drops.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReclaimConfig {
    pub kills_needed: u32,
    pub threat_after: f64,
    pub drop_every_days: i32,
    pub drop_loot: Vec<DropLoot>,
}

impl ReclaimConfig {
    /// Reads data/reclaim.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/reclaim.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the reclaim numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are in range.
    pub fn validate(&self) -> Result<(), String> {
        if self.kills_needed == 0 {
            return Err("reclaim killsNeeded must be above 0".to_string());
        }
        if !self.threat_after.is_finite() || self.threat_after < 0.0 {
            return Err("reclaim threatAfter must be 0 or more".to_string());
        }
        if self.drop_every_days < 1 {
            return Err("reclaim dropEveryDays must be 1 or more".to_string());
        }
        if self.drop_loot.iter().any(|d| d.item.is_empty() || d.count == 0) {
            return Err("reclaim dropLoot needs an item and a count of 1 or more".to_string());
        }
        Ok(())
    }
}
