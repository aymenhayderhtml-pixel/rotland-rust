//! Shape of data/region.json: the territories, who borders whom, and the daily-tick numbers.

use serde::Deserialize;

/// One territory on the region map.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerritoryDef {
    pub id: String,
    pub name: String,
    /// World x, z of the middle (metres).
    pub center: [f32; 2],
    pub radius: f32,
    /// "town", "city", "wild", "camp", ...
    pub kind: String,
    /// Faction id from data/factions.json, "player", "zombies" or "none".
    pub start_owner: String,
    pub population: u32,
}

/// data/region.json. W1-LOGIC adds the tick numbers as new fields (with serde defaults).
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegionConfig {
    pub territories: Vec<TerritoryDef>,
    /// Pairs of territory ids that touch.
    #[serde(default)]
    pub neighbours: Vec<[String; 2]>,
    #[serde(default = "d_food_per_worker")]
    pub food_per_worker: f32,
    #[serde(default = "d_food_per_person")]
    pub food_per_person: f32,
    #[serde(default = "d_horde_growth")]
    pub horde_growth: f32,
    #[serde(default = "d_horde_migrate_min")]
    pub horde_migrate_min: f32,
    #[serde(default = "d_horde_migrate_chance")]
    pub horde_migrate_chance: f32,
    #[serde(default = "d_horde_migrate_frac")]
    pub horde_migrate_frac: f32,
    #[serde(default = "d_threat_per_horde")]
    pub threat_per_horde: f32,
    #[serde(default = "d_defence_per_pop")]
    pub defence_per_pop: f32,
    #[serde(default = "d_defence_growth")]
    pub defence_growth: f32,
    #[serde(default = "d_threat_from_defence")]
    pub threat_from_defence: f32,
    #[serde(default = "d_takeover_chance")]
    pub takeover_chance: f32,
    #[serde(default = "d_takeover_spare_food")]
    pub takeover_spare_food: f32,
    #[serde(default = "d_takeover_spare_defence")]
    pub takeover_spare_defence: f32,
    #[serde(default = "d_takeover_max_horde")]
    pub takeover_max_horde: f32,
    #[serde(default = "d_overrun_horde_per_pop")]
    pub overrun_horde_per_pop: f32,
}

fn d_food_per_worker() -> f32 { 0.25 }
fn d_food_per_person() -> f32 { 0.10 }
fn d_horde_growth() -> f32 { 0.50 }
fn d_horde_migrate_min() -> f32 { 6.0 }
fn d_horde_migrate_chance() -> f32 { 0.15 }
fn d_horde_migrate_frac() -> f32 { 0.50 }
fn d_threat_per_horde() -> f32 { 0.004 }
fn d_defence_per_pop() -> f32 { 0.08 }
fn d_defence_growth() -> f32 { 0.25 }
fn d_threat_from_defence() -> f32 { 0.08 }
fn d_takeover_chance() -> f32 { 0.05 }
fn d_takeover_spare_food() -> f32 { 25.0 }
fn d_takeover_spare_defence() -> f32 { 0.80 }
fn d_takeover_max_horde() -> f32 { 6.0 }
fn d_overrun_horde_per_pop() -> f32 { 0.50 }

impl RegionConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("region.json: {e}"))
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/region.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn territory(&self, id: &str) -> Option<&TerritoryDef> {
        self.territories.iter().find(|t| t.id == id)
    }
}
