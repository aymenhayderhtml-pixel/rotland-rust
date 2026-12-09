//! Ammo variants (V10 C3): hollow point, armor piercing, shotgun slug/buckshot and fire arrows.
//! This file holds the rules and `data/ammo_types.json`; the live shot code applies them.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// What one ammo item does to a hit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmmoEffect {
    #[default]
    Standard,
    HollowPoint,
    ArmorPiercing,
    Slug,
    Buckshot,
    Fire,
}

impl AmmoEffect {
    /// Short tag put on a `DamageInfo` damage type, e.g. `"bullet_ap"`.
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Standard => "",
            Self::HollowPoint => "hp",
            Self::ArmorPiercing => "ap",
            Self::Slug => "slug",
            Self::Buckshot => "buck",
            Self::Fire => "fire",
        }
    }

    /// Reads an effect back from a damage type tag (`"shotgun_slug"` -> Slug).
    pub fn from_tag(tag: &str) -> Self {
        if tag.ends_with("_ap") {
            Self::ArmorPiercing
        } else if tag.ends_with("_hp") {
            Self::HollowPoint
        } else if tag.ends_with("_slug") {
            Self::Slug
        } else if tag.ends_with("_fire") {
            Self::Fire
        } else {
            Self::Standard
        }
    }
}

/// One ammo variant from `data/ammo_types.json`, keyed by the ammo item id.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AmmoDef {
    /// The key in `data/ammo_types.json` (the ammo item id in `data/items.json`).
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub effect: AmmoEffect,
    /// Damage scale of one hit.
    pub damage_mult: f32,
    /// Extra scale against a target's armor (the riot plate). 1 keeps the armor as it is.
    pub armored_mult: f32,
    /// True: ignore the target's armor completely (armor piercing).
    pub ignore_armor: bool,
    /// Pellets per shot. 0 keeps the weapon's own count (buckshot), 1 is a single slug.
    pub pellets: u32,
    /// Range scale.
    pub range_mult: f32,
    /// True: the hit should set the target on fire (no burn system yet, so it is extra damage).
    pub burn: bool,
}

impl Default for AmmoDef {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            effect: AmmoEffect::Standard,
            damage_mult: 1.0,
            armored_mult: 1.0,
            ignore_armor: false,
            pellets: 0,
            range_mult: 1.0,
            burn: false,
        }
    }
}

impl AmmoDef {
    /// Damage of one hit after this ammo.
    pub fn damage(&self, base: f32) -> f32 {
        base * self.damage_mult
    }

    /// Range of one shot after this ammo.
    pub fn range(&self, base: f32) -> f32 {
        base * self.range_mult
    }

    /// Pellets for one shot: the ammo's own count, or the weapon's when the ammo sets none.
    pub fn pellets_or(&self, weapon_pellets: u32) -> u32 {
        if self.pellets == 0 {
            weapon_pellets.max(1)
        } else {
            self.pellets
        }
    }

    /// The target's armor multiplier after this ammo. Armor piercing ignores it; hollow point
    /// makes it worse.
    pub fn armor_multiplier(&self, base_armor: f32) -> f32 {
        if self.ignore_armor {
            1.0
        } else {
            base_armor * self.armored_mult
        }
    }

    /// Damage type of one hit, so the live hit code can read the ammo back.
    pub fn damage_tag(&self, base: &str) -> String {
        match self.effect {
            // A slug keeps the plain "shotgun" tag: it is still a strong hit for limb loss.
            AmmoEffect::Standard | AmmoEffect::Buckshot | AmmoEffect::Slug => base.to_string(),
            other => format!("{base}_{}", other.tag()),
        }
    }
}

/// The armor multiplier a hit of this damage tag gets on top of the target's own armor.
/// Armor piercing ignores the plate; hollow point is worse against it.
pub fn armor_mult_for_tag(tag: &str, base_armor: f32) -> f32 {
    match AmmoEffect::from_tag(tag) {
        AmmoEffect::ArmorPiercing => 1.0,
        // data: data/ammo_types.json hollow point armoredMult
        AmmoEffect::HollowPoint => base_armor * 0.5,
        _ => base_armor,
    }
}

/// Every ammo variant from `data/ammo_types.json`, keyed by item id.
#[derive(Clone, Debug, Default)]
pub struct AmmoRegistry {
    defs: BTreeMap<String, AmmoDef>,
}

#[derive(Debug)]
pub enum AmmoLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
}

impl std::fmt::Display for AmmoLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AmmoLoadError::Io(e) => write!(f, "could not read ammo file: {e}"),
            AmmoLoadError::Parse(e) => write!(f, "could not parse ammo file: {e}"),
        }
    }
}

impl std::error::Error for AmmoLoadError {}

