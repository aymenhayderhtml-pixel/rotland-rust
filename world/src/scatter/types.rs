//! Scatter data types read from `data/scatter.json`.

use std::path::Path;

use glam::Vec3;
use serde::{Deserialize, Serialize};

use crate::biome::BiomeId;

/// One scattered tree, rock or bush. Position is in world space.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropInstance {
    pub model: String,
    pub position: Vec3,
    pub yaw: f32,
    pub scale: f32,
}

impl PropInstance {
    pub fn new(model: impl Into<String>, position: Vec3, yaw: f32, scale: f32) -> Self {
        Self {
            model: model.into(),
            position,
            yaw,
            scale,
        }
    }

    /// True for trees (model names start with "tree" or "pine_"). Only trees can be chopped down.
    pub fn is_tree(&self) -> bool {
        self.model.starts_with("tree") || self.model.starts_with("pine_")
    }
}

/// One kind of prop to scatter in a biome, read from data/scatter.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScatterRule {
    pub model: String,
    pub per_chunk: i32,
    #[serde(default = "default_scale")]
    pub scale: [f32; 2],
    pub min_spacing: f32,
    pub max_slope: f32,
    #[serde(default = "default_chance")]
    pub chance: f32,
}

fn default_scale() -> [f32; 2] {
    [1.0, 1.0]
}
fn default_chance() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ScatterVisibility {
    pub tree: f32,
    pub tree_lod1: f32,
    pub tree_lod2: f32,
    pub rock: f32,
    pub bush: f32,
    pub bush_lod1: f32,
    pub ground: f32,
    pub prop: f32,
}

impl Default for ScatterVisibility {
    fn default() -> Self {
        Self {
            tree: 0.0,
            tree_lod1: 45.0, // new: DECISIONS 2026-11-25
            tree_lod2: 95.0, // new: DECISIONS 2026-11-25
            rock: 0.0,
            bush: 0.0,
            bush_lod1: 28.0, // new: DECISIONS 2026-11-25
            ground: 0.0,
            prop: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ScatterLootData {
    pub crate_chance_per_chunk: f32,
    pub second_crate_chance: f32,
    pub min_distance_from_props: f32,
    pub min_ground_flatness: f32,
}

/// Shape of data/scatter.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ScatterConfigData {
    #[serde(default)]
    pub forest: Vec<ScatterRule>,
    #[serde(default)]
    pub plains: Vec<ScatterRule>,
    #[serde(default)]
    pub spawn_clear_radius: f32,
    #[serde(default)]
    pub visibility: ScatterVisibility,
    #[serde(default)]
    pub loot: ScatterLootData,
}

impl ScatterConfigData {
    /// Adds the forest rules of `clutter` (R77: data/scatter_clutter.json) after the Godot rules.
    pub fn add_forest_clutter(&mut self, clutter: &ScatterConfigData) {
        self.forest.extend(clutter.forest.iter().cloned());
    }

    pub fn rules(&self, biome: BiomeId) -> &[ScatterRule] {
        if biome == BiomeId::Forest {
            &self.forest
        } else {
            &self.plains
        }
    }
}

pub struct ScatterConfig;

impl ScatterConfig {
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<ScatterConfigData, std::io::Error> {
        let content = std::fs::read_to_string(path)?;
        let data: ScatterConfigData = serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(data)
    }

    pub fn from_json(json: &str) -> Result<ScatterConfigData, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[cfg(test)]
mod clutter_tests {
    use super::*;

    #[test]
    fn clutter_rules_are_added_after_the_godot_forest_rules() {
        let mut base = ScatterConfig::from_json(include_str!("../../../data/scatter.json")).unwrap();
        let clutter = ScatterConfig::from_json(include_str!("../../../data/scatter_clutter.json")).unwrap();
        let (godot_forest, godot_plains) = (base.forest.len(), base.plains.len());
        base.add_forest_clutter(&clutter);
        assert_eq!(base.forest.len(), godot_forest + clutter.forest.len());
        assert_eq!(base.forest[godot_forest].model, clutter.forest[0].model, "clutter comes after the Godot rules");
        assert_eq!(base.plains.len(), godot_plains, "plains are not changed");
    }
}
