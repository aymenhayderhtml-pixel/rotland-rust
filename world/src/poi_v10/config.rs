//! Landmark rules from data/poi_v10.json.
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::poi::PoiBuildingDef;

/// One landmark: the same building fields as data/poi.json, plus the placement rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LandmarkDef {
    #[serde(flatten)]
    pub building: PoiBuildingDef,
    /// Biggest height difference (metres) across the lot.
    pub max_relief_m: f32,
    /// Spots are drawn in a square of this half size (metres) around the world origin.
    pub max_radius_m: f32,
    /// Clear distance (metres) from every town edge.
    pub min_town_m: f32,
    /// Random draws tried before the landmark is skipped.
    pub tries: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandmarkConfig {
    pub landmarks: Vec<LandmarkDef>,
}

impl LandmarkConfig {
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Self::from_json(&text).map_err(|e| e.to_string())
    }

    /// Building rules for the shared POI table. Chance 0 and no biome keep the random placer
    /// from ever picking them; zombies and loot still read them from the table.
    pub fn building_defs(&self) -> Vec<PoiBuildingDef> {
        self.landmarks
            .iter()
            .map(|l| {
                let mut b = l.building.clone();
                b.chance_per_chunk = 0.0;
                b.biome.clear();
                b
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_landmarks_parse() {
        let cfg = LandmarkConfig::from_json(include_str!("../../../data/poi_v10.json")).unwrap();
        assert_eq!(cfg.landmarks.len(), 6);
        for l in &cfg.landmarks {
            assert!(l.building.id.starts_with("poi_"), "{}", l.building.id);
            assert!(l.building.lot[0] > 0.0 && l.building.lot[1] > 0.0);
            assert!(!l.building.biome.is_empty());
            assert!(!l.building.loot_table.is_empty());
            assert!(l.tries > 0 && l.max_radius_m > l.building.min_distance_from_spawn);
        }
    }

    #[test]
    fn building_defs_never_roll_randomly() {
        let cfg = LandmarkConfig::from_json(include_str!("../../../data/poi_v10.json")).unwrap();
        for b in cfg.building_defs() {
            assert_eq!(b.chance_per_chunk, 0.0);
            assert!(b.biome.is_empty());
        }
    }
}
