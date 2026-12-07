//! Pure camp values: upgrade levels, tower corners and wall looks.

use serde::{Deserialize, Serialize};

/// Upgrade levels for the camp lines (pure values so `world` does not depend on `game`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CampLevels {
    pub walls: u8,
    pub guards: u8,
    pub workshop: u8,
    pub traders: u8,
    #[serde(default)]
    pub gunsmith: u8,
}

/// One tower corner position and local orientation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TowerCorner {
    pub x: f32,
    pub z: f32,
    #[serde(default)]
    pub yaw: f32,
}

/// Visual damage state of the camp perimeter walls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallLook {
    #[default]
    Whole,
    Damaged,
    Breached,
}

impl WallLook {
    /// Computes the wall look from current HP, max HP, and the damaged threshold fraction.
    pub fn from_hp(hp: f32, max: f32, damaged_below: f32) -> Self {
        if max <= 0.0 {
            Self::Whole
        } else if hp <= 0.0 {
            Self::Breached
        } else if hp / max < damaged_below {
            Self::Damaged
        } else {
            Self::Whole
        }
    }
}

/// Visual state of camp walls and the siege warning smoke prop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CampNightLook {
    pub wall: WallLook,
    pub red_smoke: bool,
}
