//! Furniture definitions from `data/furniture.json`.
//!
//! Furniture pieces are ordinary base-build parts (cell snapped, saved with the
//! other build pieces), so the build mode, colliders and save code need no new
//! path for them. The data here adds the furniture-only numbers: comfort points,
//! storage slots and the range at which a bench may use a nearby chest.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::building::{BuildPartDef, SnapTarget};

/// Every furniture part id starts with this prefix.
pub const FURNITURE_PREFIX: &str = "furn_";

/// One placeable furniture piece.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FurnitureDef {
    /// Name shown in the build picker.
    pub name: String,
    /// Short group ("sleep", "seat", "storage", "decor", "light", "utility", "table").
    pub category: String,
    /// Model height in metres (the file is `assets/models/furniture/<part id>.glb`).
    pub height: f32,
    /// Health of the placed piece.
    pub hp: f32,
    /// Build cost: item id and count.
    pub cost: BTreeMap<String, u32>,
    /// Blocks zombies like a wall.
    pub blocks_zombies: bool,
    /// Comfort points this piece adds while the player is near it.
    pub comfort: u32,
    /// Extra camp bank slots this piece adds while placed.
    pub storage_slots: u32,
}

impl Default for FurnitureDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            category: String::new(),
            height: 1.0, // data: furniture.json pieces[].height
            hp: 60.0,    // data: furniture.json pieces[].hp
            cost: BTreeMap::new(),
            blocks_zombies: false,
            comfort: 0,
            storage_slots: 0,
        }
    }
}

/// Everything in `data/furniture.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FurnitureConfig {
    /// A bench may use the materials of a chest within this many metres.
    pub nearby_chest_range_m: f32,
    /// Furniture within this distance of the player adds comfort.
    pub comfort_radius_m: f32,
    /// Most comfort points furniture may add.
    pub max_comfort: u32,
    /// The pieces by part id (`furn_bed`, ...).
    pub pieces: BTreeMap<String, FurnitureDef>,
}

impl Default for FurnitureConfig {
    fn default() -> Self {
        Self {
            nearby_chest_range_m: 40.0, // data: furniture.json nearbyChestRangeM
            comfort_radius_m: 10.0,     // data: furniture.json comfortRadiusM
            max_comfort: 6,             // data: furniture.json maxComfort
            pieces: BTreeMap::new(),
        }
    }
}

