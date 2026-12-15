//! Shape of data/journal.json and its loader.

use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::category::JournalCategory;
use super::entry::JournalEntry;

fn default_zombie_metres() -> f32 {
    45.0 // data: journal.json see.zombieMetres
}

fn default_animal_metres() -> f32 {
    40.0 // data: journal.json see.animalMetres
}

fn default_ore_metres() -> f32 {
    18.0 // data: journal.json see.oreMetres
}

/// How close something must be to count as seen. Numbers live in data/journal.json `see`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SeeDistances {
    #[serde(default = "default_zombie_metres")]
    pub zombie_metres: f32,
    #[serde(default = "default_animal_metres")]
    pub animal_metres: f32,
    #[serde(default = "default_ore_metres")]
    pub ore_metres: f32,
}

impl Default for SeeDistances {
    fn default() -> Self {
        Self {
            zombie_metres: default_zombie_metres(),
            animal_metres: default_animal_metres(),
            ore_metres: default_ore_metres(),
        }
    }
}

impl SeeDistances {
    /// The see distance of one page (0 for pages that unlock on an action, not on sight).
    pub fn metres(&self, category: JournalCategory) -> f32 {
        match category {
            JournalCategory::Zombies => self.zombie_metres,
            JournalCategory::Animals => self.animal_metres,
            JournalCategory::Ores => self.ore_metres,
            JournalCategory::Recipes | JournalCategory::Factions | JournalCategory::Notes | JournalCategory::Fragments => 0.0,
        }
    }
}

/// Shape of data/journal.json: the see distances and one entry list per page.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct JournalData {
    pub see: SeeDistances,
    pub zombies: Vec<JournalEntry>,
    pub animals: Vec<JournalEntry>,
    pub ores: Vec<JournalEntry>,
    pub recipes: Vec<JournalEntry>,
    pub factions: Vec<JournalEntry>,
    pub notes: Vec<JournalEntry>,
    /// V3 W6: one entry per mystery fragment, unlocked on its first read.
    pub fragments: Vec<JournalEntry>,
}

impl JournalData {
    /// Parses and checks the JSON text of data/journal.json.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let data: Self =
            serde_json::from_str(text).map_err(|e| format!("data/journal.json: {e}"))?;
        data.validate()?;
        Ok(data)
    }

    /// Reads data/journal.json from a path.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Reads the repo's data/journal.json.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/journal.json"))
    }

    /// Every id is non-empty and used once per page.
    pub fn validate(&self) -> Result<(), String> {
        for category in JournalCategory::ALL {
            let mut ids = HashSet::new();
            for entry in self.entries(category) {
                if entry.id.is_empty() {
                    return Err(format!("{}: an entry has no id", category.key()));
                }
                if !ids.insert(entry.id.as_str()) {
                    return Err(format!(
                        "{}: id '{}' is used twice",
                        category.key(),
                        entry.id
                    ));
                }
            }
        }
        Ok(())
    }

    /// The entries of one page, in file order.
    pub fn entries(&self, category: JournalCategory) -> &[JournalEntry] {
        match category {
            JournalCategory::Zombies => &self.zombies,
            JournalCategory::Animals => &self.animals,
            JournalCategory::Ores => &self.ores,
            JournalCategory::Recipes => &self.recipes,
            JournalCategory::Factions => &self.factions,
            JournalCategory::Notes => &self.notes,
            JournalCategory::Fragments => &self.fragments,
        }
    }

    /// One entry of a page by id.
    pub fn entry(&self, category: JournalCategory, id: &str) -> Option<&JournalEntry> {
        self.entries(category).iter().find(|entry| entry.id == id)
    }

    /// How many entries a page has.
    pub fn count(&self, category: JournalCategory) -> usize {
        self.entries(category).len()
    }
}
