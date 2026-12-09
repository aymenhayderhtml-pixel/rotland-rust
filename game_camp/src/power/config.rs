//! Power grid numbers, read from `data/power.json`.

use std::collections::HashMap;

use serde::Deserialize;

use super::grid::PowerKind;

/// The generator: what it makes while it burns fuel.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GeneratorDef {
    /// Watts made while running.
    pub output: f32,
    /// Item burned for fuel (`fuel_can`).
    pub fuel_item: String,
    /// Seconds one fuel item lasts.
    pub fuel_seconds: f32,
}

impl Default for GeneratorDef {
    fn default() -> Self {
        Self {
            output: 120.0, // data: power.json generator.output
            fuel_item: "fuel_can".to_string(), // data: power.json generator.fuelItem
            fuel_seconds: 300.0, // data: power.json generator.fuelSeconds
        }
    }
}

/// The solar panel: day-only output.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SolarDef {
    /// Watts at full daylight.
    pub output: f32,
    /// Below this day factor the panel makes nothing.
    pub min_day_factor: f32,
}

impl Default for SolarDef {
    fn default() -> Self {
        Self {
            output: 90.0, // data: power.json solar.output
            min_day_factor: 0.15, // data: power.json solar.minDayFactor
        }
    }
}

/// The battery bank: a buffer between sources and consumers.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BatteryDef {
    /// Stored energy in watt-seconds.
    pub capacity: f32,
    /// Most it takes in per second, in watts.
    pub charge_rate: f32,
    /// Most it gives out per second, in watts.
    pub discharge_rate: f32,
}

impl Default for BatteryDef {
    fn default() -> Self {
        Self {
            capacity: 18000.0, // data: power.json battery.capacity
            charge_rate: 120.0, // data: power.json battery.chargeRate
            discharge_rate: 120.0, // data: power.json battery.dischargeRate
        }
    }
}

/// A consumer: what the floodlight draws and how it looks when lit.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FloodlightDef {
    /// Watts drawn while lit.
    pub draw: f32,
    /// Light reach in metres.
    pub range_m: f32,
    /// Light brightness.
    pub energy: f32,
    /// Warm light colour (sRGB 0..1).
    pub color: [f32; 3],
    /// How high the lamp head sits above the part origin.
    pub height_m: f32,
}

impl Default for FloodlightDef {
    fn default() -> Self {
        Self {
            draw: 60.0, // data: power.json floodlight.draw
            range_m: 16.0, // data: power.json floodlight.rangeM
            energy: 1.5, // data: power.json floodlight.energy
            color: [1.0, 0.92, 0.7], // data: power.json floodlight.color
            height_m: 4.0, // data: power.json floodlight.heightM
        }
    }
}

/// Shape of `data/power.json`: wire range, the source/consumer numbers and the part roles.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PowerConfigData {
    /// A consumer needs a powered source or pole this close (metres, flat distance).
    pub wire_range_m: f32,
    /// At most this many powered floodlights are drawn as dynamic lights.
    pub max_floodlights: usize,
    /// Show the power line in the prompt when a power part is this close.
    pub prompt_range_m: f32,
    /// Night when the sun's day factor is under this.
    pub night_day_factor: f32,
    pub generator: GeneratorDef,
    pub solar: SolarDef,
    pub battery: BatteryDef,
    pub floodlight: FloodlightDef,
    /// Build part id -> role name ("generator", "solar", "battery", "pole", "floodlight").
    pub parts: HashMap<String, String>,
}

impl Default for PowerConfigData {
    fn default() -> Self {
        Self {
            wire_range_m: 12.0, // data: power.json wireRangeM
            max_floodlights: 4, // data: power.json maxFloodlights
            prompt_range_m: 6.0, // data: power.json promptRangeM
            night_day_factor: 0.25, // data: power.json nightDayFactor
            generator: GeneratorDef::default(),
            solar: SolarDef::default(),
            battery: BatteryDef::default(),
            floodlight: FloodlightDef::default(),
            parts: HashMap::new(),
        }
    }
}

impl PowerConfigData {
    /// Parses power.json text. A file with no keys gives the defaults.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads the power numbers from `data/power.json` in the repository.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let path = paths::repo_path("data/power.json");
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))
    }

    /// What a build part id does in the grid, or `None` for an ordinary part.
    pub fn part_kind(&self, part_id: &str) -> Option<PowerKind> {
        self.parts.get(part_id).and_then(|role| PowerKind::from_role(role))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_file_loads_and_names_every_power_part() {
        let cfg = PowerConfigData::from_repo().expect("data/power.json");
        assert!(cfg.wire_range_m > 0.0);
        assert_eq!(cfg.part_kind("generator_small"), Some(PowerKind::Generator));
        assert_eq!(cfg.part_kind("solar_panel"), Some(PowerKind::Solar));
        assert_eq!(cfg.part_kind("battery_bank"), Some(PowerKind::Battery));
        assert_eq!(cfg.part_kind("power_pole"), Some(PowerKind::Pole));
        assert_eq!(cfg.part_kind("floodlight"), Some(PowerKind::Floodlight));
        assert_eq!(cfg.part_kind("wall"), None);
    }
}
