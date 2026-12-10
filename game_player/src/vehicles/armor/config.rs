//! Tuning for bolt-on car armor from `data/vehicle_armor.json` (V10 W6 V2).
//!
//! Every struct has a `Default` that mirrors the JSON file, and a test compares the two, so
//! the data file stays the source of truth while the code always has usable numbers.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::state::ArmorKind;

fn one() -> f32 {
    1.0
}

/// One bolt-on upgrade: the item that fits it, where its model sits, and what it changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArmorUpgradeDef {
    /// Name the vehicle bay shows.
    pub name: String,
    /// The crafted item that fits this upgrade.
    pub item: String,
    /// `.glb` model name under `assets/models/vehicles/`.
    pub model: String,
    /// Where the model sits on the car, in car-local metres (forward is -Z, ground is y 0).
    pub offset: [f32; 3],
    /// Multiplier on damage dealt when ramming.
    #[serde(default = "one")]
    pub ram_damage_mul: f32,
    /// Multiplier on car damage taken when ramming.
    #[serde(default = "one")]
    pub ram_car_damage_mul: f32,
    /// Multiplier on zombie damage to the car (window cages block most grabs).
    #[serde(default = "one")]
    pub zombie_grab_mul: f32,
    /// Extra trunk slots.
    #[serde(default)]
    pub trunk_slots: usize,
    /// Extra trunk carry weight in kg.
    #[serde(default)]
    pub trunk_weight_kg: f32,
    /// Extra fuel capacity in litres.
    #[serde(default)]
    pub fuel_litres: f32,
    /// Multiplier on the car's maximum hit points.
    #[serde(default = "one")]
    pub max_hp_mul: f32,
    /// Multiplier on top speed (armor is heavy).
    #[serde(default = "one")]
    pub top_speed_mul: f32,
    /// Multiplier on engine force.
    #[serde(default = "one")]
    pub accel_mul: f32,
    /// One line the vehicle bay shows under the name.
    #[serde(default)]
    pub description: String,
}

impl Default for ArmorUpgradeDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            item: String::new(),
            model: String::new(),
            offset: [0.0; 3],
            ram_damage_mul: 1.0,
            ram_car_damage_mul: 1.0,
            zombie_grab_mul: 1.0,
            trunk_slots: 0,
            trunk_weight_kg: 0.0,
            fuel_litres: 0.0,
            max_hp_mul: 1.0,
            top_speed_mul: 1.0,
            accel_mul: 1.0,
            description: String::new(),
        }
    }
}

/// Everything in `data/vehicle_armor.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleArmorConfig {
    /// How close the player must be to a car to open the vehicle bay.
    pub fit_reach_m: f32,
    /// One entry per [`ArmorKind`], keyed by its id.
    pub upgrades: BTreeMap<String, ArmorUpgradeDef>,
}

impl Default for VehicleArmorConfig {
    fn default() -> Self {
        let mut upgrades = BTreeMap::new();
        upgrades.insert(
            ArmorKind::Bullbar.id().to_string(),
            ArmorUpgradeDef {
                name: "Bullbar".into(),
                item: "armor_bullbar".into(),
                model: "armor_bullbar".into(),
                offset: [0.0, 0.25, -2.05],
                ram_damage_mul: 1.35,
                ram_car_damage_mul: 0.55,
                description: "Steel frame on the nose: hits harder and shrugs off ramming.".into(),
                ..ArmorUpgradeDef::default()
            },
        );
        upgrades.insert(
            ArmorKind::WindowCages.id().to_string(),
            ArmorUpgradeDef {
                name: "Window Cages".into(),
                item: "armor_window_cages".into(),
                model: "armor_window_cages".into(),
                offset: [0.0, 1.00, -0.15],
                zombie_grab_mul: 0.15,
                description: "Bars over the glass: zombies can barely reach inside.".into(),
                ..ArmorUpgradeDef::default()
            },
        );
        upgrades.insert(
            ArmorKind::RoofRack.id().to_string(),
            ArmorUpgradeDef {
                name: "Roof Rack".into(),
                item: "armor_roof_rack".into(),
                model: "armor_roof_rack".into(),
                offset: [0.0, 1.42, 0.10],
                trunk_slots: 8,
                trunk_weight_kg: 40.0,
                description: "A bolted roof basket: 8 more trunk slots and 40 kg more room.".into(),
                ..ArmorUpgradeDef::default()
            },
        );
        upgrades.insert(
            ArmorKind::FuelTank.id().to_string(),
            ArmorUpgradeDef {
                name: "Extra Fuel Tank".into(),
                item: "armor_extra_fuel_tank".into(),
                model: "armor_extra_fuel_tank".into(),
                offset: [0.0, 0.30, 1.55],
                fuel_litres: 20.0,
                description: "A spare can plumbed into the line: 20 more litres.".into(),
                ..ArmorUpgradeDef::default()
            },
        );
        upgrades.insert(
            ArmorKind::Plates.id().to_string(),
            ArmorUpgradeDef {
                name: "Armor Plates".into(),
                item: "armor_plates".into(),
                model: "armor_plates".into(),
                offset: [0.0, 0.30, 0.0],
                max_hp_mul: 1.5,
                top_speed_mul: 0.92,
                accel_mul: 0.96,
                description: "Welded steel over the panels: +50% hull, a bit slower.".into(),
                ..ArmorUpgradeDef::default()
            },
        );
        Self {
            fit_reach_m: 3.5,
            upgrades,
        }
    }
}

impl VehicleArmorConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("vehicle_armor.json: {e}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/vehicle_armor.json"))
    }

    /// The shared config, read from the repo once (defaults when the file is missing).
    pub fn shared() -> &'static Self {
        static CONFIG: OnceLock<VehicleArmorConfig> = OnceLock::new();
        CONFIG.get_or_init(|| Self::from_repo().unwrap_or_default())
    }

    /// One upgrade's numbers (the code default when the data file misses it).
    pub fn upgrade(&self, kind: ArmorKind) -> ArmorUpgradeDef {
        self.upgrades.get(kind.id()).cloned().unwrap_or_default()
    }

    /// The item that fits one upgrade.
    pub fn item(&self, kind: ArmorKind) -> String {
        self.upgrade(kind).item
    }
}
