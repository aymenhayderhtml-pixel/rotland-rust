//! Numbers for the wet world from `data/wetness.json` (R88).

use serde::Deserialize;

/// Puddle numbers (`puddles` in `data/wetness.json`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PuddleConfig {
    /// Most puddles drawn at once.
    pub max: usize,
    /// Size of the grid cell each puddle is placed in, in metres.
    pub cell_m: f32,
    /// Puddles are only placed this close to the centre (the player), in metres.
    pub range_m: f32,
    /// Wetness below this has no puddles.
    pub min_wetness: f32,
    /// Chance of a puddle in a cell at full wetness (0..1).
    pub chance_at_full: f32,
    /// Smallest puddle radius at full wetness, metres.
    pub radius_min_m: f32,
    /// Largest puddle radius at full wetness, metres.
    pub radius_max_m: f32,
    /// Lift of the puddle surface above the ground, metres.
    pub lift_m: f32,
}

/// Wetness numbers: rain fills it, sun and dark dry it.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct WetnessConfig {
    /// Wetness gained per game second in full rain.
    pub rain_rate_per_s: f32,
    /// Extra rain strength for storms.
    pub storm_rate_mul: f32,
    /// Wetness lost per game second in daylight with no rain.
    pub dry_sun_per_s: f32,
    /// Wetness lost per game second at night with no rain.
    pub dry_dark_per_s: f32,
    /// How much the wet look darkens the ground at full wetness (0..1).
    pub wet_look_darken: f32,
    pub puddles: PuddleConfig,
}

impl WetnessConfig {
    /// Parses the JSON text and checks the ranges.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: WetnessConfig =
            serde_json::from_str(text).map_err(|e| format!("wetness.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/wetness.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/wetness.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        let p = &self.puddles;
        let rates_ok = [self.rain_rate_per_s, self.storm_rate_mul, self.dry_sun_per_s, self.dry_dark_per_s]
            .iter()
            .all(|v| v.is_finite() && *v >= 0.0);
        let unit_ok = [self.wet_look_darken, p.min_wetness, p.chance_at_full]
            .iter()
            .all(|v| (0.0..=1.0).contains(v));
        let sizes_ok = p.cell_m > 0.0 && p.range_m >= 0.0 && p.radius_min_m >= 0.0 && p.radius_max_m >= p.radius_min_m;
        if !rates_ok || !unit_ok || !sizes_ok {
            return Err("wetness.json: a number is out of range".into());
        }
        Ok(())
    }
}
