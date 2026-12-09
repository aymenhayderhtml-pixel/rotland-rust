//! Custom player map pins, manual looted-place marks, and map layer toggles.
//!
//! Saved under `systems.extra["map_pins"]`.

use std::collections::BTreeSet;

use glam::Vec2;
use serde::{Deserialize, Serialize};

/// Save key in `systems.extra` for custom map pins, looted overrides, and layer toggles.
pub const MAP_PINS_SAVE_ID: &str = "map_pins";

/// Maximum length (in Unicode scalar values) of a custom pin's short label.
// new: DECISIONS 2026-12-09 (short label limit on custom map pins)
pub const MAX_PIN_LABEL_LEN: usize = 24;

/// Six selectable colours for custom player map pins.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PinColor {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
}

impl PinColor {
    /// All six selectable pin colours in display order.
    pub const ALL: [PinColor; 6] = [
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Blue,
        Self::Purple,
    ];

    /// Stable save key for this colour.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Yellow => "yellow",
            Self::Green => "green",
            Self::Blue => "blue",
            Self::Purple => "purple",
        }
    }

    /// Parses a colour from its save key (case-insensitive).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "red" => Some(Self::Red),
            "orange" => Some(Self::Orange),
            "yellow" => Some(Self::Yellow),
            "green" => Some(Self::Green),
            "blue" => Some(Self::Blue),
            "purple" => Some(Self::Purple),
            _ => None,
        }
    }

    /// Human-readable name for tooltips and UI.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Orange => "Orange",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Purple => "Purple",
        }
    }

    /// sRGB colour bytes `[r, g, b]` used on both the big map and compass bar.
    // new: DECISIONS 2026-12-09 (6 distinct high-contrast map pin colours)
    pub const fn rgb(self) -> [u8; 3] {
        match self {
            Self::Red => [225, 70, 70],
            Self::Orange => [245, 145, 50],
            Self::Yellow => [240, 205, 60],
            Self::Green => [85, 200, 105],
            Self::Blue => [75, 165, 240],
            Self::Purple => [180, 105, 230],
        }
    }
}

/// Toggleable overlay layers on the big map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MapLayer {
    Towns,
    Traders,
    Pins,
    Mine,
}

impl MapLayer {
    /// All four toggleable map layers in toolbar order.
    pub const ALL: [MapLayer; 4] = [Self::Towns, Self::Traders, Self::Pins, Self::Mine];

    /// Short display label for the map toolbar toggle button.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Towns => "Towns",
            Self::Traders => "Traders",
            Self::Pins => "Pins",
            Self::Mine => "Mine",
        }
    }
}

/// Visibility flags for the four toggleable big-map layers (all enabled by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MapLayerToggles {
    pub towns: bool,
    pub traders: bool,
    pub pins: bool,
    pub mine: bool,
}

impl Default for MapLayerToggles {
    fn default() -> Self {
        Self {
            towns: true,
            traders: true,
            pins: true,
            mine: true,
        }
    }
}

impl MapLayerToggles {
    /// Returns whether `layer` is currently shown on the big map.
    pub const fn is_enabled(self, layer: MapLayer) -> bool {
        match layer {
            MapLayer::Towns => self.towns,
            MapLayer::Traders => self.traders,
            MapLayer::Pins => self.pins,
            MapLayer::Mine => self.mine,
        }
    }

    /// Flips `layer` and returns its new enabled state.
    pub fn toggle(&mut self, layer: MapLayer) -> bool {
        let slot = match layer {
            MapLayer::Towns => &mut self.towns,
            MapLayer::Traders => &mut self.traders,
            MapLayer::Pins => &mut self.pins,
            MapLayer::Mine => &mut self.mine,
        };
        *slot = !*slot;
        *slot
    }
}

/// A custom player-placed pin on the world map (also shown on the HUD compass).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapPin {
    pub id: u64,
    pub position: Vec2,
    pub color: PinColor,
    pub label: String,
}

/// Normalizes a user-supplied pin label: trims whitespace, collapses control chars, and caps length.
pub fn sanitize_pin_label(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_PIN_LABEL_LEN)
        .collect();
    cleaned.trim().to_string()
}

