//! The five wear parts of a car or bike and their health (V3).
//!
//! Health is a fraction (0 = broken, 1 = new) so the same numbers fit any vehicle and save
//! as plain JSON next to the vehicle's other state.

use game_core::items::Inventory;
use serde_json::Value;

use super::config::VehiclePartsConfig;

/// How many wear parts a vehicle has.
pub const PART_COUNT: usize = 5;

/// One wear part of a car or bike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PartKind {
    Engine,
    Battery,
    Tires,
    FuelTank,
    Chassis,
}

impl PartKind {
    pub const ALL: [PartKind; PART_COUNT] = [
        PartKind::Engine,
        PartKind::Battery,
        PartKind::Tires,
        PartKind::FuelTank,
        PartKind::Chassis,
    ];

    pub fn index(self) -> usize {
        match self {
            PartKind::Engine => 0,
            PartKind::Battery => 1,
            PartKind::Tires => 2,
            PartKind::FuelTank => 3,
            PartKind::Chassis => 4,
        }
    }

    /// The data and save id, such as `"fuel_tank"`.
    pub fn id(self) -> &'static str {
        match self {
            PartKind::Engine => "engine",
            PartKind::Battery => "battery",
            PartKind::Tires => "tires",
            PartKind::FuelTank => "fuel_tank",
            PartKind::Chassis => "chassis",
        }
    }

    /// The short label the inspect panel shows.
    pub fn name(self) -> &'static str {
        match self {
            PartKind::Engine => "Engine",
            PartKind::Battery => "Battery",
            PartKind::Tires => "Tires",
            PartKind::FuelTank => "Fuel Tank",
            PartKind::Chassis => "Chassis",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

/// Health of every wear part, as fractions 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleParts {
    health: [f32; PART_COUNT],
}

impl Default for VehicleParts {
    fn default() -> Self {
        Self {
            health: [1.0; PART_COUNT],
        }
    }
}

impl VehicleParts {
    /// Every part new.
    pub fn new() -> Self {
        Self::default()
    }

    /// Parts with explicit health fractions (clamped to 0..1).
    pub fn from_values(values: [f32; PART_COUNT]) -> Self {
        let mut parts = Self::default();
        for (i, value) in values.into_iter().enumerate() {
            parts.health[i] = value.clamp(0.0, 1.0);
        }
        parts
    }

    pub fn get(&self, kind: PartKind) -> f32 {
        self.health[kind.index()]
    }

    pub fn set(&mut self, kind: PartKind, value: f32) {
        self.health[kind.index()] = value.clamp(0.0, 1.0);
    }

    /// Every part's health, in [`PartKind::ALL`] order.
    pub fn all(&self) -> [f32; PART_COUNT] {
        self.health
    }

    pub fn average(&self) -> f32 {
        self.health.iter().sum::<f32>() / PART_COUNT as f32
    }

    pub fn is_broken(&self, kind: PartKind) -> bool {
        self.get(kind) <= 0.0
    }

    /// Takes `amount` (a fraction) off one part.
    pub fn damage(&mut self, kind: PartKind, amount: f32) {
        if amount > 0.0 {
            self.set(kind, self.get(kind) - amount);
        }
    }

    /// Spreads a hit over the chassis and one other part, so all parts wear over time.
    /// `amount` is a health fraction; the chassis always takes 40% of it.
    pub fn damage_spread(&mut self, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        // new: DECISIONS 2026-12-10 (V3: a hit wears the chassis plus one rotating part)
        let picked = ((amount * 1000.0) as usize) % PART_COUNT;
        self.damage(PartKind::Chassis, amount * 0.4);
        let other = PartKind::ALL[picked];
        let other = if other == PartKind::Chassis {
            PartKind::Engine
        } else {
            other
        };
        self.damage(other, amount * 0.6);
    }

    /// Puts `amount` back into the worst part. Returns how much was restored.
    pub fn repair_worst(&mut self, amount: f32) -> f32 {
        if amount <= 0.0 {
            return 0.0;
        }
        let Some(kind) = self.worst_kind() else {
            return 0.0;
        };
        let before = self.get(kind);
        self.set(kind, before + amount);
        self.get(kind) - before
    }

