//! One penned animal: health, stored feed, product progress. Pure rules, days as time.

use serde::{Deserialize, Serialize};

use super::config::SpeciesSpec;
use super::rng::LivestockRng;

/// What one day of pen life made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PenOutput {
    /// Finished products (eggs, milk) to drop in the pen.
    pub products: u32,
    /// True when a newborn of this species appears.
    pub newborn: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PennedAnimal {
    pub species: String,
    pub hp: f32,
    /// Days of feed in stock. Zero or less means the animal is thin and starving.
    pub stock_days: f32,
    /// Product progress toward the next item (0..1 per product).
    pub product_progress: f32,
}

impl PennedAnimal {
    /// A new animal at full health with no feed.
    pub fn new(spec: &SpeciesSpec) -> Self {
        Self {
            species: spec.id.clone(),
            hp: spec.max_hp,
            stock_days: 0.0,
            product_progress: 0.0,
        }
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0.0
    }

    pub fn is_thin(&self) -> bool {
        self.is_alive() && self.stock_days <= 0.0
    }

    /// Adds feed from one item. Returns false when the item is not feed for this species
    /// or the animal is dead.
    pub fn feed(&mut self, spec: &SpeciesSpec, item_id: &str) -> bool {
        if !self.is_alive() || !spec.feed_items.iter().any(|i| i == item_id) {
            return false;
        }
        self.stock_days += spec.feed_days_per_item.max(0.0);
        true
    }

    /// Runs `dt_days` of pen life. Fed time makes products and may breed; unfed time costs health.
    /// Bad or non-finite `dt_days` does nothing.
    pub fn advance(&mut self, spec: &SpeciesSpec, dt_days: f32, rng: &mut LivestockRng) -> PenOutput {
        let mut out = PenOutput::default();
        if !self.is_alive() || !dt_days.is_finite() || dt_days <= 0.0 {
            return out;
        }
        let fed = dt_days.min(self.stock_days.max(0.0));
        let starving = dt_days - fed;
        self.stock_days -= fed;
        self.hp = (self.hp - starving * spec.starve_hp_per_day.max(0.0)).max(0.0);
        if !self.is_alive() || fed <= 0.0 {
            return out;
        }
        if spec.product.is_some() {
            self.product_progress += spec.product_per_day.max(0.0) * fed;
            let done = self.product_progress.floor();
            self.product_progress -= done;
            out.products = (done as u32).saturating_mul(spec.product_amount);
        }
        let breed = 1.0 - (1.0 - spec.breed_chance_per_day.clamp(0.0, 1.0)).powf(fed);
        out.newborn = rng.next_unit() < breed;
        out
    }
}
