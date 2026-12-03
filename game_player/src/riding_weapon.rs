//! Which weapons may be used from the saddle (pure).
//!
//! Pistols and one-handed melee work while riding. Two-handed weapons need both
//! hands, so the rider must get off first. Bows and grenades are blocked too.
//! The notice texts come from `data/riding_weapons.json`.

use serde::Deserialize;

/// True when a weapon of this kind may be used from the saddle.
/// Only kind "gun" or "melee" that is not two-handed is allowed.
pub fn weapon_allowed_on_horse(kind: &str, two_handed: bool) -> bool {
    (kind == "gun" || kind == "melee") && !two_handed
}

/// Notice texts for the saddle rule, loaded from `data/riding_weapons.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RidingWeaponText {
    /// Shown when a two-handed melee or gun is tried from the saddle.
    pub blocked_notice: String,
    /// Shown for bows and grenades (used by the riding weapon wiring).
    pub must_be_on_foot_notice: String,
}

impl RidingWeaponText {
    /// Parses the JSON text of `data/riding_weapons.json`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    /// Loads `data/riding_weapons.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/riding_weapons.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}

impl Default for RidingWeaponText {
    fn default() -> Self {
        Self {
            blocked_notice: "Get off to use a two-handed weapon.".into(),
            must_be_on_foot_notice: "Get off to throw or shoot that.".into(),
        }
    }
}

/// None when the weapon may be used from the saddle, else the notice to show.
pub fn saddle_refusal<'a>(kind: &str, two_handed: bool, text: &'a RidingWeaponText) -> Option<&'a str> {
    if weapon_allowed_on_horse(kind, two_handed) {
        None
    } else {
        Some(&text.blocked_notice)
    }
}
