//! The five bolt-on car armor pieces and which ones a car has (V10 W6 V2).
//!
//! A fitted set is five booleans, so it saves as a short list of ids inside the car record.

use game_core::items::Inventory;
use serde_json::Value;

use super::config::VehicleArmorConfig;
use super::effects::{ArmorEffects, armor_effects};

/// How many bolt-on armor pieces a car can have.
pub const ARMOR_COUNT: usize = 5;

/// One bolt-on car armor piece.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArmorKind {
    Bullbar,
    WindowCages,
    RoofRack,
    FuelTank,
    Plates,
}

impl ArmorKind {
    pub const ALL: [ArmorKind; ARMOR_COUNT] = [
        ArmorKind::Bullbar,
        ArmorKind::WindowCages,
        ArmorKind::RoofRack,
        ArmorKind::FuelTank,
        ArmorKind::Plates,
    ];

    pub fn index(self) -> usize {
        match self {
            ArmorKind::Bullbar => 0,
            ArmorKind::WindowCages => 1,
            ArmorKind::RoofRack => 2,
            ArmorKind::FuelTank => 3,
            ArmorKind::Plates => 4,
        }
    }

    /// The data and save id, such as `"window_cages"`.
    pub fn id(self) -> &'static str {
        match self {
            ArmorKind::Bullbar => "bullbar",
            ArmorKind::WindowCages => "window_cages",
            ArmorKind::RoofRack => "roof_rack",
            ArmorKind::FuelTank => "extra_fuel_tank",
            ArmorKind::Plates => "armor_plates",
        }
    }

    /// The short label the vehicle bay shows.
    pub fn name(self) -> &'static str {
        match self {
            ArmorKind::Bullbar => "Bullbar",
            ArmorKind::WindowCages => "Window Cages",
            ArmorKind::RoofRack => "Roof Rack",
            ArmorKind::FuelTank => "Extra Fuel Tank",
            ArmorKind::Plates => "Armor Plates",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

/// Which armor pieces one car has fitted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VehicleArmor {
    fitted: [bool; ARMOR_COUNT],
}

impl VehicleArmor {
    /// No armor fitted.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_fitted(&self, kind: ArmorKind) -> bool {
        self.fitted[kind.index()]
    }

    /// Turns one piece on or off. Returns false when it was already in that state.
    pub fn set(&mut self, kind: ArmorKind, on: bool) -> bool {
        if self.fitted[kind.index()] == on {
            return false;
        }
        self.fitted[kind.index()] = on;
        true
    }

    /// Fits one piece. Returns false when it was already fitted.
    pub fn fit(&mut self, kind: ArmorKind) -> bool {
        self.set(kind, true)
    }

    /// Takes one piece off. Returns false when it was not fitted.
    pub fn remove(&mut self, kind: ArmorKind) -> bool {
        self.set(kind, false)
    }

    /// Uses the upgrade's item from the bag to fit it. Returns false when already fitted
    /// or the bag has no item.
    pub fn fit_item(
        &mut self,
        kind: ArmorKind,
        inventory: &mut Inventory,
        cfg: &VehicleArmorConfig,
    ) -> bool {
        if self.is_fitted(kind) {
            return false;
        }
        let item = cfg.item(kind);
        if inventory.remove(&item, 1) {
            self.fit(kind);
            true
        } else {
            false
        }
    }

    pub fn fitted_count(&self) -> usize {
        self.fitted.iter().filter(|on| **on).count()
    }

    /// Every fitted piece, in [`ArmorKind::ALL`] order.
    pub fn fitted(&self) -> impl Iterator<Item = ArmorKind> + '_ {
        ArmorKind::ALL.into_iter().filter(|kind| self.is_fitted(*kind))
    }

    /// What the fitted pieces do to the car, using the shared config.
    pub fn effects(&self) -> ArmorEffects {
        armor_effects(self)
    }

    /// The save value: the ids of the fitted pieces (an old save has no key at all).
    pub fn to_save(&self) -> Value {
        Value::Array(
            self.fitted()
                .map(|kind| Value::from(kind.id()))
                .collect(),
        )
    }

    /// Restores from a save value. An empty or unknown value leaves the car bare.
    pub fn from_save(&mut self, value: &Value) {
        self.fitted = [false; ARMOR_COUNT];
        let Some(list) = value.as_array() else {
            // Also accept the older object form {"bullbar": true, ...}.
            for kind in ArmorKind::ALL {
                if value.get(kind.id()).and_then(Value::as_bool).unwrap_or(false) {
                    self.fit(kind);
                }
            }
            return;
        };
        for id in list.iter().filter_map(Value::as_str) {
            if let Some(kind) = ArmorKind::from_id(id) {
                self.fit(kind);
            }
        }
    }
}
