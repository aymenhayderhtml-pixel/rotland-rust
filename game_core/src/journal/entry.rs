//! One journal entry from data/journal.json.

use serde::{Deserialize, Serialize};

/// One entry of a journal page: a zombie kind, an animal species, an ore, a recipe, a faction
/// or a note. The id matches the id used by that system's own data file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JournalEntry {
    /// Id of the thing: a zombie type, an animal species, an ore key, a recipe id, a faction id.
    pub id: String,
    /// Title shown in the entry list.
    #[serde(default)]
    pub name: String,
    /// The page text.
    #[serde(default)]
    pub text: String,
    /// What hurts it most (zombies only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weak: Option<String>,
}

impl JournalEntry {
    /// A plain entry with no weak spot.
    pub fn new(id: impl Into<String>, name: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            text: text.into(),
            weak: None,
        }
    }
}
