//! Serde structs for `data/bunker.json` (the Sector 4 Bunker layout and look).
//! Every number of the bunker lives in that file; this module only reads it.

use glam::Vec3;
use serde::Deserialize;

use super::layout::SpaceKind;
use crate::biome::BiomeId;

/// The whole bunker: wall sizes, rooms, links, lamps, props, loot, zombies and where it stands.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BunkerConfig {
    /// Width of a doorway cut in a shared wall.
    pub door_width_m: f32,
    /// Height of a doorway from the floor of the higher room.
    pub door_height_m: f32,
    /// Height of one stair step (the stairs use the exact rise of their flight).
    pub stair_rise_m: f32,
    pub colors: BunkerColors,
    /// Every room, corridor, stairwell and the hatch (boxes in bunker-local metres).
    pub spaces: Vec<SpaceDef>,
    /// Which spaces join (a doorway between two spaces).
    pub links: Vec<LinkDef>,
    #[serde(default)]
    pub lamps: Vec<LampDef>,
    #[serde(default)]
    pub props: Vec<PropDef>,
    #[serde(default)]
    pub loot: Vec<LootDef>,
    pub zombies: ZombiesDef,
    pub site: SiteConfig,
}

/// One box of the bunker: its id, kind and corners (bunker-local metres).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceDef {
    pub id: String,
    pub kind: SpaceKind,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// Walls left open on these sides ("minX", "maxX", "minZ", "maxZ"), e.g. the hatch entrance.
    #[serde(default)]
    pub open_sides: Vec<String>,
}

impl SpaceDef {
    pub fn min_vec(&self) -> Vec3 {
        Vec3::from_array(self.min)
    }

    pub fn max_vec(&self) -> Vec3 {
        Vec3::from_array(self.max)
    }
}

/// Two spaces joined by a doorway.
#[derive(Debug, Clone, Deserialize)]
pub struct LinkDef {
    pub from: String,
    pub to: String,
}

/// One lamp: in which space, where (bunker-local) and whether it flickers.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LampDef {
    pub space: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub flicker: bool,
}

/// One piece of furniture: model id, space, place (bunker-local), turn and whether it gets a
/// simple box collider when its model has none.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropDef {
    pub model: String,
    pub space: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub yaw_deg: f32,
    #[serde(default)]
    pub solid: bool,
}

/// One loot container: space, place, loot table, drawn model and how many rolls it holds.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LootDef {
    pub space: String,
    pub at: [f32; 3],
    pub table: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default = "one")]
    pub count: u32,
}

fn one() -> u32 {
    1
}

/// Zombies inside the bunker: awake cap, respawn and the fixed spawn points.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZombiesDef {
    pub max_awake: u32,
    pub respawn_days: u32,
    pub default_kind: String,
    /// No spawn point is closer than this (metres, on the ground) to the start spot or the entry.
    #[serde(default = "default_min_start_dist_m")]
    pub min_start_dist_m: f32,
    pub points: Vec<ZombiePointDef>,
}

/// Default for `minStartDistM`: no zombie wakes this close to the start spot.
fn default_min_start_dist_m() -> f32 {
    12.0 // data: bunker.json minStartDistM
}

/// One spawn point: stable id, space, place and an optional kind override.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZombiePointDef {
    pub id: String,
    pub space: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub kind: Option<String>,
}

/// Where the hatch goes in the world.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteConfig {
    /// Search centre, metres from the camp centre (x, z).
    pub search_centre: [f32; 2],
    pub search_radius_m: f32,
    pub step_m: f32,
    /// Biome keys the hatch may sit in (mountains, badlands...).
    pub biomes: Vec<String>,
    /// Ground under the pad may rise or fall at most this much.
    pub max_slope_m: f32,
    /// Half sizes of the flat pad around the hatch.
    pub pad_half_m: [f32; 2],
    pub pad_blend_m: f32,
    /// Water, town, road and the mine must be this far from the hatch.
    pub clear_m: f32,
}

/// The bunker's palette (concrete by kind, floors, ceilings, stairs).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BunkerColors {
    pub room: [u8; 3],
    pub corridor: [u8; 3],
    pub floor: [u8; 3],
    pub ceiling: [u8; 3],
    pub stair: [u8; 3],
    pub hatch: [u8; 3],
}

impl BunkerConfig {
    /// Parses the config from JSON text and checks every id it names.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("bunker.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/bunker.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/bunker.json").map_err(|e| format!("data/bunker.json: {e}"))?;
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        if self.spaces.is_empty() {
            return Err("no spaces".into());
        }
        for (i, s) in self.spaces.iter().enumerate() {
            if s.id.is_empty() {
                return Err(format!("space {i} has no id"));
            }
            if self.spaces[..i].iter().any(|o| o.id == s.id) {
                return Err(format!("space '{}' appears twice", s.id));
            }
            if s.min.iter().zip(&s.max).any(|(a, b)| a >= b) {
                return Err(format!("space '{}': min must be below max on every axis", s.id));
            }
            for side in &s.open_sides {
                if !matches!(side.trim().to_ascii_lowercase().as_str(), "minx" | "maxx" | "minz" | "maxz") {
                    return Err(format!("space '{}': unknown open side {side}", s.id));
                }
            }
        }
        if !self.spaces.iter().any(|s| s.kind == SpaceKind::Hatch) {
            return Err("no hatch space".into());
        }
        let known = |id: &str| self.spaces.iter().any(|s| s.id == id);
        for l in &self.links {
            if !known(&l.from) || !known(&l.to) {
                return Err(format!("link names an unknown space: {} - {}", l.from, l.to));
            }
            if l.from == l.to {
                return Err(format!("link '{}' joins a space to itself", l.from));
            }
        }
        for l in &self.lamps {
            if !known(&l.space) {
                return Err(format!("lamp names unknown space {}", l.space));
            }
        }
        for p in &self.props {
            if !known(&p.space) {
                return Err(format!("prop '{}' names unknown space {}", p.model, p.space));
            }
        }
        for l in &self.loot {
            if !known(&l.space) {
                return Err(format!("loot names unknown space {}", l.space));
            }
            if l.count == 0 {
                return Err(format!("loot '{}' has no rolls", l.table));
            }
        }
        for (i, p) in self.zombies.points.iter().enumerate() {
            if !known(&p.space) {
                return Err(format!("zombie point '{}' names unknown space {}", p.id, p.space));
            }
            if self.zombies.points[..i].iter().any(|o| o.id == p.id) {
                return Err(format!("zombie point '{}' appears twice", p.id));
            }
        }
        if self.door_width_m <= 0.0 || self.door_height_m <= 0.0 || self.stair_rise_m <= 0.0 {
            return Err("door and stair sizes must be positive".into());
        }
        let s = &self.site;
        if s.step_m <= 0.0 || s.search_radius_m <= 0.0 || s.max_slope_m < 0.0 {
            return Err("site: stepM and searchRadiusM must be positive, maxSlopeM not negative".into());
        }
        if s.biomes.is_empty() {
            return Err("site: no biomes".into());
        }
        for b in &s.biomes {
            if BiomeId::from_key(b).is_none() {
                return Err(format!("site: unknown biome {b}"));
            }
        }
        Ok(())
    }
}