impl FurnitureConfig {
    /// The process-wide cached config (defaults when the file is broken).
    pub fn shared() -> &'static Self {
        static CFG: OnceLock<FurnitureConfig> = OnceLock::new();
        CFG.get_or_init(|| match Self::from_repo() {
            Ok(cfg) => cfg,
            Err(e) => {
                eprintln!("furniture data not loaded, using defaults: {e}");
                Self::default()
            }
        })
    }

    /// Reads `data/furniture.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/furniture.json"))
    }

    /// Reads a furniture.json file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses furniture.json text and checks it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("furniture.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Rejects data that would make furniture do nothing or crash later.
    pub fn validate(&self) -> Result<(), String> {
        if !self.nearby_chest_range_m.is_finite() || self.nearby_chest_range_m <= 0.0 {
            return Err("furniture: nearbyChestRangeM must be above 0".into());
        }
        if !self.comfort_radius_m.is_finite() || self.comfort_radius_m <= 0.0 {
            return Err("furniture: comfortRadiusM must be above 0".into());
        }
        if self.pieces.is_empty() {
            return Err("furniture: pieces must not be empty".into());
        }
        for (id, piece) in &self.pieces {
            if !id.starts_with(FURNITURE_PREFIX) {
                return Err(format!("furniture: '{id}' must start with '{FURNITURE_PREFIX}'"));
            }
            if piece.name.is_empty() {
                return Err(format!("furniture: '{id}' has no name"));
            }
            if !piece.height.is_finite() || piece.height <= 0.0 {
                return Err(format!("furniture: '{id}' height must be above 0"));
            }
            if !piece.hp.is_finite() || piece.hp <= 0.0 {
                return Err(format!("furniture: '{id}' hp must be above 0"));
            }
        }
        Ok(())
    }

    /// The piece with this part id, if any.
    pub fn get(&self, part_id: &str) -> Option<&FurnitureDef> {
        self.pieces.get(part_id)
    }

    /// Every piece, in part id order.
    pub fn pieces(&self) -> impl Iterator<Item = (&str, &FurnitureDef)> {
        self.pieces.iter().map(|(id, def)| (id.as_str(), def))
    }

    /// Number of furniture pieces.
    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    /// True when the data has no pieces.
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// True when `part_id` is a furniture piece.
    pub fn is_furniture(&self, part_id: &str) -> bool {
        part_id.starts_with(FURNITURE_PREFIX) && self.pieces.contains_key(part_id)
    }

    /// Comfort points of a piece (0 for anything else).
    pub fn comfort(&self, part_id: &str) -> u32 {
        self.get(part_id).map_or(0, |p| p.comfort)
    }

    /// Storage slots of a piece (0 for anything else).
    pub fn storage_slots(&self, part_id: &str) -> u32 {
        self.get(part_id).map_or(0, |p| p.storage_slots)
    }

    /// True when the piece adds camp bank storage.
    pub fn is_storage(&self, part_id: &str) -> bool {
        self.storage_slots(part_id) > 0
    }

    /// Every storage piece's bank slots, for `part_id`s placed anywhere.
    pub fn bank_slots<'a>(&self, part_ids: impl IntoIterator<Item = &'a str>) -> usize {
        part_ids
            .into_iter()
            .map(|id| self.storage_slots(id) as usize)
            .sum()
    }

    /// Adds every piece to a build config's part map, so the build mode can place them.
    pub fn merge_into_build_parts(&self, parts: &mut HashMap<String, BuildPartDef>) {
        for (id, piece) in &self.pieces {
            parts.insert(
                id.clone(),
                BuildPartDef {
                    id: id.clone(),
                    name: piece.name.clone(),
                    snap: SnapTarget::Cell,
                    footprint: vec![[0, 0]],
                    height: piece.height,
                    hp: piece.hp,
                    cost: piece.cost.iter().map(|(k, v)| (k.clone(), *v)).collect(),
                    blocks_zombies: piece.blocks_zombies,
                    is_door: false,
                    is_floor: false,
                    is_roof: false,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_json() -> &'static str {
        r#"{
            "nearbyChestRangeM": 12.0,
            "comfortRadiusM": 8.0,
            "maxComfort": 4,
            "pieces": {
                "furn_table": {
                    "name": "Table", "category": "table", "height": 0.8, "hp": 60.0,
                    "cost": { "wood": 5 }, "blocksZombies": true, "comfort": 2, "storageSlots": 0
                },
                "furn_locker": {
                    "name": "Locker", "category": "storage", "height": 1.9, "hp": 80.0,
                    "cost": { "scrap_metal": 5 }, "blocksZombies": true, "comfort": 0, "storageSlots": 14
                }
            }
        }"#
    }

    #[test]
    fn config_reads_pieces_and_ranges() {
        let cfg = FurnitureConfig::from_json(test_json()).expect("test furniture data");
        assert_eq!(cfg.nearby_chest_range_m, 12.0);
        assert_eq!(cfg.comfort_radius_m, 8.0);
        assert_eq!(cfg.max_comfort, 4);
        assert_eq!(cfg.len(), 2);
        assert!(cfg.is_furniture("furn_table"));
        assert!(!cfg.is_furniture("wall"));
        assert_eq!(cfg.comfort("furn_table"), 2);
        assert!(cfg.is_storage("furn_locker"));
        assert!(!cfg.is_storage("furn_table"));
        assert_eq!(cfg.bank_slots(["furn_locker", "furn_table", "wall"]), 14);
    }

    #[test]
    fn config_rejects_bad_pieces() {
        let bad = r#"{ "pieces": { "bed": { "name": "Bed", "height": 0.5, "hp": 10.0 } } }"#;
        assert!(FurnitureConfig::from_json(bad).is_err(), "id without the prefix");
        let bad = r#"{ "pieces": { "furn_bed": { "name": "Bed", "height": 0.0, "hp": 10.0 } } }"#;
        assert!(FurnitureConfig::from_json(bad).is_err(), "zero height");
        let bad = r#"{ "nearbyChestRangeM": 0.0, "pieces": { "furn_bed": { "name": "Bed", "height": 0.5, "hp": 10.0 } } }"#;
        assert!(FurnitureConfig::from_json(bad).is_err(), "zero chest range");
    }

    #[test]
    fn config_merges_into_build_parts() {
        let cfg = FurnitureConfig::from_json(test_json()).expect("test furniture data");
        let mut parts = HashMap::new();
        cfg.merge_into_build_parts(&mut parts);
        let table = parts.get("furn_table").expect("table part");
        assert_eq!(table.name, "Table");
        assert_eq!(table.snap, SnapTarget::Cell);
        assert!(table.blocks_zombies);
        assert_eq!(table.cost.get("wood"), Some(&5));
    }

    #[test]
    fn shipped_data_has_all_pieces() {
        let cfg = FurnitureConfig::from_repo().expect("data/furniture.json");
        assert_eq!(cfg.len(), 25);
        for id in ["furn_shelves", "furn_wardrobe", "furn_locker"] {
            assert!(cfg.is_storage(id), "{id} should be storage");
        }
        assert!(cfg.pieces().all(|(_, p)| p.height > 0.0 && p.hp > 0.0));
    }
}
