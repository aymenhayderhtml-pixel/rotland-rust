//! Town reclaim numbers (V10 N6) from data/reclaim.json.

use serde::Deserialize;

/// One item line of a supply drop.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DropLoot {
    pub item: String,
    pub count: u32,
}

/// The outpost a freed town gets at its centre: a trader stall with a small stock and a
/// supply crate spot. The safe bed reuses the claim bed.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OutpostConfig {
    /// The trader stall stands this far from the town centre (+X).
    pub trader_offset_m: f32,
    /// The supply crate lands this far from the town centre (+Z).
    pub crate_offset_m: f32,
    /// Reach of the outpost trader and supply prompts.
    pub interact_range_m: f32,
    /// What the outpost trader sells (a small list).
    pub stock: Vec<DropLoot>,
}

impl Default for OutpostConfig {
    fn default() -> Self {
        Self {
            trader_offset_m: 4.0,   // data: reclaim.json outpost.traderOffsetM
            crate_offset_m: 6.0,    // data: reclaim.json outpost.crateOffsetM
            interact_range_m: 3.0,  // data: reclaim.json outpost.interactRangeM
            stock: Vec::new(),
        }
    }
}

/// Reclaim numbers: kills and nests needed, the threat a freed town starts at, the drops and the
/// outpost.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReclaimConfig {
    pub kills_needed: u32,
    pub threat_after: f64,
    pub drop_every_days: i32,
    pub drop_loot: Vec<DropLoot>,
    /// The trader stall and supply crate of a freed town (missing in old files: defaults).
    #[serde(default)]
    pub outpost: OutpostConfig,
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
        let o = &self.outpost;
        if !o.trader_offset_m.is_finite() || o.trader_offset_m < 0.0 {
            return Err("reclaim outpost.traderOffsetM must be 0 or more".to_string());
        }
        if !o.crate_offset_m.is_finite() || o.crate_offset_m < 0.0 {
            return Err("reclaim outpost.crateOffsetM must be 0 or more".to_string());
        }
        if !o.interact_range_m.is_finite() || o.interact_range_m <= 0.0 {
            return Err("reclaim outpost.interactRangeM must be above 0".to_string());
        }
        if o.stock.iter().any(|d| d.item.is_empty() || d.count == 0) {
            return Err("reclaim outpost.stock needs an item and a count of 1 or more".to_string());
        }
        Ok(())
    }

    /// The HUD line while inside an overrun town: `Reclaim: 7/12 zombies, nest: alive`.
    pub fn hud_line(&self, kills: u32, nests_left: usize) -> String {
        let kills = kills.min(self.kills_needed);
        let nest = if nests_left > 0 { "alive" } else { "destroyed" };
        format!("Reclaim: {kills}/{} zombies, nest: {nest}", self.kills_needed)
    }
}
