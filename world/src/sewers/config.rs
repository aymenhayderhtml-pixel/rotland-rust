//! Serde structs for `data/sewers.json` (the New Halden Sewers layout and look).
//! Every number of the sewers lives in that file; this module only reads it.

use glam::Vec3;
use serde::Deserialize;

use super::layout::SpaceKind;

/// The whole sewers: wall sizes, water, spaces, links, lamps, props, loot, zombies and where the
/// manhole stands.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SewersConfig {
    /// Width of a doorway cut in a shared wall.
    pub door_width_m: f32,
    /// Height of a doorway from the floor of the higher space.
    pub door_height_m: f32,
    /// Height of one stair step in the manhole shaft.
    pub stair_rise_m: f32,
    /// The water surface in sewers-local metres (a water space's floor is the channel bed).
    pub water_level_m: f32,
    /// Walking in the water channel moves at this fraction of normal speed.
    pub water_speed_multiplier: f32,
    /// How high the side walkways stand above the water surface.
    pub walkway_above_water_m: f32,
    /// Width of a side walkway in a water tunnel.
    pub walkway_width_m: f32,
    /// Radius of the wall pipes.
    pub pipe_radius_m: f32,
    pub colors: SewerColors,
    /// Every tunnel, junction room, pump room, ladder shaft and the manhole (boxes).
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

/// One box of the sewers: its id, kind, corners (sewers-local metres) and whether it holds the
/// water channel.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceDef {
    pub id: String,
    pub kind: SpaceKind,
    pub min: [f32; 3],
    pub max: [f32; 3],
    /// Walls left open on these sides ("minX", "maxX", "minZ", "maxZ"), e.g. the manhole entry.
    #[serde(default)]
    pub open_sides: Vec<String>,
    /// True: the space holds the water channel (its floor is the channel bed).
    #[serde(default)]
    pub water: bool,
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

/// One lamp: in which space, where (sewers-local) and whether it flickers.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LampDef {
    pub space: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub flicker: bool,
}

/// One piece of furniture: model id, space, place, turn and whether it gets a simple box collider
/// when its model has none.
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

/// Zombies inside the sewers: awake cap, respawn and the fixed spawn points.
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
    12.0 // data: sewers.json minStartDistM
}

/// One spawn point: stable id, space, place, optional kind override.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZombiePointDef {
    pub id: String,
    pub space: String,
    pub at: [f32; 3],
    #[serde(default)]
    pub kind: Option<String>,
}

/// Where the manhole stands in New Halden.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteConfig {
    /// The manhole uses the city street nearest the city centre within this distance (metres).
    pub city_max_dist_m: f32,
    /// Half size of the ground the manhole levels (metres).
    pub pad_half_m: [f32; 2],
}

/// The sewers' palette (brick by kind, floors, ceilings, water, walkways, pipes).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SewerColors {
    pub tunnel: [u8; 3],
    pub junction: [u8; 3],
    pub pump: [u8; 3],
    pub ladder: [u8; 3],
    pub manhole: [u8; 3],
    pub floor: [u8; 3],
    pub ceiling: [u8; 3],
    pub water: [u8; 3],
    pub walkway: [u8; 3],
    pub pipe: [u8; 3],
}

impl SewersConfig {
    /// Parses the config from JSON text and checks every id it names.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("sewers.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/sewers.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/sewers.json").map_err(|e| format!("data/sewers.json: {e}"))?;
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
            if s.water && !(s.min[1] < self.water_level_m && self.water_level_m < s.max[1]) {
                return Err(format!("space '{}': the water surface must be inside a water space", s.id));
            }
        }
        if !self.spaces.iter().any(|s| s.kind == SpaceKind::Manhole) {
            return Err("no manhole space".into());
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
        if self.water_speed_multiplier <= 0.0 || self.water_speed_multiplier > 1.0 {
            return Err("waterSpeedMultiplier must be in (0, 1]".into());
        }
        if self.walkway_width_m <= 0.0 || self.walkway_above_water_m < 0.0 || self.pipe_radius_m <= 0.0 {
            return Err("walkway and pipe sizes must be positive".into());
        }
        if self.site.city_max_dist_m <= 0.0 {
            return Err("site: cityMaxDistM must be positive".into());
        }
        Ok(())
    }
}
