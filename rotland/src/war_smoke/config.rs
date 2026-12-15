//! Configuration for distant war smoke columns, loaded from `data/war_view.json` (`"smoke"`).

use std::sync::OnceLock;

use serde::Deserialize;

/// Tuning numbers for distant territory smoke plumes and night base glow.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SmokeConfig {
    /// Game days for an Overrun/OwnerChanged/Raided smoke column to fade to zero.
    pub fade_days: f32,
    /// Minimum territory `threat` (0..1) that spawns a thin "fighting there" column.
    pub threat_threshold: f32,
    /// Strength (0..1) used for a threat-only thin column.
    pub threat_strength: f32,
    /// Full smoke column height in metres (80..200 m).
    pub height_m: f32,
    /// Height multiplier for threat-only thin columns.
    pub thin_height_scale: f32,
    /// Width and particle-size multiplier for threat-only thin columns.
    pub thin_width_scale: f32,
    /// Particle radius (half-extent, metres) at the base of a full column.
    pub size_base_m: f32,
    /// Particle radius (half-extent, metres) at the top of a full column.
    pub size_top_m: f32,
    /// Upward rise speed of smoke puffs in metres per second.
    pub rise_speed_mps: f32,
    /// Maximum horizontal billow radius in metres near the top of the plume.
    pub drift_m: f32,
    /// Height above ground (metres) where the plume starts.
    pub base_offset_m: f32,
    /// Alpha smoke particles per full column.
    pub particles_per_column: usize,
    /// Alpha smoke particles per thin threat column.
    pub thin_particles_per_column: usize,
    /// Maximum simultaneous columns drawn (strongest/nearest prioritized).
    pub max_columns: usize,
    /// Peak smoke opacity at strength 1.0.
    pub alpha_max: f32,
    /// Dark grey linear RGB at the bottom of the column.
    pub smoke_color_bottom: [f32; 3],
    /// Slightly lighter grey linear RGB near the top of the column.
    pub smoke_color_top: [f32; 3],
    /// Additive orange glow particles at the base during night.
    pub glow_particles: usize,
    /// Height span (metres) of the night base glow.
    pub glow_height_m: f32,
    /// Radius (metres) of each night base glow particle.
    pub glow_size_m: f32,
    /// Linear RGB of the night base glow.
    pub glow_color: [f32; 3],
    /// Peak opacity of the night base glow at strength 1.0.
    pub glow_alpha: f32,
    /// Hour (0..24) when night glow turns on.
    pub night_start_hour: f32,
    /// Hour (0..24) when night glow turns off.
    pub night_end_hour: f32,
}

impl Default for SmokeConfig {
    fn default() -> Self {
        // data: war_view.json smoke
        Self {
            fade_days: 4.0,
            threat_threshold: 0.8,
            threat_strength: 0.45,
            height_m: 160.0,
            thin_height_scale: 0.55,
            thin_width_scale: 0.5,
            size_base_m: 12.0,
            size_top_m: 28.0,
            rise_speed_mps: 7.0,
            drift_m: 18.0,
            base_offset_m: 6.0,
            particles_per_column: 18,
            thin_particles_per_column: 12,
            max_columns: 8,
            alpha_max: 0.58,
            smoke_color_bottom: [0.12, 0.12, 0.13],
            smoke_color_top: [0.22, 0.22, 0.24],
            glow_particles: 4,
            glow_height_m: 24.0,
            glow_size_m: 16.0,
            glow_color: [1.0, 0.45, 0.1],
            glow_alpha: 0.65,
            night_start_hour: 20.0,
            night_end_hour: 6.0,
        }
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct WarViewFile {
    smoke: SmokeConfig,
}

static CONFIG: OnceLock<SmokeConfig> = OnceLock::new();

/// Parses the `"smoke"` section from a `data/war_view.json` string.
pub fn parse_config(raw: &str) -> Result<SmokeConfig, serde_json::Error> {
    let file: WarViewFile = serde_json::from_str(raw)?;
    Ok(file.smoke)
}

/// Cached smoke tuning loaded once from `data/war_view.json` (falls back to defaults on error).
pub fn config() -> &'static SmokeConfig {
    CONFIG.get_or_init(|| {
        let path = paths::repo_path("data/war_view.json");
        match std::fs::read_to_string(&path) {
            Ok(raw) => match parse_config(&raw) {
                Ok(cfg) => cfg,
                Err(e) => {
                    log::warn!("war_view.json smoke parse failed, using defaults: {e}");
                    SmokeConfig::default()
                }
            },
            Err(e) => {
                log::warn!("war_view.json missing, using smoke defaults: {e}");
                SmokeConfig::default()
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_smoke_object_while_ignoring_hordes_sibling() {
        let raw = r#"{
            "hordes": { "maxColumns": 6 },
            "smoke": { "fadeDays": 5.0, "threatThreshold": 0.75, "heightM": 180.0 }
        }"#;
        let cfg = parse_config(raw).expect("valid json");
        assert!((cfg.fade_days - 5.0).abs() < 1e-5);
        assert!((cfg.threat_threshold - 0.75).abs() < 1e-5);
        assert!((cfg.height_m - 180.0).abs() < 1e-5);
        assert_eq!(cfg.particles_per_column, SmokeConfig::default().particles_per_column);
    }

    #[test]
    fn repo_war_view_json_loads_smoke_section() {
        let raw = std::fs::read_to_string(paths::repo_path("data/war_view.json"))
            .expect("data/war_view.json exists");
        let cfg = parse_config(&raw).expect("data/war_view.json parses");
        assert!(cfg.height_m >= 80.0 && cfg.height_m <= 200.0);
        assert!(cfg.fade_days > 0.0);
    }
}
