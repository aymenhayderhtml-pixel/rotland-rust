//! Material tiers for placed building parts: HP multipliers and upgrade costs, loaded from
//! `data/building_tiers.json`. Every new or old part starts at the first tier (scrap wood).

use std::collections::HashMap;
use std::path::Path;

use game_core::items::Inventory;
use serde::{Deserialize, Serialize};

use super::def::BuildConfig;
use super::state::BaseState;

/// Tier of every new part, and of parts from saves made before tiers existed.
pub const DEFAULT_TIER: &str = "scrap_wood";

fn default_hp_mult() -> f32 {
    1.0
}

/// One tier from `data/building_tiers.json`:
/// ```json
/// "plank": { "name": "Plank", "hpMult": 1.5, "upgradeCost": { "wood": 4 } }
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TierDef {
    /// Shown in the build UI, e.g. "Plank".
    pub name: String,
    /// Maximum HP of a part at this tier = its `hp` in build_parts.json times this.
    pub hp_mult: f32,
    /// Items spent to upgrade a part INTO this tier.
    pub upgrade_cost: HashMap<String, u32>,
}

impl Default for TierDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            hp_mult: default_hp_mult(),
            upgrade_cost: HashMap::new(),
        }
    }
}

/// All building tiers and their strength order, from `data/building_tiers.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TiersConfig {
    /// Tier ids from weakest to strongest.
    pub order: Vec<String>,
    /// Tier id -> its definition.
    pub tiers: HashMap<String, TierDef>,
}

impl Default for TiersConfig {
    fn default() -> Self {
        Self {
            order: vec![DEFAULT_TIER.to_string()],
            tiers: HashMap::new(),
        }
    }
}

impl TiersConfig {
    /// Parses the tiers from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads `data/building_tiers.json` from the repository root via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let path = paths::repo_path("data/building_tiers.json");
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Loads tiers from a JSON file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> {
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Definition of one tier.
    pub fn tier(&self, tier_id: &str) -> Option<&TierDef> {
        self.tiers.get(tier_id)
    }

    /// Display name of a tier; the id itself when the data has none.
    pub fn name<'a>(&'a self, tier_id: &'a str) -> &'a str {
        self.tier(tier_id)
            .map(|t| t.name.as_str())
            .filter(|name| !name.is_empty())
            .unwrap_or(tier_id)
    }

    /// HP multiplier of a tier; 1.0 (the base HP) for an unknown tier.
    pub fn hp_mult(&self, tier_id: &str) -> f32 {
        self.tier(tier_id).map_or(default_hp_mult(), |t| t.hp_mult).max(0.0)
    }

    /// Maximum HP of a part at a tier.
    pub fn max_hp(&self, def_hp: f32, tier_id: &str) -> f32 {
        (def_hp.max(0.0) * self.hp_mult(tier_id)).max(0.0)
    }

    /// The next stronger tier, or `None` at the top (or for a tier the data no longer has).
    pub fn next(&self, tier_id: &str) -> Option<&str> {
        let index = self.order.iter().position(|t| t == tier_id)?;
        self.order.get(index + 1).map(String::as_str)
    }
}

/// Why an upgrade did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpgradeError {
    /// The part is missing.
    NotAllowed,
    /// The part is already at the strongest tier.
    MaxTier,
    /// The bag does not have everything the next tier costs.
    NeedMaterials { cost: HashMap<String, u32> },
}

impl std::fmt::Display for UpgradeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAllowed => write!(f, "Nothing to upgrade"),
            Self::MaxTier => write!(f, "Already the best tier"),
            Self::NeedMaterials { cost } => {
                let mut parts: Vec<String> =
                    cost.iter().map(|(item, count)| format!("{item} {count}")).collect();
                parts.sort();
                write!(f, "Need {}", parts.join(", "))
            }
        }
    }
}

impl std::error::Error for UpgradeError {}

/// Result of one successful upgrade.
#[derive(Debug, Clone, PartialEq)]
pub struct UpgradeOutcome {
    /// The tier the part reached.
    pub tier: String,
    /// Items taken from the bag.
    pub cost: HashMap<String, u32>,
    /// Maximum HP at the new tier.
    pub max_hp: f32,
}

