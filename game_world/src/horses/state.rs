//! Core horse state types: coat variants, companion modes, tamed horse, and wild taming state.

use std::fmt;

use game_player::horse_gear::Breed;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Available coat colors for wild and tamed horses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HorseCoat {
    #[default]
    Bay,
    Chestnut,
    Black,
    Dapple,
}

impl HorseCoat {
    /// All four coat variants in canonical index order (0..4).
    pub fn all() -> &'static [HorseCoat] {
        &[Self::Bay, Self::Chestnut, Self::Black, Self::Dapple]
    }

    /// Asset model name for this coat (`horse_bay`, `horse_chestnut`, `horse_black`, `horse_dapple`).
    pub fn model_name(&self) -> &'static str {
        match self {
            Self::Bay => "horse_bay",
            Self::Chestnut => "horse_chestnut",
            Self::Black => "horse_black",
            Self::Dapple => "horse_dapple",
        }
    }

    /// Human-readable coat label for HUD and prompts.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Bay => "Bay",
            Self::Chestnut => "Chestnut",
            Self::Black => "Black",
            Self::Dapple => "Dapple",
        }
    }

    /// Parses a coat name case-insensitively (accepts `"bay"` or `"horse_bay"`), defaulting to `Bay`.
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "chestnut" | "horse_chestnut" => Self::Chestnut,
            "black" | "horse_black" => Self::Black,
            "dapple" | "horse_dapple" => Self::Dapple,
            _ => Self::Bay,
        }
    }
}

impl fmt::Display for HorseCoat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Companion behavior order for a tamed horse (`E` toggles Follow / Stay).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HorseMode {
    #[default]
    Follow,
    Stay,
}

impl HorseMode {
    /// Human-readable mode label.
    pub fn label(&self) -> &'static str {
        match self {
            Self::Follow => "Follow",
            Self::Stay => "Stay",
        }
    }

    /// Parses a mode string case-insensitively, defaulting to `Follow`.
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "stay" => Self::Stay,
            _ => Self::Follow,
        }
    }
}

impl fmt::Display for HorseMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Persistent state of a player's tamed horse.
#[derive(Clone, Debug, PartialEq)]
pub struct TamedHorse {
    pub id: u64,
    pub wild_uid: Option<u64>,
    pub coat: HorseCoat,
    pub name: String,
    pub mode: HorseMode,
    pub position: Vec3,
    pub yaw: f32,
    pub clip: String,
    pub speed: f32,
}

impl TamedHorse {
    /// The horse's breed (V10 V7): seeded by its id, so the same horse always keeps the same breed.
    /// The saved record keeps it too; this is the one place it is worked out.
    pub fn breed(&self) -> Breed {
        Breed::for_seed(self.id)
    }
}

/// Per-horse taming progress while a wild horse is being approached and fed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WildTameState {
    pub trust: f32,
    pub feeds: u32,
    pub eat_timer: f32,
    pub feed_cooldown: f32,
    pub calm_trust: f32,
    pub spooked: bool,
    pub spook_timer: f32,
}

/// Result of a taming tick or scare event for a wild horse.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TameOutcome {
    #[default]
    None,
    Eating,
    Fed { trust: f32, feeds: u32 },
    Tamed,
    Spooked { rear: bool, trust: f32 },
}
