//! Map colours, label size and loading them from the data files.

use engine::egui::Color32;
use world::metro::park::default_park;
use world::metro::stadium::default_stadium;
use world::metro::subway::default_subway;

use super::labels::{R45MapLabels, R46aMapLabels, RooftopMapLabels};

/// Colours and label size from `data/map.json` (`metro_*` keys).
#[derive(Debug, Clone, PartialEq)]
pub struct MetroMapConfig {
    pub outline_color: Color32,
    pub street_color: Color32,
    pub label_size: f32,
    pub label_color: Color32,
    /// Map labels for the R44 safe house tower and rooftop camp tower (empty = no label).
    pub rooftop: RooftopMapLabels,
    /// Map labels for the R45 wild park and stadium (empty = no label).
    pub r45: R45MapLabels,
    /// Map label for the R46a subway stations (empty = no label).
    pub r46a: R46aMapLabels,
}

impl Default for MetroMapConfig {
    fn default() -> Self {
        Self {
            outline_color: Color32::from_rgb(154, 174, 154), // data: map.json metro_outline_color
            street_color: Color32::from_rgb(69, 69, 74),     // data: map.json metro_street_color
            label_size: 16.0,                                // data: map.json metro_label_size
            label_color: Color32::from_rgb(245, 240, 225),   // data: map.json metro_label_color
            rooftop: RooftopMapLabels::default(),
            r45: R45MapLabels::default(),
            r46a: R46aMapLabels::default(),
        }
    }
}

/// The R45 park and stadium labels from their data files.
fn r45_labels_from_repo() -> R45MapLabels {
    R45MapLabels {
        park: default_park().map_label.clone(),
        stadium: default_stadium().map_label.clone(),
    }
}

/// The rooftop tower labels from the safe house data (the `mapLabel` keys). Missing data = no label.
fn rooftop_labels_from_repo() -> RooftopMapLabels {
    RooftopMapLabels {
        safe_house: game::safe_house::SafeHouseConfig::from_repo()
            .map(|c| c.map_label)
            .unwrap_or_default(),
        rooftop_camp: world::metro::safehouse::safe_house_layout()
            .map(|l| l.rooftop_camp.map_label.clone())
            .unwrap_or_default(),
    }
}

impl MetroMapConfig {
    /// Reads the `metro_*` keys of a `data/map.json` text. Missing or bad keys keep their defaults.
    pub fn load(json: &str) -> Self {
        let mut cfg = Self::default();
        let Ok(root) = serde_json::from_str::<serde_json::Value>(json) else {
            return cfg;
        };
        if let Some(c) = root.get("metro_outline_color").and_then(parse_hex) {
            cfg.outline_color = c;
        }
        if let Some(c) = root.get("metro_street_color").and_then(parse_hex) {
            cfg.street_color = c;
        }
        if let Some(s) = root
            .get("metro_label_size")
            .and_then(serde_json::Value::as_f64)
        {
            cfg.label_size = s as f32;
        }
        if let Some(c) = root.get("metro_label_color").and_then(parse_hex) {
            cfg.label_color = c;
        }
        cfg
    }

    /// Reads `data/map.json` from the repo; a missing file gives the defaults.
    pub fn load_default() -> Self {
        let mut cfg = match std::fs::read_to_string(paths::repo_path("data/map.json")) {
            Ok(text) => Self::load(&text),
            Err(_) => Self::default(),
        };
        cfg.rooftop = rooftop_labels_from_repo();
        cfg.r45 = r45_labels_from_repo();
        cfg.r46a = R46aMapLabels { subway: default_subway().map_label.clone() };
        cfg
    }
}

/// Parses a `#rrggbb` string.
fn parse_hex(v: &serde_json::Value) -> Option<Color32> {
    let hex = v.as_str()?.trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let channel = |range: std::ops::Range<usize>| u8::from_str_radix(&hex[range], 16).ok();
    Some(Color32::from_rgb(
        channel(0..2)?,
        channel(2..4)?,
        channel(4..6)?,
    ))
}
