//! Town threat (R95): every town grows more threatened each day. Caravans calm it down.
//! At `overrunAt` the town is overrun for good. Numbers come from data/town_threat.json.

use serde::{Deserialize, Serialize};

/// Float rounding tolerance for the threat sum (0.01 added 100 times may land just under 1.0).
// new: DECISIONS 2026-12-06 (float rounding tolerance for the threat sum, not a game number)
const THREAT_EPS: f64 = 1e-9;

/// Threat numbers from data/town_threat.json (and the threat block of data/day_sim.json).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThreatConfig {
    pub rise_rate_per_day: f64,
    pub caravan_relief: f64,
    pub overrun_at: f64,
    pub start_threat: f64,
}

impl ThreatConfig {
    /// Reads data/town_threat.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/town_threat.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the threat numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks every number is finite and in range.
    pub fn validate(&self) -> Result<(), String> {
        let finite = [self.rise_rate_per_day, self.caravan_relief, self.overrun_at, self.start_threat]
            .iter()
            .all(|v| v.is_finite());
        if !finite {
            return Err("threat numbers must be finite".to_string());
        }
        if self.rise_rate_per_day < 0.0 || self.caravan_relief < 0.0 {
            return Err("threat rates must be 0 or more".to_string());
        }
        if self.overrun_at <= 0.0 {
            return Err("threat overrunAt must be above 0".to_string());
        }
        if self.start_threat < 0.0 || self.start_threat >= self.overrun_at {
            return Err("threat startThreat must be from 0 up to overrunAt".to_string());
        }
        Ok(())
    }
}

/// One town's threat. `overrun` never goes back to false.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TownThreat {
    pub level: f64,
    pub overrun: bool,
}

/// Something that happened to a town's threat. Shown as a one-line message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThreatEvent {
    CaravanArrived { town: String, units: u32 },
    TownFell { town: String },
}

impl TownThreat {
    /// A new town at the starting threat.
    pub fn start(cfg: &ThreatConfig) -> Self {
        Self { level: cfg.start_threat, overrun: false }
    }

    /// One day of growth. Overrun towns do not grow. Returns TownFell on the day the town falls.
    pub fn rise_one_day(&mut self, town: &str, cfg: &ThreatConfig) -> Option<ThreatEvent> {
        if self.overrun {
            return None;
        }
        self.level += cfg.rise_rate_per_day;
        if self.level + THREAT_EPS >= cfg.overrun_at {
            self.level = cfg.overrun_at;
            self.overrun = true;
            return Some(ThreatEvent::TownFell { town: town.to_string() });
        }
        None
    }

    /// A caravan of `units` food reached the town: its threat drops by the relief, never below 0.
    /// An overrun town stays overrun.
    pub fn caravan_arrives(&mut self, town: &str, units: u32, cfg: &ThreatConfig) -> ThreatEvent {
        if !self.overrun {
            self.level = (self.level - cfg.caravan_relief).max(0.0);
        }
        ThreatEvent::CaravanArrived { town: town.to_string(), units }
    }

    /// Adds threat (negative takes it away), never below 0. V10 W4 Z3: plague nests push it up
    /// every day and destroying one calms the town down. An overrun town does not change.
    pub fn add_threat(&mut self, delta: f64) {
        if self.overrun || !delta.is_finite() {
            return;
        }
        self.level = (self.level + delta).max(0.0);
    }

    /// Marks the town overrun (v3 W2 region link): it is overrun and its threat is `level`.
    pub fn overrun(&mut self, level: f64) {
        self.overrun = true;
        self.level = if level.is_finite() { level.max(0.0) } else { 0.0 };
    }

    /// Frees an overrun town (V10 N6 reclaim): not overrun any more, threat set to `level`.
    pub fn reclaim(&mut self, level: f64) {
        self.overrun = false;
        self.level = if level.is_finite() { level.max(0.0) } else { 0.0 };
    }
}
