//! The journal pages, in tab order.

use serde::{Deserialize, Serialize};

/// One page of the journal. The key is used in data/journal.json and in the save.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
pub enum JournalCategory {
    #[default]
    Zombies,
    Animals,
    Ores,
    Recipes,
    Factions,
    Notes,
    /// The mystery's found lines (V3 W6), unlocked by reading a fragment.
    Fragments,
}

impl JournalCategory {
    /// Every page, in the order the journal screen shows its tabs.
    pub const ALL: [JournalCategory; 7] = [
        JournalCategory::Zombies,
        JournalCategory::Animals,
        JournalCategory::Ores,
        JournalCategory::Recipes,
        JournalCategory::Factions,
        JournalCategory::Notes,
        JournalCategory::Fragments,
    ];

    /// The key of the page in data/journal.json and in the save.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Zombies => "zombies",
            Self::Animals => "animals",
            Self::Ores => "ores",
            Self::Recipes => "recipes",
            Self::Factions => "factions",
            Self::Notes => "notes",
            Self::Fragments => "fragments",
        }
    }

    /// The tab label on the journal screen.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Zombies => "Zombies",
            Self::Animals => "Animals",
            Self::Ores => "Ores & minerals",
            Self::Recipes => "Recipes",
            Self::Factions => "Factions",
            Self::Notes => "Notes",
            Self::Fragments => "Fragments",
        }
    }

    /// The page with this key, None for an unknown key.
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|category| category.key() == key)
    }
}
