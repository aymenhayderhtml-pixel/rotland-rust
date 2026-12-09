//! The nest numbers, read from `data/nests.json`.

use serde::Deserialize;

/// One loot drop of a destroyed nest (`loot` in data/nests.json).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NestLootEntry {
    /// Item id from data/items.json.
    pub item: String,
    /// How many go to the bag.
    pub count: u32,
}

/// Every nest number and list (data/nests.json).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NestConfigData {
    /// Nests placed in each outer town.
    pub per_town: u32,
    /// Nests placed in the city (0 without a city).
    pub per_city: u32,
    /// Part of the city half size the nests may use (1 = the whole city).
    pub city_radius_fraction: f32,
    /// A nest stays this far inside the edge of a town.
    pub town_margin_m: f32,
    /// Minimum distance between two nests.
    pub min_spacing_m: f32,
    /// Placement tries per nest before it falls back to the anchor centre.
    pub place_tries: u32,
    /// HP of one nest.
    pub max_hp: f32,
    /// HP bands: a defense wave every 1/waveBands of the HP lost.
    pub wave_bands: u32,
    /// Zombies per defense wave.
    pub wave_zombies: u32,
    /// Zombie kinds of a defense wave, cycled.
    pub wave_kinds: Vec<String>,
    /// How far from the nest a wave spawns.
    pub wave_radius_m: f32,
    /// Zombie kind that wanders in around a nest.
    pub spawn_kind: String,
    /// Seconds between ambient spawns.
    pub spawn_every_s: f32,
    /// Most ambient zombies kept alive per nest.
    pub max_spawned: u32,
    /// The nest only spawns while the player is this close.
    pub active_range_m: f32,
    /// Ring radius of an ambient spawn around the nest.
    pub spawn_radius_m: f32,
    /// Town threat added per day for each alive nest.
    pub threat_per_day: f64,
    /// Town threat removed when a nest is destroyed.
    pub threat_relief: f64,
    /// The nest marks itself on the map this close to the player.
    pub marker_seen_m: f32,
    /// Gun and melee target radius of the nest body.
    pub body_radius_m: f32,
    /// Height of the nest body target (the head sphere sits on top, no headshots).
    pub body_height_m: f32,
    /// Model id in the pack.
    pub model: String,
    /// Loot a destroyed nest drops.
    pub loot: Vec<NestLootEntry>,
}

impl NestConfigData {
    /// Reads data/nests.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/nests.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the nest numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are usable (a bad file turns nests off instead of panicking).
    pub fn validate(&self) -> Result<(), String> {
        if self.max_hp <= 0.0 || !self.max_hp.is_finite() {
            return Err("nests maxHp must be above 0".to_string());
        }
        if self.wave_bands == 0 {
            return Err("nests waveBands must be at least 1".to_string());
        }
        if self.spawn_every_s <= 0.0 || !self.spawn_every_s.is_finite() {
            return Err("nests spawnEveryS must be above 0".to_string());
        }
        if self.min_spacing_m < 0.0 {
            return Err("nests minSpacingM must be 0 or more".to_string());
        }
        if !(0.0..=1.0).contains(&self.city_radius_fraction) {
            return Err("nests cityRadiusFraction must be 0..1".to_string());
        }
        Ok(())
    }

    /// Zombie kind for the `n`-th zombie of a defense wave (kinds cycle, empty uses spawnKind).
    pub fn wave_kind(&self, n: u32) -> &str {
        self.wave_kinds
            .get(n as usize % self.wave_kinds.len().max(1))
            .map(String::as_str)
            .unwrap_or(self.spawn_kind.as_str())
    }
}
