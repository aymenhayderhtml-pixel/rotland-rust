//! The player's journal: which entries are unlocked, and the save/load of that list.

use std::collections::BTreeSet;

use serde_json::Value;

use super::category::JournalCategory;
use super::data::JournalData;
use super::entry::JournalEntry;

/// Save key of the journal in `systems.extra`.
pub const JOURNAL_SAVE_ID: &str = "journal";

/// The auto journal. The text comes from data/journal.json; only the unlocked ids are saved.
#[derive(Clone, Debug, PartialEq)]
pub struct Journal {
    data: JournalData,
    /// `"<category>/<id>"` of every unlocked entry.
    seen: BTreeSet<String>,
}

impl Default for Journal {
    fn default() -> Self {
        Self::new(JournalData::default())
    }
}

impl Journal {
    /// A journal with the given text and nothing unlocked yet.
    pub fn new(data: JournalData) -> Self {
        Self {
            data,
            seen: BTreeSet::new(),
        }
    }

    /// Loads the real data/journal.json.
    pub fn from_repo() -> Result<Self, String> {
        Ok(Self::new(JournalData::from_repo()?))
    }

    pub fn data(&self) -> &JournalData {
        &self.data
    }

    // --- Unlocking ---

    /// Unlocks one entry. Returns true the first time it happens (false when already there or
    /// when the data has no such entry).
    pub fn unlock(&mut self, category: JournalCategory, id: &str) -> bool {
        if self.data.entry(category, id).is_none() {
            return false;
        }
        self.seen.insert(entry_key(category, id))
    }

    /// True when the entry is unlocked.
    pub fn has(&self, category: JournalCategory, id: &str) -> bool {
        self.seen.contains(&entry_key(category, id))
    }

    /// A zombie kind was seen.
    pub fn see_zombie(&mut self, kind: &str) -> bool {
        self.unlock(JournalCategory::Zombies, kind)
    }

    /// An animal species was seen.
    pub fn see_animal(&mut self, species: &str) -> bool {
        self.unlock(JournalCategory::Animals, species)
    }

    /// An ore rock was seen or mined.
    pub fn mine_ore(&mut self, ore: &str) -> bool {
        self.unlock(JournalCategory::Ores, ore)
    }

    /// A recipe was first crafted.
    pub fn learn_recipe(&mut self, recipe: &str) -> bool {
        self.unlock(JournalCategory::Recipes, recipe)
    }

    /// A faction was met (its standing changed from where it started).
    pub fn meet_faction(&mut self, faction: &str) -> bool {
        self.unlock(JournalCategory::Factions, faction)
    }

    // --- Reading ---

    /// The unlocked entries of a page, in data/journal.json order.
    pub fn entries(&self, category: JournalCategory) -> Vec<&JournalEntry> {
        self.data
            .entries(category)
            .iter()
            .filter(|entry| self.has(category, &entry.id))
            .collect()
    }

    /// How many entries of a page are unlocked.
    pub fn unlocked_count(&self, category: JournalCategory) -> usize {
        self.data
            .entries(category)
            .iter()
            .filter(|entry| self.has(category, &entry.id))
            .count()
    }

    /// How many entries a page has in total.
    pub fn total_count(&self, category: JournalCategory) -> usize {
        self.data.count(category)
    }

    /// How close a zombie must be to be recorded as seen.
    pub fn see_zombie_metres(&self) -> f32 {
        self.data.see.zombie_metres
    }

    /// How close an animal must be to be recorded as seen.
    pub fn see_animal_metres(&self) -> f32 {
        self.data.see.animal_metres
    }

    /// How close an ore rock must be to be recorded as seen.
    pub fn see_ore_metres(&self) -> f32 {
        self.data.see.ore_metres
    }

    // --- Save / load ---

    /// The save value: `{"seen": ["zombies/walker", ...]}`.
    pub fn to_save(&self) -> Value {
        serde_json::json!({ "seen": self.seen.iter().collect::<Vec<&String>>() })
    }

    /// Reads a save value. Entries that no longer exist in data/journal.json are dropped, so an
    /// old save still loads after the data changes.
    pub fn from_save(&mut self, value: &Value) {
        self.seen.clear();
        let Some(list) = value.get("seen").and_then(|v| v.as_array()) else {
            return;
        };
        for item in list {
            let Some(key) = item.as_str() else { continue };
            let Some((category, id)) = key.split_once('/') else {
                continue;
            };
            let Some(category) = JournalCategory::from_key(category) else {
                continue;
            };
            if self.data.entry(category, id).is_some() {
                self.seen.insert(key.to_string());
            }
        }
    }
}

/// The save key of one entry.
fn entry_key(category: JournalCategory, id: &str) -> String {
    format!("{}/{}", category.key(), id)
}
