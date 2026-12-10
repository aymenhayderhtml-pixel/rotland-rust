use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::economy::config::{EconomyConfigData, EconomyLoadError, StockEntry};
use crate::economy::supply_demand::{price_multiplier, stock_after_sale, SupplyDemand};

pub const TRADER_SAVE_ID: &str = "trader";

/// Per-shop stock tracking quantities and daily morning restock.
/// Port of `scripts/Economy/TraderStock.cs` (SaveId: "trader").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TraderStock {
    qty: BTreeMap<String, u32>,
    order: Vec<String>,
    last_restock_day: i32,
    base_stock: Vec<StockEntry>,
    /// Multiplier on each restock quantity (camp stock tier). Set by the camp each tick, not saved.
    #[serde(skip, default = "default_restock_mult")]
    restock_mult: f32,
    /// Supply and demand settings from the camp config. Set by the camp, not saved.
    #[serde(skip, default)]
    supply: SupplyDemand,
    /// True when the trader's town is overrun (R95). Set by the camp each frame, not saved.
    #[serde(skip, default)]
    closed: bool,
    /// Faction standing multiplier on prices (V10 N1). Set by the camp each tick, not saved.
    #[serde(skip, default = "default_restock_mult")]
    faction_price_mult: f32,
    /// True when the trader's faction refuses to trade (rep too low). Set by the camp, not saved.
    #[serde(skip, default)]
    faction_refuses: bool,
    /// V10 W6 W5 world event: global price multiplier (trader boom). Set by the game, not saved.
    #[serde(skip, default = "default_restock_mult")]
    event_price_mult: f32,
    /// V10 W6 W5 world event: fuel price multiplier (fuel drought). Set by the game, not saved.
    #[serde(skip, default = "default_restock_mult")]
    event_fuel_price_mult: f32,
    /// V10 W6 W5 world event: restock multiplier (trader boom stock). Set by the game, not saved.
    #[serde(skip, default = "default_restock_mult")]
    event_restock_mult: f32,
}

fn default_restock_mult() -> f32 {
    1.0
}


/// A restock quantity: the base count times the multiplier, rounded, never below 0.
fn restocked_qty(base: u32, mult: f32) -> u32 {
    (base as f32 * mult).round().max(0.0) as u32
}

/// A multiplier from outside (a world event): 1.0 when it is not a sane positive number.
fn sane_mult(mult: f32) -> f32 {
    if mult.is_finite() && mult > 0.0 { mult } else { 1.0 }
}

impl TraderStock {
    /// Initializes trader stock from the given configuration, filling full stock initially.
    pub fn new(config: &EconomyConfigData) -> Self {
        Self::from_entries(&config.stock)
    }

    /// Loads the economy configuration from the repo and initializes trader stock.
    pub fn from_repo() -> Result<Self, EconomyLoadError> {
        let config = EconomyConfigData::from_repo()?;
        Ok(Self::new(&config))
    }

    /// Initializes stock from a list of stock entries.
    pub fn from_entries(entries: &[StockEntry]) -> Self {
        let mut order = Vec::with_capacity(entries.len());
        let mut qty = BTreeMap::new();
        let mut base_stock = Vec::with_capacity(entries.len());

        for entry in entries {
            order.push(entry.id.clone());
            qty.insert(entry.id.clone(), entry.qty);
            base_stock.push(entry.clone());
        }

        Self {
            qty,
            order,
            last_restock_day: 0,
            base_stock,
            restock_mult: 1.0,
            supply: SupplyDemand::default(),
            closed: false,
            faction_price_mult: 1.0,
            faction_refuses: false,
            event_price_mult: 1.0,
            event_fuel_price_mult: 1.0,
            event_restock_mult: 1.0,
        }
    }

    /// Closes or opens the shop (R95: the trader's town was overrun). A closed shop buys and sells nothing.
    pub fn set_closed(&mut self, closed: bool) {
        self.closed = closed;
    }

    /// True when the shop is closed (its town was overrun).
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Sets the faction standing effects: a price multiplier and whether the faction refuses to trade.
    /// A non-finite or non-positive multiplier counts as 1.0.
    pub fn set_faction_standing(&mut self, price_mult: f32, refuses: bool) {
        self.faction_price_mult = if price_mult.is_finite() && price_mult > 0.0 {
            price_mult
        } else {
            1.0
        };
        self.faction_refuses = refuses;
    }

    /// The faction's price multiplier on this trader (1.0 when neutral).
    pub fn faction_price_mult(&self) -> f32 {
        self.faction_price_mult
    }

    /// V10 W6 W5: sets the world-event price multipliers (global trader prices and fuel prices).
    /// Non-finite or negative values count as 1.0 (no change).
    pub fn set_event_pricing(&mut self, price_mult: f32, fuel_price_mult: f32) {
        self.event_price_mult = sane_mult(price_mult);
        self.event_fuel_price_mult = sane_mult(fuel_price_mult);
    }

    /// V10 W6 W5: sets the world-event restock multiplier (trader boom gives more stock).
    pub fn set_event_restock_mult(&mut self, mult: f32) {
        self.event_restock_mult = sane_mult(mult);
    }

    /// V10 W6 W5: the event price multiplier used now (1.0 when no event runs).
    pub fn event_price_mult(&self) -> f32 {
        self.event_price_mult
    }

