//! The numbers of the influence maps, read from `data/influence.json`.

use std::error::Error;
use std::path::Path;

use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GridNumbers {
    /// Size of one grid cell (m).
    pub cell_metres: f32,
    /// The grid covers this many metres each way from its centre (the player).
    pub half_size_metres: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScentNumbers {
    pub drop_every_metres: f32,
    pub radius_metres: f32,
    pub amount: f32,
    pub decay_per_second: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NoiseNumbers {
    /// A sound of radius r adds `r * amount_per_radius_metre`, at most `max_amount`, at its centre.
    pub amount_per_radius_metre: f32,
    pub max_amount: f32,
    pub decay_per_second: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct KillZoneNumbers {
    pub radius_metres: f32,
    pub amount: f32,
    pub decay_per_second: f32,
    /// How strongly zombies steer away from kill zones when they hunt (0 = not at all).
    pub avoid_weight: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CampSectorNumbers {
    pub count: usize,
    /// Zombies within this many metres of the wall line count as breaching it.
    pub wall_band_metres: f32,
    pub breach_per_second: f32,
    pub decay_per_second: f32,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HuntNumbers {
    /// Below this scent+noise strength a zombie has no hunt direction.
    pub min_strength: f32,
    /// A hunting zombie walks this far (m) along the direction.
    pub goal_metres: f32,
}

/// The whole of `data/influence.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InfluenceConfig {
    pub grid: GridNumbers,
    /// Decay runs this often (s), not every frame.
    pub update_seconds: f32,
    pub scent: ScentNumbers,
    pub noise: NoiseNumbers,
    pub kill_zone: KillZoneNumbers,
    pub camp_sectors: CampSectorNumbers,
    pub hunt: HuntNumbers,
}

impl InfluenceConfig {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::from_json(&text)?)
    }

    /// The real game data (`data/influence.json`), found at run time.
    pub fn load_default() -> Result<Self, Box<dyn Error>> {
        Self::load(&paths::repo_path("data/influence.json"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_file_parses() {
        let cfg = InfluenceConfig::load_default().expect("data/influence.json");
        assert!(cfg.grid.cell_metres > 0.0);
        assert!(cfg.camp_sectors.count >= 4);
        assert!(cfg.update_seconds > 0.0);
    }

    #[test]
    fn unknown_keys_are_refused() {
        let text = include_str!("../../../data/influence.json").replace("\"updateSeconds\"", "\"updateSecondz\"");
        assert!(InfluenceConfig::from_json(&text).is_err());
    }
}
