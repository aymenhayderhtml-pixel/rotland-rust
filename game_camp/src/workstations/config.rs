//! Workstation definitions loaded from `data/workstations.json` (V10-W3 B5).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

fn one() -> u32 {
    1
}

fn default_range() -> f32 {
    2.5
}

fn default_max_queue() -> usize {
    4
}

fn default_passive_seconds() -> f32 {
    60.0
}

fn default_passive_max() -> u32 {
    5
}

/// One ingredient or result line: an item id and how many (same shape as recipes.json).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationItem {
    pub id: String,
    #[serde(default = "one")]
    pub count: u32,
}

impl StationItem {
    pub fn new(id: impl Into<String>, count: u32) -> Self {
        Self {
            id: id.into(),
            count,
        }
    }

    /// "2 Iron Ore" style label for prompts.
    pub fn label(&self) -> String {
        format!("{} {}", self.count, self.id.replace('_', " "))
    }
}

/// Skill XP a finished station recipe gives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StationXp {
    pub skill: String,
    pub amount: f32,
}

/// One recipe a workstation can run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StationRecipeDef {
    pub id: String,
    pub name: String,
    pub inputs: Vec<StationItem>,
    pub outputs: Vec<StationItem>,
    /// Seconds the job takes.
    pub seconds: f32,
    pub xp: Option<StationXp>,
}

impl Default for StationRecipeDef {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            seconds: 1.0,
            xp: None,
        }
    }
}

/// A station that makes something by itself over time (rain collector).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PassiveDef {
    pub item: String,
    pub seconds: f32,
    pub max: u32,
}

impl Default for PassiveDef {
    fn default() -> Self {
        Self {
            item: String::new(),
            seconds: default_passive_seconds(),
            max: default_passive_max(),
        }
    }
}

/// One workstation kind: its name, model, reach, recipes and optional passive output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StationDef {
    pub name: String,
    /// Pack model name under assets/models/camp.
    pub model: String,
    /// Metres the player can use it from.
    pub range: f32,
    /// How many jobs may wait in its queue.
    pub max_queue: usize,
    pub recipes: Vec<StationRecipeDef>,
    pub passive: Option<PassiveDef>,
}

impl Default for StationDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            model: String::new(),
            range: default_range(),
            max_queue: default_max_queue(),
            recipes: Vec::new(),
            passive: None,
        }
    }
}

/// Shape of `data/workstations.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkstationsConfigData {
    #[serde(default)]
    pub stations: BTreeMap<String, StationDef>,
}

#[derive(Debug)]
pub enum WorkstationsLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
    Validation(String),
}

impl std::fmt::Display for WorkstationsLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read workstations file: {e}"),
            Self::Parse(e) => write!(f, "could not parse workstations file: {e}"),
            Self::Validation(e) => write!(f, "invalid workstation definition: {e}"),
        }
    }
}

impl std::error::Error for WorkstationsLoadError {}

/// Loader and validator for `data/workstations.json`.
pub struct WorkstationsConfig;

impl WorkstationsConfig {
    /// Loads the real file from the repository root.
    pub fn from_repo() -> Result<WorkstationsConfigData, WorkstationsLoadError> {
        Self::load(&paths::repo_path("data/workstations.json"))
    }

    /// Reads and validates a workstations.json at `path`.
    pub fn load(path: &Path) -> Result<WorkstationsConfigData, WorkstationsLoadError> {
        let text = std::fs::read_to_string(path).map_err(WorkstationsLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses workstations.json text and validates it.
    pub fn from_json(text: &str) -> Result<WorkstationsConfigData, WorkstationsLoadError> {
        let data: WorkstationsConfigData =
            serde_json::from_str(text).map_err(WorkstationsLoadError::Parse)?;
        Self::validate(&data)?;
        Ok(data)
    }

    /// Checks that every station can actually run something and that counts are sane.
    pub fn validate(data: &WorkstationsConfigData) -> Result<(), WorkstationsLoadError> {
        if data.stations.is_empty() {
            return Err(WorkstationsLoadError::Validation(
                "no stations defined".to_string(),
            ));
        }
        for (kind, def) in &data.stations {
            if def.name.is_empty() {
                return Err(WorkstationsLoadError::Validation(format!(
                    "station '{kind}' has no name"
                )));
            }
            if def.range <= 0.0 {
                return Err(WorkstationsLoadError::Validation(format!(
                    "station '{kind}' has range {}, must be above 0",
                    def.range
                )));
            }
            if def.max_queue == 0 {
                return Err(WorkstationsLoadError::Validation(format!(
                    "station '{kind}' has maxQueue 0"
                )));
            }
            if def.recipes.is_empty() && def.passive.is_none() {
                return Err(WorkstationsLoadError::Validation(format!(
                    "station '{kind}' has no recipes and no passive output"
                )));
            }
            if let Some(p) = &def.passive
                && (p.item.is_empty() || p.seconds <= 0.0 || p.max == 0)
            {
                return Err(WorkstationsLoadError::Validation(format!(
                    "station '{kind}' has an invalid passive output"
                )));
            }
            for recipe in &def.recipes {
                if recipe.id.is_empty() || recipe.name.is_empty() {
                    return Err(WorkstationsLoadError::Validation(format!(
                        "station '{kind}' has a recipe without id or name"
                    )));
                }
                if recipe.seconds <= 0.0 {
                    return Err(WorkstationsLoadError::Validation(format!(
                        "recipe '{}' has seconds {}, must be above 0",
                        recipe.id, recipe.seconds
                    )));
                }
                if recipe.inputs.is_empty() || recipe.outputs.is_empty() {
                    return Err(WorkstationsLoadError::Validation(format!(
                        "recipe '{}' needs at least one input and one output",
                        recipe.id
                    )));
                }
                for item in recipe.inputs.iter().chain(recipe.outputs.iter()) {
                    if item.count < 1 {
                        return Err(WorkstationsLoadError::Validation(format!(
                            "recipe '{}' has count {} for '{}', must be at least 1",
                            recipe.id, item.count, item.id
                        )));
                    }
                }
                if let Some(xp) = &recipe.xp
                    && (xp.skill.is_empty() || xp.amount <= 0.0)
                {
                    return Err(WorkstationsLoadError::Validation(format!(
                        "recipe '{}' has invalid XP configuration",
                        recipe.id
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny() -> &'static str {
        r#"{
            "stations": {
                "furnace": {
                    "name": "Furnace",
                    "range": 2.5,
                    "recipes": [
                        {"id": "smelt_iron", "name": "Iron Ingot",
                         "inputs": [{"id": "iron_ore", "count": 2}],
                         "outputs": [{"id": "iron_ingot", "count": 1}],
                         "seconds": 20}
                    ]
                }
            }
        }"#
    }

    #[test]
    fn parses_a_station() {
        let data = WorkstationsConfig::from_json(tiny()).unwrap();
        let furnace = &data.stations["furnace"];
        assert_eq!(furnace.name, "Furnace");
        assert_eq!(furnace.max_queue, 4);
        assert_eq!(furnace.recipes[0].inputs[0].count, 2);
    }

    #[test]
    fn rejects_empty_stations() {
        assert!(WorkstationsConfig::from_json(r#"{"stations": {}}"#).is_err());
    }

    #[test]
    fn rejects_bad_seconds() {
        let text = tiny().replace("\"seconds\": 20", "\"seconds\": 0");
        assert!(WorkstationsConfig::from_json(&text).is_err());
    }
}