/// Saved custom map pins, manually looted places, and layer visibility toggles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapPinsState {
    pub next_id: u64,
    pub pins: Vec<MapPin>,
    pub looted_places: BTreeSet<String>,
    pub layers: MapLayerToggles,
}

impl Default for MapPinsState {
    fn default() -> Self {
        Self {
            next_id: 1,
            pins: Vec::new(),
            looted_places: BTreeSet::new(),
            layers: MapLayerToggles::default(),
        }
    }
}

impl MapPinsState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Canonical place id used to mark an outer town as looted.
    pub fn town_place_id(town_key: &str) -> String {
        format!("town:{town_key}")
    }

    /// Places a new custom pin at world XZ `position` and returns its assigned id.
    pub fn add_pin(&mut self, position: Vec2, color: PinColor, label: &str) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        let pos = if position.x.is_finite() && position.y.is_finite() {
            position
        } else {
            Vec2::ZERO
        };
        self.pins.push(MapPin {
            id,
            position: pos,
            color,
            label: sanitize_pin_label(label),
        });
        id
    }

    /// Removes the custom pin with `id`. Returns true if a pin was removed.
    pub fn remove_pin(&mut self, id: u64) -> bool {
        let before = self.pins.len();
        self.pins.retain(|p| p.id != id);
        self.pins.len() != before
    }

    /// Returns true if `place_id` has been manually marked as looted.
    pub fn is_looted(&self, place_id: &str) -> bool {
        self.looted_places.contains(place_id)
    }

    /// Marks or unmarks a place (`poi_id` or `town:<key>`) as looted.
    pub fn set_looted(&mut self, place_id: &str, looted: bool) {
        if place_id.is_empty() {
            return;
        }
        if looted {
            self.looted_places.insert(place_id.to_string());
        } else {
            self.looted_places.remove(place_id);
        }
    }

    /// Serializes pins, looted places, and layer toggles for `systems.extra["map_pins"]`.
    pub fn to_save(&self) -> serde_json::Value {
        let pins: Vec<serde_json::Value> = self
            .pins
            .iter()
            .map(|p| {
                serde_json::json!({
                    "id": p.id,
                    "x": p.position.x,
                    "z": p.position.y,
                    "color": p.color.key(),
                    "label": p.label,
                })
            })
            .collect();
        let looted: Vec<&str> = self.looted_places.iter().map(String::as_str).collect();
        serde_json::json!({
            "nextId": self.next_id,
            "pins": pins,
            "lootedPlaces": looted,
            "layers": self.layers,
        })
    }

    /// Restores pins, looted places, and layer toggles from save JSON, ignoring corrupt entries.
    pub fn from_save(&mut self, data: &serde_json::Value) {
        *self = Self::new();
        let Some(obj) = data.as_object() else {
            return;
        };

        let mut max_seen_id = 0u64;
        if let Some(arr) = obj.get("pins").and_then(|v| v.as_array()) {
            for entry in arr {
                let Some(x) = entry.get("x").and_then(|v| v.as_f64()).map(|v| v as f32) else {
                    continue;
                };
                let Some(z) = entry.get("z").and_then(|v| v.as_f64()).map(|v| v as f32) else {
                    continue;
                };
                if !x.is_finite() || !z.is_finite() {
                    continue;
                }
                let raw_id = entry.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                let id = if raw_id > 0 && !self.pins.iter().any(|p| p.id == raw_id) {
                    raw_id
                } else {
                    max_seen_id + 1
                };
                max_seen_id = max_seen_id.max(id);
                let color = entry
                    .get("color")
                    .and_then(|v| v.as_str())
                    .and_then(PinColor::parse)
                    .unwrap_or_default();
                let label = entry
                    .get("label")
                    .and_then(|v| v.as_str())
                    .map(sanitize_pin_label)
                    .unwrap_or_default();
                self.pins.push(MapPin {
                    id,
                    position: Vec2::new(x, z),
                    color,
                    label,
                });
            }
        }

        let saved_next = obj.get("nextId").and_then(|v| v.as_u64()).unwrap_or(1);
        self.next_id = saved_next.max(max_seen_id + 1).max(1);

        if let Some(arr) = obj.get("lootedPlaces").and_then(|v| v.as_array()) {
            for entry in arr {
                if let Some(id) = entry.as_str()
                    && !id.is_empty()
                {
                    self.looted_places.insert(id.to_string());
                }
            }
        }

        if let Some(layers_val) = obj.get("layers")
            && let Ok(layers) = serde_json::from_value::<MapLayerToggles>(layers_val.clone())
        {
            self.layers = layers;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pin_colors_have_six_distinct_values_and_roundtrip() {
        assert_eq!(PinColor::ALL.len(), 6);
        let mut rgbs = std::collections::HashSet::new();
        for color in PinColor::ALL {
            assert_eq!(PinColor::parse(color.key()), Some(color));
            assert!(!color.label().is_empty());
            assert!(rgbs.insert(color.rgb()));
        }
        assert_eq!(PinColor::parse("unknown"), None);
    }

    #[test]
    fn add_remove_pins_and_sanitize_label() {
        let mut state = MapPinsState::new();
        let long_label = "  VeryLongPinLabelExceedingTwentyFourCharacters \n";
        let id1 = state.add_pin(Vec2::new(10.0, -25.0), PinColor::Blue, long_label);
        let id2 = state.add_pin(Vec2::new(-50.0, 80.0), PinColor::Green, "Stash");

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(state.pins.len(), 2);
        assert_eq!(state.pins[0].label.chars().count(), MAX_PIN_LABEL_LEN);
        assert_eq!(state.pins[1].label, "Stash");

        assert!(state.remove_pin(id1));
        assert!(!state.remove_pin(id1));
        assert_eq!(state.pins.len(), 1);
        assert_eq!(state.pins[0].id, id2);
    }

    #[test]
    fn looted_places_and_layer_toggles_work() {
        let mut state = MapPinsState::new();
        assert!(state.layers.towns);
        assert!(state.layers.traders);
        assert!(state.layers.pins);
        assert!(state.layers.mine);

        assert!(!state.layers.toggle(MapLayer::Traders));
        assert!(!state.layers.is_enabled(MapLayer::Traders));
        assert!(state.layers.toggle(MapLayer::Traders));

        let town_id = MapPinsState::town_place_id("pinewood");
        assert!(!state.is_looted(&town_id));
        state.set_looted(&town_id, true);
        assert!(state.is_looted(&town_id));
        state.set_looted(&town_id, false);
        assert!(!state.is_looted(&town_id));
    }

    #[test]
    fn save_and_restore_roundtrip_and_skips_corrupt_entries() {
        let mut state = MapPinsState::new();
        state.add_pin(Vec2::new(120.0, -45.0), PinColor::Purple, "Ammo Cache");
        state.add_pin(Vec2::new(-30.0, 210.0), PinColor::Orange, "Gas");
        state.set_looted("poi_cabin_3", true);
        state.set_looted(&MapPinsState::town_place_id("millbrook"), true);
        state.layers.toggle(MapLayer::Mine);
        state.layers.toggle(MapLayer::Towns);

        let saved = state.to_save();
        let mut restored = MapPinsState::new();
        restored.from_save(&saved);
        assert_eq!(restored, state);

        // Next pin gets an ID strictly above restored pins.
        let id3 = restored.add_pin(Vec2::ZERO, PinColor::Red, "New");
        assert!(id3 >= 3);

        // Corrupt / partial save data never panics and keeps defaults for missing fields.
        let corrupt = serde_json::json!({
            "pins": [
                { "x": 1.0, "z": 2.0, "color": "invalid", "label": "Ok" },
                { "x": "bad", "z": 2.0 }
            ],
            "lootedPlaces": ["", "poi_1"]
        });
        let mut partial = MapPinsState::new();
        partial.from_save(&corrupt);
        assert_eq!(partial.pins.len(), 1);
        assert_eq!(partial.pins[0].color, PinColor::Red);
        assert_eq!(partial.pins[0].label, "Ok");
        assert!(!partial.is_looted(""));
        assert!(partial.is_looted("poi_1"));
        assert!(partial.layers.towns);
    }
}
