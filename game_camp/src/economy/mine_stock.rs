//! Pure mine entrance shop rules: ore buyback prices, gear stock, and sell-all ores (MINE-6).
//! Numbers live in `data/mine.json` under `shop`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use game_core::items::{Inventory, ItemRegistry};

use crate::economy::rules::BuyBlocker;
use crate::economy::wallet::Wallet;

/// One prop belonging to the mine entrance shop stall, in stall-local metres.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineShopProp {
    pub model: String,
    #[serde(rename = "offsetM")]
    pub offset_m: [f32; 3],
    pub yaw_deg: f32,
}

/// One piece of mining gear sold by the mine shop (pickaxe, flashlight).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineShopGear {
    pub id: String,
    pub price: i32,
    pub qty: u32,
}

/// Shape of the `shop` block in `data/mine.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MineShopConfig {
    pub map_label: String,
    #[serde(rename = "interactRangeM")]
    pub interact_range_m: f32,
    #[serde(rename = "standOffsetM")]
    pub stand_offset_m: [f32; 3],
    pub stand_yaw_deg: f32,
    pub props: Vec<MineShopProp>,
    pub stock: Vec<MineShopGear>,
    pub ore_prices: BTreeMap<String, i32>,
}

#[derive(Deserialize)]
struct MineShopFile {
    shop: MineShopConfig,
}

impl MineShopConfig {
    /// Loads the `shop` block of `data/mine.json` from the repository path.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/mine.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("could not read mine shop config: {e}"))?;
        Self::from_mine_json(&text)
    }

    /// Parses a full `data/mine.json` document and returns its `shop` block.
    pub fn from_mine_json(text: &str) -> Result<Self, String> {
        serde_json::from_str::<MineShopFile>(text)
            .map(|f| f.shop)
            .map_err(|e| format!("could not parse mine shop config: {e}"))
    }

    /// Parses a standalone `shop` JSON object (useful in unit tests).
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("could not parse mine shop config: {e}"))
    }

    /// Checks that every gear and ore item exists in `items` and all prices are positive.
    pub fn validate(&self, items: &ItemRegistry) -> Result<(), String> {
        if self.interact_range_m <= 0.0 || !self.interact_range_m.is_finite() {
            return Err("mine shop interactRangeM must be positive".to_string());
        }
        for entry in &self.stock {
            if !items.contains(&entry.id) {
                return Err(format!(
                    "mine shop stocks '{}', which is not in items.json",
                    entry.id
                ));
            }
            if entry.price <= 0 {
                return Err(format!(
                    "mine shop price for '{}' must be positive",
                    entry.id
                ));
            }
        }
        for (ore_id, &price) in &self.ore_prices {
            if !items.contains(ore_id) {
                return Err(format!(
                    "mine shop buys ore '{}', which is not in items.json",
                    ore_id
                ));
            }
            if price <= 0 {
                return Err(format!(
                    "mine shop ore price for '{}' must be positive",
                    ore_id
                ));
            }
        }
        Ok(())
    }

    /// Ore IDs and buyback prices sorted from cheapest to rarest/most expensive.
    pub fn ordered_ores(&self) -> Vec<(&str, i32)> {
        let mut ores: Vec<(&str, i32)> = self
            .ore_prices
            .iter()
            .map(|(k, &v)| (k.as_str(), v))
            .collect();
        ores.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(b.0)));
        ores
    }

    /// Builds a live `MineStock` initialized with the configured gear quantities.
    pub fn mine_stock(&self) -> MineStock {
        MineStock::new(self.clone())
    }
}

/// Runtime stock and buy/sell state for the mine entrance ore shop.
#[derive(Clone, Debug, PartialEq)]
pub struct MineStock {
    config: MineShopConfig,
    quantities: BTreeMap<String, u32>,
}

impl MineStock {
    /// Creates a fresh shop shelf from `config`.
    pub fn new(config: MineShopConfig) -> Self {
        let quantities = config
            .stock
            .iter()
            .map(|g| (g.id.clone(), g.qty))
            .collect();
        Self { config, quantities }
    }

    pub fn config(&self) -> &MineShopConfig {
        &self.config
    }

    /// Remaining stock count of a buyable gear item.
    pub fn qty(&self, id: &str) -> u32 {
        self.quantities.get(id).copied().unwrap_or(0)
    }

    /// Unit price to buy a gear item from the shop.
    pub fn buy_price(&self, id: &str) -> Option<i32> {
        self.config
            .stock
            .iter()
            .find(|g| g.id == id)
            .map(|g| g.price)
    }

