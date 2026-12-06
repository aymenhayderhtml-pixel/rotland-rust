//! Numbers for storm fronts from `data/weather_fronts.json` (R88).

use serde::Deserialize;

/// One weighted entry of the front table.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct FrontWeight {
    pub front: FrontKind,
    pub weight: f32,
}

/// What a front brings. `Calm` is clear sky; the others become a weather kind per biome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrontKind {
    Calm,
    Rain,
    Storm,
    Snow,
}

/// Validated front settings.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct FrontConfig {
    /// Days each front lasts (build-up, peak and clearing are shares of this).
    pub period_days: f32,
    /// The first days of a new world are always calm.
    pub calm_first_days: f32,
    /// Share of the period used by the build-up (intensity rises from 0).
    pub build_share: f32,
    /// Share of the period used by the clearing (intensity falls to 0).
    pub clear_share: f32,
    /// Weakest peak of a front (0..1); the real peak is picked per front between this and 1.
    pub peak_min: f32,
    /// Weighted table of front kinds.
    pub table: Vec<FrontWeight>,
    /// Biomes where a snow front is snow (elsewhere snow fronts are rain).
    pub cold_biomes: Vec<String>,
    /// Biomes where rain and storm fronts are sandstorms.
    pub desert_biomes: Vec<String>,
}

impl FrontConfig {
    /// Parses and validates the JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: FrontConfig =
            serde_json::from_str(text).map_err(|e| format!("weather_fronts.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/weather_fronts.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/weather_fronts.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        if !(self.period_days.is_finite() && self.period_days > 0.0) {
            return Err(format!("weather_fronts.json: bad period_days {}", self.period_days));
        }
        if !(self.calm_first_days.is_finite() && self.calm_first_days >= 0.0) {
            return Err(format!("weather_fronts.json: bad calm_first_days {}", self.calm_first_days));
        }
        let shares_ok = self.build_share > 0.0
            && self.clear_share > 0.0
            && self.build_share + self.clear_share <= 1.0;
        if !shares_ok {
            return Err("weather_fronts.json: build_share and clear_share must be > 0 and add up to <= 1".into());
        }
        if !(0.0..=1.0).contains(&self.peak_min) {
            return Err(format!("weather_fronts.json: bad peak_min {}", self.peak_min));
        }
        if self.table.is_empty() || self.table.iter().any(|w| !(w.weight.is_finite() && w.weight > 0.0)) {
            return Err("weather_fronts.json: table must be non-empty with positive weights".into());
        }
        Ok(())
    }
}
