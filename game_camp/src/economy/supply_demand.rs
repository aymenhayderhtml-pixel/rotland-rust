use serde::{Deserialize, Serialize};

/// Supply and demand price model. Pure: stock counts and config in, numbers out.
/// Empty shelf raises the price, overstock lowers it. Numbers come from
/// `data/economy.json` `supplyDemand` (same values as the defaults below).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SupplyDemand {
    pub enabled: bool,
    pub min_mult: f32,
    pub max_mult: f32,
    pub sensitivity: f32,
    pub sell_cap_factor: f32,
}

impl Default for SupplyDemand {
    fn default() -> Self {
        Self {
            enabled: true,                // new: DECISIONS 2026-12-06 (Claude default, owner may change)
            min_mult: 0.5,                // new: DECISIONS 2026-12-06 (cheapest price is half the base)
            max_mult: 2.0,                // new: DECISIONS 2026-12-06 (dearest price is double)
            sensitivity: 1.0,             // new: DECISIONS 2026-12-06 (empty shelf = x2.0, full = x1.0)
            sell_cap_factor: 1.5,         // new: DECISIONS 2026-12-06 (a sale refills up to 1.5 x base)
        }
    }
}

impl SupplyDemand {
    /// True when every number is finite and inside its allowed range.
    pub fn validate(&self) -> bool {
        self.min_mult.is_finite()
            && self.max_mult.is_finite()
            && self.sensitivity.is_finite()
            && self.sell_cap_factor.is_finite()
            && self.min_mult > 0.0
            && self.max_mult >= self.min_mult
            && self.sensitivity >= 0.0
            && self.sell_cap_factor >= 1.0
    }
}

/// Price multiplier for a shelf holding `stock` of an item whose base count is `base`.
/// Always inside `[min_mult, max_mult]`. Returns 1.0 when disabled or base is 0.
pub fn price_multiplier(stock: u32, base: u32, cfg: &SupplyDemand) -> f32 {
    if !cfg.enabled || base == 0 {
        return 1.0;
    }
    let ratio = stock as f32 / base as f32;
    let mult = 1.0 + cfg.sensitivity * (1.0 - ratio);
    mult.clamp(cfg.min_mult, cfg.max_mult)
}

/// Applies a multiplier to a base price. 0 stays 0 (never sold). Otherwise floor, at least 1.
/// A non-finite multiplier counts as 1.0.
pub fn adjusted_price(base_price: i32, mult: f32) -> i32 {
    if base_price <= 0 {
        return 0;
    }
    let m = if mult.is_finite() { mult } else { 1.0 };
    let scaled = (base_price as f32 * m).floor() as i32;
    scaled.max(1)
}

/// Stock after the player sells `sold` units to the trader. Capped at `floor(base * sell_cap_factor)`.
/// Unchanged when disabled or base is 0.
pub fn stock_after_sale(stock: u32, base: u32, sold: u32, cfg: &SupplyDemand) -> u32 {
    if !cfg.enabled || base == 0 {
        return stock;
    }
    let cap = (base as f32 * cfg.sell_cap_factor).floor() as u32;
    stock.saturating_add(sold).min(cap.max(stock))
}