    /// Unit price the shop pays for one unit of `id` ore.
    pub fn ore_price(&self, id: &str) -> Option<i32> {
        self.config.ore_prices.get(id).copied()
    }

    /// Why one unit of gear `id` cannot be bought right now, or `None` when purchase is possible.
    pub fn buy_blocker(
        &self,
        wallet: &Wallet,
        bag: &Inventory,
        id: &str,
        items: &ItemRegistry,
    ) -> Option<BuyBlocker> {
        if self.qty(id) == 0 {
            return Some(BuyBlocker::SoldOut);
        }
        let Some(price) = self.buy_price(id) else {
            return Some(BuyBlocker::SoldOut);
        };
        let Some(def) = items.get(id) else {
            return Some(BuyBlocker::SoldOut);
        };
        if wallet.dollars() < price {
            return Some(BuyBlocker::NotEnoughDollars);
        }
        if bag.can_add_with(id, 1, items) {
            return None;
        }
        if bag.total_weight_with(items) + def.weight > bag.max_weight() {
            Some(BuyBlocker::TooHeavy)
        } else {
            Some(BuyBlocker::BagIsFull)
        }
    }

    /// Buys up to `amount` units of gear `id`, clamped by stock, wallet, and bag capacity.
    /// Returns how many units were bought.
    pub fn buy(
        &mut self,
        wallet: &mut Wallet,
        bag: &mut Inventory,
        id: &str,
        amount: u32,
        items: &ItemRegistry,
    ) -> u32 {
        let Some(price) = self.buy_price(id) else {
            return 0;
        };
        if price <= 0 || !items.contains(id) {
            return 0;
        }
        let affordable = (wallet.dollars().max(0) as u32) / (price as u32);
        let mut n = amount.min(self.qty(id)).min(affordable);
        while n > 0 && !bag.can_add_with(id, n, items) {
            n -= 1;
        }
        if n == 0 {
            return 0;
        }
        let total_cost = (price as u32 * n) as i32;
        if !wallet.try_spend(total_cost) {
            return 0;
        }
        bag.add_with_registry(id, n, items);
        if let Some(q) = self.quantities.get_mut(id) {
            *q = q.saturating_sub(n);
        }
        n
    }

    /// Sells up to `amount` units of ore `id` from `bag`, paying `ore_price * sold` into `wallet`.
    /// Returns `(units_sold, dollars_earned)`.
    pub fn sell_ore(
        &mut self,
        wallet: &mut Wallet,
        bag: &mut Inventory,
        id: &str,
        amount: u32,
    ) -> (u32, i32) {
        let Some(price) = self.ore_price(id) else {
            return (0, 0);
        };
        if price <= 0 || amount == 0 {
            return (0, 0);
        }
        let n = amount.min(bag.count(id));
        if n == 0 || !bag.remove(id, n) {
            return (0, 0);
        }
        let earned = price.saturating_mul(n as i32);
        wallet.add(earned);
        (n, earned)
    }

    /// Sells every ore stack in `bag` at once. Leaves non-ore items untouched.
    /// Returns `(total_units_sold, total_dollars_earned)`.
    pub fn sell_all_ores(&mut self, wallet: &mut Wallet, bag: &mut Inventory) -> (u32, i32) {
        let mut total_units = 0u32;
        let mut total_earned = 0i32;
        let ids: Vec<String> = self.config.ore_prices.keys().cloned().collect();
        for id in ids {
            let have = bag.count(&id);
            if have > 0 {
                let (sold, earned) = self.sell_ore(wallet, bag, &id, have);
                total_units = total_units.saturating_add(sold);
                total_earned = total_earned.saturating_add(earned);
            }
        }
        (total_units, total_earned)
    }

    /// Total dollar value of all ores currently carried in `bag`.
    pub fn bag_ores_value(&self, bag: &Inventory) -> (u32, i32) {
        let mut units = 0u32;
        let mut value = 0i32;
        for (id, &price) in &self.config.ore_prices {
            let count = bag.count(id);
            if count > 0 {
                units = units.saturating_add(count);
                value = value.saturating_add(price.saturating_mul(count as i32));
            }
        }
        (units, value)
    }

    /// Serializes remaining gear quantities for save files.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::json!({ "quantities": self.quantities })
    }

    /// Restores saved gear quantities (clamped to valid entries in config).
    pub fn from_save(&mut self, val: &serde_json::Value) {
        let Some(map) = val.get("quantities").and_then(|v| v.as_object()) else {
            return;
        };
        for (id, qty) in &mut self.quantities {
            if let Some(saved) = map.get(id).and_then(|v| v.as_u64()) {
                *qty = saved as u32;
            }
        }
    }
}
