//! Wind sway numbers (R75): how far grass, bushes and leaves bend, and which props sway.
//! The numbers live in `data/wind.json`; a missing or broken file falls back to the built-in values.

use std::sync::OnceLock;

use serde::Deserialize;

/// The whole of `data/wind.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WindData {
    /// Sway at the top of a plant with no wind (metres).
    pub sway_m: f32,
    /// Extra sway per metre per second of weather wind (metres).
    pub per_wind_mps_m: f32,
    /// Largest sway at any wind speed (metres).
    pub max_sway_m: f32,
    /// Seconds for one full swing.
    pub period_s: f32,
    /// Phase change per metre of world distance, so gusts travel across a field.
    pub phase_per_m: f32,
    /// Height (metres) where a plant bends its full amount; the base stays put.
    pub full_height_m: f32,
    /// Prop names that start with one of these sway. Everything else stays still.
    pub swaying_prefixes: Vec<String>,
}

impl Default for WindData {
    /// The values as written in `data/wind.json` (used if the file cannot be read).
    fn default() -> Self {
        Self {
            sway_m: 0.10,           // data: wind.json sway_m
            per_wind_mps_m: 0.02,   // data: wind.json per_wind_mps_m
            max_sway_m: 0.22,       // data: wind.json max_sway_m
            period_s: 3.2,          // data: wind.json period_s
            phase_per_m: 0.45,      // data: wind.json phase_per_m
            full_height_m: 1.0,     // data: wind.json full_height_m
            swaying_prefixes: ["grass_", "flowers_", "fern", "reeds", "cattails", "bush_", "desert_shrub", "snow_shrub", "snow_bush_small", "alpine_flowers", "leaves_", "weeds_"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }
}

impl WindData {
    /// Reads `data/wind.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/wind.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }

    /// True when a prop with this id sways in the wind.
    pub fn sways(&self, id: &str) -> bool {
        self.swaying_prefixes.iter().any(|p| id.starts_with(p.as_str()))
    }

    /// Sway amplitude (metres) for a weather wind speed (m/s), capped at `max_sway_m`.
    pub fn amplitude(&self, wind_speed: f32) -> f32 {
        let speed = if wind_speed.is_finite() { wind_speed.abs() } else { 0.0 };
        (self.sway_m + self.per_wind_mps_m * speed).min(self.max_sway_m).max(0.0)
    }

    /// The two uniform vec4s the shaders read (`wind`, `wind2`) for this frame.
    /// `wind` = [time s, amplitude m, wind dir x, wind dir z]; `wind2` = [angular speed, phase per m, full height m, 0].
    pub fn uniforms(&self, time: f32, wind: [f32; 2]) -> ([f32; 4], [f32; 4]) {
        let len = (wind[0] * wind[0] + wind[1] * wind[1]).sqrt();
        let dir = if len > 1e-4 { [wind[0] / len, wind[1] / len] } else { [1.0, 0.0] };
        let omega = std::f32::consts::TAU / self.period_s.max(0.1);
        (
            [time, self.amplitude(len), dir[0], dir[1]],
            [omega, self.phase_per_m, self.full_height_m.max(0.1), 0.0],
        )
    }
}

/// The wind look read once per run (falls back to the built-in values).
pub fn cached() -> &'static WindData {
    static LOOK: OnceLock<WindData> = OnceLock::new();
    LOOK.get_or_init(|| match WindData::from_repo() {
        Ok(data) => data,
        Err(e) => {
            log::warn!("wind.json: {e}; using built-in values");
            WindData::default()
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_file_matches_the_built_in_values() {
        let file = WindData::from_repo().expect("data/wind.json reads");
        assert_eq!(file, WindData::default());
    }

    #[test]
    fn amplitude_grows_with_wind_and_is_capped() {
        let d = WindData::default();
        assert!((d.amplitude(0.0) - 0.10).abs() < 1e-6);
        assert!(d.amplitude(4.0) > d.amplitude(0.0));
        assert!((d.amplitude(1000.0) - d.max_sway_m).abs() < 1e-6);
        assert!((d.amplitude(f32::NAN) - d.sway_m).abs() < 1e-6, "a bad wind speed counts as calm");
    }

    #[test]
    fn only_listed_prefixes_sway() {
        let d = WindData::default();
        assert!(d.sways("grass_tuft_a"));
        assert!(d.sways("bush_01"));
        assert!(!d.sways("tree_pine_01"), "trunks stay still");
        assert!(!d.sways("boulder_big"));
        assert!(!d.sways("roof_bush"), "a roof bush is part of a building");
    }

    #[test]
    fn direction_is_unit_length_and_defaults_to_east() {
        let d = WindData::default();
        let (a, b) = d.uniforms(2.0, [3.0, 4.0]);
        assert!((a[2] * a[2] + a[3] * a[3] - 1.0).abs() < 1e-5);
        assert_eq!(a[0], 2.0, "time is passed through");
        let (calm, _) = d.uniforms(0.0, [0.0, 0.0]);
        assert_eq!((calm[2], calm[3]), (1.0, 0.0));
        assert!((b[0] - std::f32::consts::TAU / d.period_s).abs() < 1e-5);
    }
}
