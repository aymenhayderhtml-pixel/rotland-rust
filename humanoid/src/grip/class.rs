//! Weapon grip classes and their mapping from stance classes.

use crate::stance::StanceClass;

/// Weapon class key matching `data/grips.json` and `data/stances.json`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GripClass {
    #[default]
    None,
    Pistol,
    Rifle,
    Shotgun,
    Melee1H,
    Melee2H,
    Spear,
    Bow,
    Rod,
}

impl GripClass {
    /// Maps a `StanceClass` to the corresponding `GripClass`.
    pub fn from_stance(stance: StanceClass) -> Self {
        match stance {
            StanceClass::Pistol => Self::Pistol,
            StanceClass::Rifle => Self::Rifle,
            StanceClass::Shotgun => Self::Shotgun,
            StanceClass::Melee1H => Self::Melee1H,
            StanceClass::Melee2H => Self::Melee2H,
            StanceClass::Spear => Self::Spear,
            StanceClass::Bow => Self::Bow,
            StanceClass::Rod => Self::Rod,
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Pistol => "pistol",
            Self::Rifle => "rifle",
            Self::Shotgun => "shotgun",
            Self::Melee1H => "melee_1h",
            Self::Melee2H => "melee_2h",
            Self::Spear => "spear",
            Self::Bow => "bow",
            Self::Rod => "rod",
        }
    }
}
