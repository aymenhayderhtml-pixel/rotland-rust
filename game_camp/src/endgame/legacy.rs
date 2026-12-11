//! Legacy boons: kept across New Games in a file next to the saves. The caller gives the path.

use std::collections::BTreeSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::config::{BoonDef, EndgameConfig};

/// File name of the legacy file inside the save folder.
pub const LEGACY_FILE: &str = "endgame_legacy.json";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Legacy {
    /// Ids of the boons unlocked by endings reached in any run.
    unlocked: BTreeSet<String>,
}

impl Legacy {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads the file. A missing or damaged file gives an empty legacy.
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    /// Writes the file through a temp file so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let raw = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, raw)?;
        std::fs::rename(&tmp, path)
    }

    /// Unlocks the boon of `ending_id`. Returns true when it was not unlocked before.
    pub fn unlock_for_ending(&mut self, cfg: &EndgameConfig, ending_id: &str) -> bool {
        match cfg.ending(ending_id) {
            Some(ending) => self.unlocked.insert(ending.boon.id.clone()),
            None => false,
        }
    }

    /// The unlocked boons to pick from on the New Game screen, in config order.
    pub fn offers<'a>(&self, cfg: &'a EndgameConfig) -> Vec<&'a BoonDef> {
        cfg.endings
            .iter()
            .map(|e| &e.boon)
            .filter(|b| self.unlocked.contains(&b.id))
            .collect()
    }
}
