//! Serde structs for `data/mine.json` (the mineral mine layout and look).
//! Every number of the mine lives in that file; this module only reads it.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::lamps::LampConfig;
use crate::biome::BiomeId;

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
    pub site: SiteConfig,
    /// Mine lamps and their baked light (MINE-3B).
    pub lamps: LampConfig,
    /// Mine furniture placement (MINE-4C).
    pub dress: super::dress::DressConfig,
}

/// Where the mine goes in the world (the `site` block of data/mine.json).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteConfig {
    /// Search centre, metres from the camp centre (x, z).
    pub search_centre: [f32; 2],
    pub search_radius_m: f32,
    pub step_m: f32,
    pub yaw_steps: u32,
    /// Ground must be this far above the carved air over every block (outside the mouth zone).
    pub min_cover_m: f32,
    /// Distance from the mouth where the cover rule is not checked.
    pub exempt_near_mouth_m: f32,
    /// Half sizes of the flat pad in front of the mouth (local +X side).
    pub pad_half_m: [f32; 2],
    pub pad_blend_m: f32,
    /// Packed-dirt border around the pad (painted on the ground, not flattened).
    pub pad_border_m: f32,
    /// The flat pad is cut this far into the hill (local -X) so the adit mouth shows as an opening.
    pub portal_cut_m: f32,
    /// No trees, rocks or other scatter this far around the pad (metres), so the mouth is clear.
    pub prop_clear_m: f32,
    /// Hillside rule: the natural ground must rise `face_rise_m` at `face_depth_m` into the hill...
    pub face_depth_m: f32,
    pub face_rise_m: f32,
    /// ...and `hill_rise_m` at `hill_depth_m` (the adit runs into the rise).
    pub hill_depth_m: f32,
    pub hill_rise_m: f32,
    /// The near half of the pad (the side the mouth opens to) stays within this height of the mouth.
    pub pad_max_slope_m: f32,
    /// Steepness is compared in steps of this many metres; within a step the nearest site wins.
    pub rise_step_m: f32,
    /// Water, town, road and metro ground must be this far from the mine pad.
    pub clear_m: f32,
    /// Extra margin around the mine when cutting the ground.
    pub hole_margin_m: f32,
    /// Triangles whose centroid is above the ground minus this are dropped (outside cut cells).
    pub trim_sink_m: f32,
    /// Cave floor within this many metres of the ground surface counts as the ground piece (MINE-2D).
    pub ground_piece_m: f32,
    pub biome: String,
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
    /// Packed dirt colour of the pad (0..255) and its noise variation.
    pub pad_rgb: [u8; 3],
    pub pad_noise: f32,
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
        let s = &self.site;
        if s.rise_step_m <= 0.0 {
            return Err("site: riseStepM must be positive".to_string());
        }
        if s.yaw_steps == 0 || s.step_m <= 0.0 || s.search_radius_m <= 0.0 {
            return Err("site: yawSteps, stepM and searchRadiusM must be positive".to_string());
        }
        if BiomeId::from_key(&s.biome).is_none() {
            return Err(format!("site: unknown biome {}", s.biome));
        }
        Ok(())
    }
}
