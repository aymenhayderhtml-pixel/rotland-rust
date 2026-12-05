//! Graphics presets Low / Medium / High (R54-01). The numbers live in `data/graphics_presets.json`.
//! High is today's look and the default. Low and Medium cut shadows, streaming radius,
//! ground-clutter density and render scale. Colours and city detail never change.

use std::sync::OnceLock;

use serde::Deserialize;

/// The values one preset turns into, read by the game each frame.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphicsPreset {
    pub shadows: bool,
    pub shadow_distance: f32,
    pub load_radius: i32,
    pub unload_radius: i32,
    pub render_scale: f32,
    pub ground_density: f32,
    /// Glow (bloom) on or off (R74). Off on Low.
    pub glow: bool,
    /// Most small lights (campfires, street lamps, burning cars) at night (R76). At most 32.
    pub lamp_count: usize,
}

/// The three rows of `data/graphics_presets.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct GraphicsPresetsData {
    pub low: GraphicsPreset,
    pub medium: GraphicsPreset,
    pub high: GraphicsPreset,
}

/// The preset names shown in the Video tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Low,
    Medium,
    High,
}

impl Preset {
    /// Parses a preset name, ignoring case. Unknown names give `None`.
    pub fn parse(name: &str) -> Option<Preset> {
        match name.trim().to_ascii_lowercase().as_str() {
            "low" => Some(Preset::Low),
            "medium" => Some(Preset::Medium),
            "high" => Some(Preset::High),
            _ => None,
        }
    }

    /// The name saved in `settings.json`.
    pub fn key(self) -> &'static str {
        match self {
            Preset::Low => "low",
            Preset::Medium => "medium",
            Preset::High => "high",
        }
    }
}

impl Default for GraphicsPresetsData {
    /// The values as written in `data/graphics_presets.json` (used if the file cannot be read).
    fn default() -> Self {
        Self {
            low: GraphicsPreset {
                shadows: false,
                shadow_distance: 30.0, // data: graphics_presets.json low.shadowDistance
                load_radius: 2, // data: graphics_presets.json low.loadRadius
                unload_radius: 3, // data: graphics_presets.json low.unloadRadius
                render_scale: 0.6, // data: graphics_presets.json low.renderScale
                ground_density: 0.5, // data: graphics_presets.json low.groundDensity
                glow: false, // data: graphics_presets.json low.glow
                lamp_count: 16, // data: graphics_presets.json low.lampCount
            },
            medium: GraphicsPreset {
                shadows: true,
                shadow_distance: 35.0, // data: graphics_presets.json medium.shadowDistance
                load_radius: 3, // data: graphics_presets.json medium.loadRadius
                unload_radius: 4, // data: graphics_presets.json medium.unloadRadius
                render_scale: 0.75, // data: graphics_presets.json medium.renderScale
                ground_density: 0.75, // data: graphics_presets.json medium.groundDensity
                glow: true, // data: graphics_presets.json medium.glow
                lamp_count: 24, // data: graphics_presets.json medium.lampCount
            },
            high: GraphicsPreset {
                shadows: true,
                shadow_distance: 50.0, // data: graphics_presets.json high.shadowDistance
                load_radius: 3, // data: graphics_presets.json high.loadRadius
                unload_radius: 4, // data: graphics_presets.json high.unloadRadius
                render_scale: 1.0, // data: graphics_presets.json high.renderScale
                ground_density: 1.0, // data: graphics_presets.json high.groundDensity
                glow: true, // data: graphics_presets.json high.glow
                lamp_count: 32, // data: graphics_presets.json high.lampCount
            },
        }
    }
}

impl GraphicsPresetsData {
    /// Reads `data/graphics_presets.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/graphics_presets.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("could not read {}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("could not parse {}: {e}", path.display()))
    }
}

/// The presets read once per run from the repo (falls back to the built-in values).
pub fn cached() -> &'static GraphicsPresetsData {
    static DATA: OnceLock<GraphicsPresetsData> = OnceLock::new();
    DATA.get_or_init(|| match GraphicsPresetsData::from_repo() {
        Ok(data) => data,
        Err(err) => {
            log::warn!("graphics presets: {err}; using built-in values");
            GraphicsPresetsData::default()
        }
    })
}

/// The values of one preset.
pub fn preset_values(p: Preset, cfg: &GraphicsPresetsData) -> GraphicsPreset {
    match p {
        Preset::Low => cfg.low,
        Preset::Medium => cfg.medium,
        Preset::High => cfg.high,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_preset_high_row_matches_today() {
        let cfg = GraphicsPresetsData::from_repo().expect("data/graphics_presets.json must load");
        let high = preset_values(Preset::High, &cfg);
        assert!(high.shadows);
        assert_eq!(high.shadow_distance, 50.0);
        assert_eq!(high.load_radius, 3);
        assert_eq!(high.unload_radius, 4);
        assert_eq!(high.render_scale, 1.0);
        assert_eq!(high.ground_density, 1.0);
        assert_eq!(high, preset_values(Preset::High, &GraphicsPresetsData::default()));
    }

    #[test]
    fn graphics_preset_low_below_medium_below_high() {
        let cfg = GraphicsPresetsData::from_repo().expect("data/graphics_presets.json must load");
        let low = preset_values(Preset::Low, &cfg);
        let med = preset_values(Preset::Medium, &cfg);
        let high = preset_values(Preset::High, &cfg);
        assert!(low.shadow_distance < med.shadow_distance && med.shadow_distance < high.shadow_distance);
        assert!(low.load_radius < med.load_radius && med.load_radius <= high.load_radius);
        assert!(low.unload_radius < med.unload_radius && med.unload_radius <= high.unload_radius);
        assert!(low.render_scale < med.render_scale && med.render_scale < high.render_scale);
        assert!(low.ground_density < med.ground_density && med.ground_density < high.ground_density);
        assert!(!low.shadows);
        assert!(!low.glow, "glow is off on Low");
        assert!(med.glow && high.glow, "glow is on from Medium up");
    }

    #[test]
    fn graphics_preset_parse_ignores_case_and_rejects_unknown() {
        assert_eq!(Preset::parse("LOW"), Some(Preset::Low));
        assert_eq!(Preset::parse(" medium "), Some(Preset::Medium));
        assert_eq!(Preset::parse("High"), Some(Preset::High));
        assert_eq!(Preset::parse("ultra"), None);
        assert_eq!(Preset::parse(""), None);
        assert_eq!(Preset::High.key(), "high");
    }
}
