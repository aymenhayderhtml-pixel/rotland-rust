//! Serde structs for `data/mine.json` (the mineral mine layout and look).
//! Every number of the mine lives in that file; this module only reads it.

use std::collections::BTreeMap;

use serde::Deserialize;

/// The whole mine: voxel sizes, rock noise, blending, the layout graph, ore spots and colours.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineConfig {
    pub voxel_m: f32,
    pub collider_voxel_m: f32,
    pub block_m: f32,
    pub rock_noise: RockNoise,
    pub blend: f32,
    pub round_fraction: f32,
    pub nodes: Vec<NodeDef>,
    pub tunnels: Vec<TunnelDef>,
    pub ore_spots: Vec<OreSpotDef>,
    pub ore_tries: u32,
    pub colors: ColorsDef,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RockNoise {
    pub amplitude_m: f32,
    pub frequency: f32,
    pub octaves: i32,
    pub floor_amplitude_scale: f32,
    pub floor_band_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NodeKind {
    Hall,
    Room,
    Cavern,
    Junction,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NodeDef {
    pub id: String,
    pub pos: [f32; 3],
    pub kind: NodeKind,
    pub size: [f32; 3],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TunnelStyle {
    Drift,
    Cave,
    Ramp,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelDef {
    pub from: String,
    pub to: String,
    pub width: f32,
    pub height: f32,
    pub style: TunnelStyle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ore {
    Coal,
    Copper,
    Iron,
    Silver,
    Quartz,
    Gold,
    Gem,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OreSpotDef {
    pub node: String,
    pub ore: Ore,
    pub count: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BandDef {
    pub from_depth_m: f32,
    pub rgb: [u8; 3],
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColorsDef {
    pub bands: Vec<BandDef>,
    pub ore_rgb: BTreeMap<Ore, [u8; 3]>,
    pub ao_strength: f32,
    pub ao_steps: Vec<f32>,
    pub ao_weights: Vec<f32>,
    pub noise_variation: f32,
    pub floor_darken: f32,
    pub floor_up_dot: f32,
    pub ore_tint: f32,
    pub ore_radius_m: f32,
}

impl MineConfig {
    /// Parses the config from JSON text and checks that every id it names exists.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: MineConfig = serde_json::from_str(text).map_err(|e| format!("mine.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/mine.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/mine.json").map_err(|e| format!("data/mine.json: {e}"))?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        for (i, n) in self.nodes.iter().enumerate() {
            if self.nodes[..i].iter().any(|m| m.id == n.id) {
                return Err(format!("duplicate node id {}", n.id));
            }
        }
        for t in &self.tunnels {
            for id in [&t.from, &t.to] {
                if !self.nodes.iter().any(|n| &n.id == id) {
                    return Err(format!("tunnel names unknown node {id}"));
                }
            }
        }
        for o in &self.ore_spots {
            if !self.nodes.iter().any(|n| n.id == o.node) {
                return Err(format!("ore spot names unknown node {}", o.node));
            }
        }
        if self.colors.bands.is_empty() {
            return Err("colors.bands is empty".to_string());
        }
        Ok(())
    }
}
