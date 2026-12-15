//! Shield tuning loaded from `data/shields.json` (V10 C7).

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

/// One shield in `data/shields.json`, keyed by its item id.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShieldDef {
    /// Full width of the front cone that blocks, in degrees.
    pub block_arc_deg: f32,
    /// Share of melee damage stopped by a block (0..1).
    pub melee_block: f32,
    /// Share of bullet damage stopped by a block (0 = bullets pass).
    pub bullet_block: f32,
    /// Blocked hits before the shield breaks.
    pub max_hits: u32,
    /// Walk speed multiplier while the shield is raised.
    pub walk_mul: f32,
    /// Stamina spent per blocked hit.
    pub stamina_per_hit: f32,
}

/// All shields, keyed by item id.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct ShieldsConfig {
    pub shields: BTreeMap<String, ShieldDef>,
}

impl ShieldsConfig {
    /// Parses shield tuning from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("invalid shields.json: {e}"))
    }

    /// Loads `data/shields.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/shields.json");
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// The shield for an item id, if that item is a shield.
    pub fn get(&self, item_id: &str) -> Option<&ShieldDef> {
        self.shields.get(item_id)
    }
}

/// The running game's shield tuning, loaded once (V10 P3 RG: shared by the app and the raiders).
pub fn shared() -> &'static ShieldsConfig {
    static CFG: OnceLock<ShieldsConfig> = OnceLock::new();
    CFG.get_or_init(|| ShieldsConfig::from_repo().unwrap_or_default())
}
