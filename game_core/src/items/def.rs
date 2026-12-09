use serde::{Deserialize, Serialize};

use crate::weapons::{WeaponDef, WeaponRegistry};

/// Categories of items in Rotland (matches scripts/Items/ItemRegistry.cs Categories).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemCategory {
    Food,
    Drink,
    Medical,
    Weapon,
    Ammo,
    #[default]
    Material,
    Tool,
    Placeable,
    Fuel,
    Attachment,
    /// Wearable clothing (V10 S2): equipped from the bag into a clothing slot, never used up.
    Clothing,
}

impl ItemCategory {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Food => "food",
            Self::Drink => "drink",
            Self::Medical => "medical",
            Self::Weapon => "weapon",
            Self::Ammo => "ammo",
            Self::Material => "material",
            Self::Tool => "tool",
            Self::Placeable => "placeable",
            Self::Fuel => "fuel",
            Self::Attachment => "attachment",
            Self::Clothing => "clothing",
        }
    }
}

impl std::fmt::Display for ItemCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl PartialEq<str> for ItemCategory {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for ItemCategory {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl PartialEq<ItemCategory> for str {
    fn eq(&self, other: &ItemCategory) -> bool {
        self == other.as_str()
    }
}

impl PartialEq<ItemCategory> for &str {
    fn eq(&self, other: &ItemCategory) -> bool {
        *self == other.as_str()
    }
}

impl AsRef<str> for ItemCategory {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// Change to each survival stat when an item is used (port of scripts/Items/ItemEffects.cs).
/// Negative values hurt (e.g. raw meat, dirty water).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ItemEffects {
    pub hunger: f32,
    pub thirst: f32,
    pub health: f32,
}

/// Skill book boost metadata loaded from `data/items.json` (`skillBook`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SkillBookDef {
    pub skill: String,
    pub xp_boost: f32,
}

/// One item type definition loaded from data/items.json (port of scripts/Items/ItemDef.cs).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ItemDef {
    /// The key in items.json. Filled in by ItemRegistry on load.
    #[serde(skip)]
    pub id: String,
    pub name: String,
    /// Optional short label for the hotbar (8 letters or fewer). Empty means use name.
    pub short_name: String,
    /// One of food, drink, medical, weapon, ammo, material, tool, placeable, fuel.
    pub category: ItemCategory,
    /// Weight of one item, in kg.
    pub weight: f32,
    /// How many of this item fit in one inventory slot.
    pub max_stack: u32,
    /// Base price in dollars for economy later.
    pub value: u32,
    /// Dollars the trader pays per unit, instead of `value`. 0 = the trader never buys it.
    /// None (the default) = use `value`.
    pub sell_value: Option<u32>,
    /// Placeholder icon colour as a hex string such as "#8a5a2b".
    pub color: String,
    pub description: String,
    /// What eating or drinking does.
    pub effects: ItemEffects,
    /// For weapon items: the id in data/weapons.json.
    pub weapon_id: String,
    /// For ammo items: the ammo type, e.g. "pistol".
    pub ammo_type: String,
    /// A tool held in hand like a weapon
    pub holdable: bool,
    /// Heavy salvage: carrying one slows walking (R61, data/carry.json).
    #[serde(default)]
    pub heavy: bool,
    /// For skill book items: skill id and permanent XP multiplier boost.
    #[serde(default)]
    pub skill_book: Option<SkillBookDef>,
    /// Game days until a fresh unit spoils in the bag (V10 S3). 0 = never
    /// (canned, salted, smoked or jarred food has no `spoilDays`).
    #[serde(default)]
    pub spoil_days: f32,
}

impl Default for ItemDef {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            short_name: String::new(),
            category: ItemCategory::Material,
            weight: 0.0,
            max_stack: 1,
            value: 0,
            sell_value: None,
            color: "#ffffff".to_string(),
            description: String::new(),
            effects: ItemEffects::default(),
            weapon_id: String::new(),
            ammo_type: String::new(),
            holdable: false,
            heavy: false,
            skill_book: None,
            spoil_days: 0.0,
        }
    }
}

impl ItemDef {
    /// The label the hotbar shows: short_name when set, otherwise name.
    pub fn hotbar_label(&self) -> &str {
        if !self.short_name.is_empty() {
            &self.short_name
        } else {
            &self.name
        }
    }

    pub fn is_weapon(&self) -> bool {
        self.category == ItemCategory::Weapon
    }

    /// True when this item spoils over time in the bag (V10 S3: raw meat, fish, fruit...).
    pub fn is_perishable(&self) -> bool {
        self.spoil_days > 0.0
    }

    /// Links an item to its weapon definition in WeaponRegistry by weapon_id.
    pub fn weapon<'a>(&self, weapons: &'a WeaponRegistry) -> Option<&'a WeaponDef> {
        if self.is_weapon() && !self.weapon_id.is_empty() {
            weapons.get(&self.weapon_id)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spoil_days_parses_and_defaults_to_never() {
        let meat: ItemDef =
            serde_json::from_str(r#"{"name":"Raw Meat","category":"food","spoilDays":2.0}"#).unwrap();
        assert_eq!(meat.spoil_days, 2.0);
        assert!(meat.is_perishable());

        let canned: ItemDef =
            serde_json::from_str(r#"{"name":"Canned Beans","category":"food"}"#).unwrap();
        assert_eq!(canned.spoil_days, 0.0);
        assert!(!canned.is_perishable());
    }
}