    /// True when the trader's faction refuses to trade with the player (rep at or below the floor).
    pub fn faction_refuses(&self) -> bool {
        self.faction_refuses
    }

    /// Sets the restock multiplier (the camp's stock tier). Used by the next refill.
    pub fn set_restock_mult(&mut self, mult: f32) {
        self.restock_mult = mult;
    }

    /// Copies the supply and demand settings (the camp sets them each tick).
    pub fn set_supply_demand(&mut self, cfg: &SupplyDemand) {
        self.supply = cfg.clone();
    }

    /// The supply and demand settings in use.
    pub fn supply_demand(&self) -> &SupplyDemand {
        &self.supply
    }

    /// The base (full shelf) count of an item from the config. 0 if the id is unknown.
    pub fn base_qty(&self, id: &str) -> u32 {
        self.base_stock
            .iter()
            .find(|entry| entry.id == id)
            .map_or(0, |entry| entry.qty)
    }

    /// Price multiplier for one item from its shelf (1.0 for unknown items), times the
    /// faction standing multiplier (V10 N1), times the world-event multipliers (V10 W6 W5).
    /// Fuel (item ids starting with "fuel") also takes the fuel-drought multiplier.
    pub fn price_multiplier_for(&self, id: &str) -> f32 {
        let fuel = if id.starts_with("fuel") { self.event_fuel_price_mult } else { 1.0 };
        price_multiplier(self.qty(id), self.base_qty(id), &self.supply)
            * self.faction_price_mult
            * self.event_price_mult
            * fuel
    }

    /// Puts `units` sold by the player back on the shelf, up to the cap.
    /// Items the shop does not list (base count 0) are never kept.
    pub fn receive(&mut self, id: &str, units: u32) {
        let base = self.base_qty(id);
        if base == 0 || units == 0 {
            return;
        }
        let next = stock_after_sale(self.qty(id), base, units, &self.supply);
        self.qty.insert(id.to_string(), next);
    }

    /// The in-game day of the last refill (0 before the first one).
    pub fn last_restock_day(&self) -> i32 {
        self.last_restock_day
    }

    /// Item ids in the order their config lists them.
    pub fn order(&self) -> &[String] {
        &self.order
    }

    /// How many of an item the shop holds in stock.
    /// // Godot: TraderStock.cs Qty
    pub fn qty(&self, id: &str) -> u32 {
        self.qty.get(id).copied().unwrap_or(0)
    }

    /// Takes units off the shelf. Returns true if the quantity was taken, false if insufficient.
    /// // Godot: TraderStock.cs Take
    pub fn take(&mut self, id: &str, count: u32) -> bool {
        if count == 0 {
            return true;
        }
        let Some(current) = self.qty.get_mut(id) else {
            return false;
        };
        if *current < count {
            return false;
        }
        *current -= count;
        true
    }

    /// Refills stock to full when the hour has reached restock_hour and day > last_restock_day.
    /// // Godot: TraderStock.cs Tick
    pub fn tick(&mut self, day: i32, hour: u32, restock_hour: u32) {
        if hour >= restock_hour && day > self.last_restock_day {
            self.fill_all();
            self.last_restock_day = day;
        }
    }

    /// Helper for tick using the restock_hour from EconomyConfigData.
    pub fn tick_with_config(&mut self, day: i32, hour: u32, config: &EconomyConfigData) {
        self.tick(day, hour, config.restock_hour);
    }

    /// Refills all item quantities back to their base stock counts.
    /// // Godot: TraderStock.cs FillAll
    pub fn fill_all(&mut self) {
        for entry in &self.base_stock {
            let qty = restocked_qty(entry.qty, self.restock_mult * self.event_restock_mult);
            if let Some(slot) = self.qty.get_mut(&entry.id) {
                *slot = qty;
            } else {
                self.qty.insert(entry.id.clone(), qty);
            }
        }
    }

    /// Serializes stock using Godot save keys ("qty" object and "restockDay" integer).
    /// // Godot: TraderStock.cs Save
    pub fn to_save(&self) -> serde_json::Value {
        let mut qty_map = serde_json::Map::new();
        for id in &self.order {
            qty_map.insert(id.clone(), serde_json::Value::from(self.qty(id)));
        }
        serde_json::json!({
            "qty": serde_json::Value::Object(qty_map),
            "restockDay": self.last_restock_day
        })
    }

    /// Restores stock from Godot save data.
    /// // Godot: TraderStock.cs Load
    pub fn from_save(&mut self, data: &serde_json::Value) {
        if self.order.is_empty() {
            self.fill_all();
        }
        self.last_restock_day = data
            .get("restockDay")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;

        if let Some(qty_obj) = data.get("qty").and_then(|v| v.as_object()) {
            for id in &self.order {
                if let Some(val) = qty_obj.get(id).and_then(|v| v.as_i64()) {
                    let qty = val.max(0) as u32;
                    if let Some(slot) = self.qty.get_mut(id) {
                        *slot = qty;
                    } else {
                        self.qty.insert(id.clone(), qty);
                    }
                }
            }
        }
    }

    /// Creates a TraderStock instance from configuration and Godot save data.
    pub fn from_save_value(data: &serde_json::Value, config: &EconomyConfigData) -> Self {
        let mut stock = Self::new(config);
        stock.from_save(data);
        stock
    }
}