impl AmmoRegistry {
    /// Loads `data/ammo_types.json` from the repository root.
    pub fn from_repo() -> Result<Self, AmmoLoadError> {
        Self::load(&paths::repo_path("data/ammo_types.json"))
    }

    /// Reads an ammo file at `path`.
    pub fn load(path: &Path) -> Result<Self, AmmoLoadError> {
        let text = std::fs::read_to_string(path).map_err(AmmoLoadError::Io)?;
        Self::from_json(&text).map_err(AmmoLoadError::Parse)
    }

    /// Parses ammo JSON text. Each entry's `id` is set from its key.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        let mut defs: BTreeMap<String, AmmoDef> = serde_json::from_str(text)?;
        for (id, def) in defs.iter_mut() {
            def.id = id.clone();
        }
        Ok(Self { defs })
    }

    /// The ammo variant with this item id, or None.
    pub fn get(&self, id: &str) -> Option<&AmmoDef> {
        self.defs.get(id)
    }

    pub fn len(&self) -> usize {
        self.defs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// Every ammo variant, in id order.
    pub fn iter(&self) -> impl Iterator<Item = &AmmoDef> {
        self.defs.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> AmmoRegistry {
        AmmoRegistry::from_json(
            r#"{
                "pistol_ammo": { "name": "9mm FMJ", "effect": "standard" },
                "pistol_hp": { "name": "9mm HP", "effect": "hollow_point", "damageMult": 1.25, "armoredMult": 0.5 },
                "pistol_ap": { "name": "9mm AP", "effect": "armor_piercing", "damageMult": 0.9, "ignoreArmor": true },
                "slugs": { "name": "Slug", "effect": "slug", "damageMult": 6.0, "pellets": 1, "rangeMult": 3.0 }
            }"#,
        )
        .expect("ammo json")
    }

    #[test]
    fn ids_come_from_the_json_keys() {
        let reg = registry();
        assert_eq!(reg.len(), 4);
        assert_eq!(reg.get("pistol_hp").expect("hp").id, "pistol_hp");
        assert!(reg.get("nope").is_none());
    }

    #[test]
    fn hollow_point_hits_harder_and_loses_to_armor() {
        let hp = registry().get("pistol_hp").expect("hp").clone();
        assert!((hp.damage(30.0) - 37.5).abs() < 1e-5);
        // The riot plate (0.25) is halved again by hollow point.
        assert!((hp.armor_multiplier(0.25) - 0.125).abs() < 1e-5);
    }

    #[test]
    fn armor_piercing_ignores_the_plate() {
        let ap = registry().get("pistol_ap").expect("ap").clone();
        assert!((ap.armor_multiplier(0.25) - 1.0).abs() < 1e-5);
        // ... but it is a little weaker on a plain target.
        assert!((ap.damage(30.0) - 27.0).abs() < 1e-5);
    }

    #[test]
    fn slug_is_one_big_long_range_pellet_and_buckshot_keeps_the_count() {
        let slugs = registry().get("slugs").expect("slugs").clone();
        assert_eq!(slugs.pellets_or(8), 1);
        assert!((slugs.damage(12.0) - 72.0).abs() < 1e-5);
        assert!((slugs.range(25.0) - 75.0).abs() < 1e-5);
        let plain = registry().get("pistol_ammo").expect("plain").clone();
        assert_eq!(plain.pellets_or(8), 8);
    }

    #[test]
    fn every_weapon_ammo_type_has_a_definition() {
        let ammo = AmmoRegistry::from_repo().expect("data/ammo_types.json loads");
        let weapons = crate::weapons::WeaponRegistry::load(&paths::repo_path("data/weapons.json"))
            .expect("data/weapons.json loads");
        for weapon in weapons.iter() {
            for item in &weapon.ammo_types {
                assert!(
                    ammo.get(item).is_some(),
                    "{} lists {item} with no ammo definition",
                    weapon.id
                );
            }
        }
    }

    #[test]
    fn damage_tags_round_trip() {
        let reg = registry();
        assert_eq!(
            reg.get("pistol_ap").expect("ap").damage_tag("bullet"),
            "bullet_ap"
        );
        assert_eq!(AmmoEffect::from_tag("bullet_ap"), AmmoEffect::ArmorPiercing);
        assert_eq!(
            reg.get("slugs").expect("slugs").damage_tag("shotgun"),
            "shotgun"
        );
        assert_eq!(AmmoEffect::from_tag("shotgun"), AmmoEffect::Standard);
        assert!((armor_mult_for_tag("bullet_ap", 0.25) - 1.0).abs() < 1e-5);
        assert!((armor_mult_for_tag("bullet_hp", 0.25) - 0.125).abs() < 1e-5);
    }
}