    /// The part with the least health (ties go to the earlier part).
    pub fn worst_kind(&self) -> Option<PartKind> {
        PartKind::ALL.into_iter().min_by(|a, b| {
            self.get(*a)
                .total_cmp(&self.get(*b))
                .then(a.index().cmp(&b.index()))
        })
    }

    /// The worst part's health.
    pub fn worst(&self) -> f32 {
        self.worst_kind().map(|k| self.get(k)).unwrap_or(1.0)
    }

    /// Puts a part back to new. Returns false when it was already full.
    pub fn replace(&mut self, kind: PartKind) -> bool {
        if self.get(kind) >= 1.0 {
            return false;
        }
        self.set(kind, 1.0);
        true
    }

    /// Uses a part item from the bag on `kind`: the full part item first, then a patch item.
    /// Returns what was consumed and restored, or `None` when the bag has nothing useful.
    pub fn use_item(&mut self, kind: PartKind, inventory: &mut Inventory) -> Option<PartRepair> {
        let cfg = VehiclePartsConfig::shared();
        if self.get(kind) >= 1.0 {
            return None;
        }
        let item = cfg.item(kind);
        if inventory.remove(item, 1) {
            let before = self.get(kind);
            self.set(kind, 1.0);
            return Some(PartRepair {
                part: kind,
                item: item.to_string(),
                restored: 1.0 - before,
            });
        }
        if let Some(patch) = cfg.patch_item(kind)
            && inventory.remove(patch, 1)
        {
            let before = self.get(kind);
            let amount = cfg.engine.patch_amount;
            self.set(kind, before + amount);
            return Some(PartRepair {
                part: kind,
                item: patch.to_string(),
                restored: self.get(kind) - before,
            });
        }
        None
    }

    /// The save value: one health number per part id.
    pub fn to_save(&self) -> Value {
        let mut map = serde_json::Map::new();
        for kind in PartKind::ALL {
            map.insert(
                kind.id().to_string(),
                Value::from(f64::from(self.get(kind))),
            );
        }
        Value::Object(map)
    }

    /// Restores from a save value. Missing parts stay as they are (old saves stay full).
    pub fn from_save(&mut self, value: &Value) {
        for kind in PartKind::ALL {
            if let Some(v) = value.get(kind.id()).and_then(Value::as_f64) {
                self.set(kind, v as f32);
            }
        }
    }

    /// One row per part for the inspect panel.
    pub fn statuses(&self) -> Vec<PartStatus> {
        let cfg = VehiclePartsConfig::shared();
        PartKind::ALL
            .into_iter()
            .map(|kind| PartStatus {
                kind,
                name: kind.name(),
                fraction: self.get(kind),
                item: cfg.item(kind).to_string(),
                patch_item: cfg.patch_item(kind).map(str::to_string),
                label: self.label(kind, cfg),
            })
            .collect()
    }

    fn label(&self, kind: PartKind, cfg: &VehiclePartsConfig) -> &'static str {
        let health = self.get(kind);
        match kind {
            PartKind::Battery if health <= cfg.battery.dead_below => "DEAD",
            PartKind::Tires if health <= cfg.tires.flat_below => "FLAT",
            PartKind::FuelTank if health < cfg.fuel_tank.leak_below => "LEAKING",
            PartKind::Engine if health < cfg.engine.stall_below => "STALLS",
            _ if health <= 0.01 => "BROKEN",
            // new: DECISIONS 2026-12-10 (V3 display bands for a part bar)
            _ if health < 0.25 => "CRITICAL",
            _ if health < 0.5 => "LOW",
            _ => "OK",
        }
    }
}

/// One part row for the inspect panel.
#[derive(Clone, Debug, PartialEq)]
pub struct PartStatus {
    pub kind: PartKind,
    pub name: &'static str,
    pub fraction: f32,
    pub item: String,
    pub patch_item: Option<String>,
    pub label: &'static str,
}

impl PartStatus {
    /// True when the part is worn enough to be worth replacing.
    pub fn needs_work(&self) -> bool {
        self.fraction < 1.0
    }
}

/// What one part item did.
#[derive(Clone, Debug, PartialEq)]
pub struct PartRepair {
    pub part: PartKind,
    pub item: String,
    pub restored: f32,
}