/// Upgrades one placed part to the next tier when the bag has the materials.
/// The part keeps the HP it was missing: a damaged wall stays equally damaged.
pub fn upgrade_part(
    base: &mut BaseState,
    build: &BuildConfig,
    part_id: u32,
    bag: &mut Inventory,
) -> Result<UpgradeOutcome, UpgradeError> {
    let (part_name, current_tier) = {
        let part = base.get(part_id).ok_or(UpgradeError::NotAllowed)?;
        (part.part.clone(), part.tier_id().to_string())
    };
    let def = build.get(&part_name).ok_or(UpgradeError::NotAllowed)?;
    let next = build.tiers.next(&current_tier).ok_or(UpgradeError::MaxTier)?.to_string();
    let cost = build
        .tiers
        .tier(&next)
        .map(|t| t.upgrade_cost.clone())
        .unwrap_or_default();

    if cost.iter().any(|(item, count)| bag.count(item) < *count) {
        return Err(UpgradeError::NeedMaterials { cost });
    }
    for (item, count) in &cost {
        bag.remove(item, *count);
    }

    let old_max = build.tiers.max_hp(def.hp, &current_tier);
    let new_max = build.tiers.max_hp(def.hp, &next);
    let part = base.get_mut(part_id).ok_or(UpgradeError::NotAllowed)?;
    // Keep any board bonus: shift by the max HP the tier adds, do not clamp to the base max.
    part.hp = (part.hp + (new_max - old_max)).max(0.0);
    part.tier = next.clone();

    Ok(UpgradeOutcome {
        tier: next,
        cost,
        max_hp: new_max,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::PlacedPart;

    fn tiers() -> TiersConfig {
        TiersConfig::from_json(
            r#"{
                "order": ["scrap_wood", "plank", "stone"],
                "tiers": {
                    "scrap_wood": { "name": "Scrap Wood", "hpMult": 1.0 },
                    "plank": { "name": "Plank", "hpMult": 2.0, "upgradeCost": { "wood": 2 } },
                    "stone": { "name": "Stone", "hpMult": 4.0, "upgradeCost": { "wood": 2, "scrap_metal": 1 } }
                }
            }"#,
        )
        .expect("tiers json")
    }

    fn build() -> BuildConfig {
        let mut cfg = BuildConfig::from_json(
            r#"{ "parts": { "wall": { "name": "Wall", "snap": "edge", "height": 3.0,
                 "hp": 100.0, "cost": { "wood": 4 }, "blocksZombies": true } } }"#,
        )
        .expect("build json");
        cfg.tiers = tiers();
        cfg
    }

    fn wall() -> (BaseState, u32) {
        let mut base = BaseState::default();
        let id = base.place_part(PlacedPart {
            part: "wall".to_string(),
            hp: 100.0,
            ..Default::default()
        });
        (base, id)
    }

    #[test]
    fn hp_and_order_come_from_the_data() {
        let t = tiers();
        assert_eq!(t.hp_mult("scrap_wood"), 1.0);
        assert_eq!(t.max_hp(100.0, "plank"), 200.0);
        assert_eq!(t.max_hp(100.0, "stone"), 400.0);
        assert_eq!(t.max_hp(100.0, "unknown"), 100.0);
        assert_eq!(t.next("scrap_wood"), Some("plank"));
        assert_eq!(t.next("plank"), Some("stone"));
        assert_eq!(t.next("stone"), None);
        assert_eq!(t.next("unknown"), None);
        assert_eq!(t.name("stone"), "Stone");
        assert_eq!(t.name("unknown"), "unknown");
    }

    #[test]
    fn upgrade_takes_materials_and_raises_hp() {
        let build = build();
        let (mut base, id) = wall();
        let mut bag = Inventory::default();
        bag.add("wood", 5);

        let out = upgrade_part(&mut base, &build, id, &mut bag).expect("plank upgrade");
        assert_eq!(out.tier, "plank");
        assert_eq!(out.max_hp, 200.0);
        assert_eq!(bag.count("wood"), 3);
        assert_eq!(base.get(id).unwrap().tier_id(), "plank");
        assert_eq!(base.get(id).unwrap().hp, 200.0);

        // A damaged part keeps its missing HP after the upgrade.
        base.get_mut(id).unwrap().hp = 150.0;
        bag.add("wood", 2);
        bag.add("scrap_metal", 1);
        upgrade_part(&mut base, &build, id, &mut bag).expect("stone upgrade");
        assert_eq!(base.get(id).unwrap().tier_id(), "stone");
        assert_eq!(base.get(id).unwrap().hp, 350.0); // 150 + (400 - 200)

        assert_eq!(upgrade_part(&mut base, &build, id, &mut bag), Err(UpgradeError::MaxTier));
    }

    #[test]
    fn upgrade_without_materials_changes_nothing() {
        let build = build();
        let (mut base, id) = wall();
        let mut bag = Inventory::default();
        bag.add("wood", 1);

        let err = upgrade_part(&mut base, &build, id, &mut bag).unwrap_err();
        assert!(matches!(err, UpgradeError::NeedMaterials { .. }));
        assert_eq!(base.get(id).unwrap().tier_id(), "scrap_wood");
        assert_eq!(base.get(id).unwrap().hp, 100.0);
        assert_eq!(bag.count("wood"), 1);
    }

    #[test]
    fn old_parts_default_to_the_first_tier() {
        let mut part = PlacedPart::default();
        assert_eq!(part.tier_id(), DEFAULT_TIER);
        // An old part keeps its base HP at the first tier (the tier multiplier is 1.0).
        part.part = "wall".to_string();
        assert_eq!(part.max_hp(&build()), 100.0);
    }
}
