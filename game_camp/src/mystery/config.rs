//! The fragments of the mystery, read from data/mystery.json (V3 W6). Text and places live in the data.

use serde::{Deserialize, Serialize};

/// What a fragment is: a paper note, a symbol carved or painted on something, or a strange place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FragmentKind {
    Note,
    Symbol,
    Place,
}

/// One fragment: its line and where it lies.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fragment {
    pub id: String,
    pub kind: FragmentKind,
    pub text: String,
    /// A territory id (data/region.json) or an inside world id.
    #[serde(rename = "where")]
    pub location: String,
    /// Metres from the territory centre, or from the inside world's origin.
    pub pos: [f32; 2],
}

/// The whole mystery from data/mystery.json.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MysteryConfig {
    pub fragments: Vec<Fragment>,
    /// Scale of the note and symbol props.
    #[serde(default = "default_scale")]
    pub prop_scale: f32,
}

fn default_scale() -> f32 {
    1.0
}

impl MysteryConfig {
    /// Parses and checks the JSON text of data/mystery.json.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let config: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        config.validate()?;
        Ok(config)
    }

    /// Reads the repo's data/mystery.json.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/mystery.json");
        let raw = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Checks: at least one fragment, ids unique and not empty, text and place not empty.
    pub fn validate(&self) -> Result<(), String> {
        if self.fragments.is_empty() {
            return Err("no fragments".into());
        }
        let mut seen = std::collections::BTreeSet::new();
        for f in &self.fragments {
            if f.id.is_empty() || f.text.is_empty() || f.location.is_empty() {
                return Err(format!("fragment '{}' has an empty field", f.id));
            }
            if !seen.insert(f.id.as_str()) {
                return Err(format!("fragment id '{}' is used twice", f.id));
            }
        }
        Ok(())
    }

    /// How many fragments the mystery has.
    pub fn total(&self) -> usize {
        self.fragments.len()
    }

    pub fn find(&self, id: &str) -> Option<&Fragment> {
        self.fragments.iter().find(|f| f.id == id)
    }
}
