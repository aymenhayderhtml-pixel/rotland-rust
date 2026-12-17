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
    /// Fog starts this far from the camera, in metres (V22-T3). Old settings: 120.
    #[serde(default = "default_fog_begin")]
    pub fog_begin: f32,
    /// Fog is full at this distance, in metres (V22-T3). Old settings: 190.
    #[serde(default = "default_fog_end")]
    pub fog_end: f32,
    /// Multiplies every prop and character detail distance (1.0 = today; 2.0 sees the same
    /// detail twice as far) (V22-T3).
    #[serde(default = "default_lod_distance_scale")]
    pub lod_distance_scale: f32,
    /// Props keep their full model this much longer (1.0 = the base distance) before the simpler one
    /// takes over (v3.2). Missing or 0 = the same as `lod_distance_scale`.
    #[serde(default)]
    pub detail_distance_scale: f32,
}

/// Fog start used when the preset has no `fogBegin` (today's value). // moved: rotland/src/light.rs
fn default_fog_begin() -> f32 {
    120.0
}

/// Fog end used when the preset has no `fogEnd` (today's value). // moved: rotland/src/light.rs
fn default_fog_end() -> f32 {
    190.0
}

/// Detail distance scale used when the preset has no `lodDistanceScale` (today's value). // new: DECISIONS 2026-12-08
fn default_lod_distance_scale() -> f32 {
    1.0
}

/// The view distance values one preset gives the renderer each frame (V22-T3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewDistance {
    pub fog_begin: f32,
    pub fog_end: f32,
    pub lod_scale: f32,
    pub detail_scale: f32,
}

impl Default for ViewDistance {
    /// Today's view: fog 120 m to 190 m, no detail scaling.
    fn default() -> Self {
        Self { fog_begin: default_fog_begin(), fog_end: default_fog_end(), lod_scale: default_lod_distance_scale(), detail_scale: default_lod_distance_scale() }
    }
}

impl GraphicsPreset {
    /// The view distance part of this preset. A zero or negative detail scale counts as 1.0 (today).
    pub fn view_distance(&self) -> ViewDistance {
        let lod_scale = if self.lod_distance_scale > 0.0 { self.lod_distance_scale } else { 1.0 };
        // Never longer than the sight itself
        let detail_scale = if self.detail_distance_scale > 0.0 { self.detail_distance_scale.min(lod_scale) } else { lod_scale };
        ViewDistance { fog_begin: self.fog_begin, fog_end: self.fog_end, lod_scale, detail_scale }
    }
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
                fog_begin: 120.0, // data: graphics_presets.json low.fogBegin
                fog_end: 190.0, // data: graphics_presets.json low.fogEnd
                lod_distance_scale: 1.0, // data: graphics_presets.json low.lodDistanceScale
                detail_distance_scale: 1.0, // data: graphics_presets.json low.detailDistanceScale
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
                fog_begin: 120.0, // data: graphics_presets.json medium.fogBegin
                fog_end: 190.0, // data: graphics_presets.json medium.fogEnd
                lod_distance_scale: 1.0, // data: graphics_presets.json medium.lodDistanceScale
                detail_distance_scale: 1.0, // data: graphics_presets.json medium.detailDistanceScale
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
                fog_begin: 120.0, // data: graphics_presets.json high.fogBegin
                fog_end: 190.0, // data: graphics_presets.json high.fogEnd
                lod_distance_scale: 1.0, // data: graphics_presets.json high.lodDistanceScale
                detail_distance_scale: 1.0, // data: graphics_presets.json high.detailDistanceScale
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
    fn graphics_preset_high_row_is_at_least_the_old_high() {
        // v2.2 (2026-12-08): High was tuned up for the owner's laptop (30 FPS average target); it may
        // only go up from the old values (shadow 50 m, load radius 3, unload 4, full scale, density 1).
        let cfg = GraphicsPresetsData::from_repo().expect("data/graphics_presets.json must load");
        let high = preset_values(Preset::High, &cfg);
        assert!(high.shadows);
        assert!(high.shadow_distance >= 50.0);
        assert!(high.load_radius >= 3 && high.unload_radius > high.load_radius);
        assert_eq!(high.render_scale, 1.0);
        assert!(high.ground_density >= 1.0);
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
    fn graphics_preset_view_keys_default_to_today_when_missing() {
        let text = r#"{
            "shadows": true, "shadowDistance": 35.0, "loadRadius": 3, "unloadRadius": 4,
            "renderScale": 1.0, "groundDensity": 1.0, "glow": true, "lampCount": 32
        }"#;
        let preset: GraphicsPreset = serde_json::from_str(text).expect("old preset row must parse");
        assert_eq!(preset.fog_begin, 120.0);
        assert_eq!(preset.fog_end, 190.0);
        assert_eq!(preset.lod_distance_scale, 1.0);
        assert_eq!(preset.view_distance(), ViewDistance::default());
    }

    #[test]
    fn graphics_preset_view_keys_are_read_when_present() {
        let text = r#"{
            "shadows": true, "shadowDistance": 35.0, "loadRadius": 3, "unloadRadius": 4,
            "renderScale": 1.0, "groundDensity": 1.0, "glow": true, "lampCount": 32,
            "fogBegin": 200.0, "fogEnd": 400.0, "lodDistanceScale": 2.0
        }"#;
        let preset: GraphicsPreset = serde_json::from_str(text).expect("preset row must parse");
        let view = preset.view_distance();
        assert_eq!(view, ViewDistance { fog_begin: 200.0, fog_end: 400.0, lod_scale: 2.0, detail_scale: 2.0 });
    }

    #[test]
    fn graphics_preset_zero_lod_scale_counts_as_today() {
        let mut preset = GraphicsPresetsData::default().high;
        preset.lod_distance_scale = 0.0;
        assert_eq!(preset.view_distance().lod_scale, 1.0);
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
