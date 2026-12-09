//! The seven clothing layers (V10 S2).

use serde::{Deserialize, Serialize};

/// One layer clothing can be worn on. The ids are the keys used by
/// `data/clothing.json` and by the `clothing` save.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClothingSlot {
    Head,
    /// The shirt or undershirt worn under the jacket.
    Torso,
    Jacket,
    Legs,
    Boots,
    Gloves,
    /// Mask, scarf or bandana.
    Face,
}

impl ClothingSlot {
    /// Every layer, in the order shown on the bag screen.
    pub const ALL: [ClothingSlot; 7] = [
        Self::Head,
        Self::Torso,
        Self::Jacket,
        Self::Legs,
        Self::Boots,
        Self::Gloves,
        Self::Face,
    ];

    /// Number of layers (the size of the state arrays).
    pub const COUNT: usize = 7;

    /// Position in the state arrays (0..COUNT).
    pub fn index(self) -> usize {
        match self {
            Self::Head => 0,
            Self::Torso => 1,
            Self::Jacket => 2,
            Self::Legs => 3,
            Self::Boots => 4,
            Self::Gloves => 5,
            Self::Face => 6,
        }
    }

    /// The data and save id, such as `"head"`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Head => "head",
            Self::Torso => "torso",
            Self::Jacket => "jacket",
            Self::Legs => "legs",
            Self::Boots => "boots",
            Self::Gloves => "gloves",
            Self::Face => "face",
        }
    }

    /// The short label the bag screen shows.
    pub fn name(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Torso => "Shirt",
            Self::Jacket => "Jacket",
            Self::Legs => "Legs",
            Self::Boots => "Boots",
            Self::Gloves => "Gloves",
            Self::Face => "Face",
        }
    }

    /// Parses a slot id; `None` for an unknown one.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.id() == id)
    }
}
