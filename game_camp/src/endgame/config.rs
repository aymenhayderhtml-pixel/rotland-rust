//! Endgame numbers and texts, read from `data/endgame.json`.

use serde::Deserialize;

/// What a boon gives on the next New Game.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BoonKind {
    /// Extra items in the starting bag.
    Item { item: String, count: u32 },
    /// Extra experience gained, in percent.
    XpPercent { percent: f32 },
    /// A dog at the start.
    Dog,
}

/// One small reward unlocked by an ending.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoonDef {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub kind: BoonKind,
}

/// One victory path and the screen it shows.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EndingDef {
    pub id: String,
    pub title: String,
    pub text: String,
    pub boon: BoonDef,
}

/// Shape of `data/endgame.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EndgameConfig {
    pub rescue_choice: String,
    pub rebuild_towns: u32,
    pub purge_bosses: u32,
    pub endings: Vec<EndingDef>,
}

impl EndgameConfig {
    /// Parses and checks the JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(raw).map_err(|e| format!("endgame.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Reads the repo's `data/endgame.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/endgame.json");
        let raw = std::fs::read_to_string(&path).map_err(|e| format!("endgame.json: {e}"))?;
        Self::from_json(&raw)
    }

    /// Checks ids are unique and the numbers are usable.
    pub fn validate(&self) -> Result<(), String> {
        if self.rebuild_towns == 0 || self.purge_bosses == 0 {
            return Err("endgame.json: rebuildTowns and purgeBosses must be above 0".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for e in &self.endings {
            if !seen.insert(e.id.as_str()) {
                return Err(format!("endgame.json: ending id {} twice", e.id));
            }
        }
        Ok(())
    }

    /// The ending with this id.
    pub fn ending(&self, id: &str) -> Option<&EndingDef> {
        self.endings.iter().find(|e| e.id == id)
    }
}
