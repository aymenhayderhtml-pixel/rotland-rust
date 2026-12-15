//! Horse care rules (R52-06): feeding, the saddle, the whistle cooldown, names and buying a horse.
//! Pure logic, no window. Numbers come from `data/horse_care.json`.

use std::collections::BTreeMap;

use game_camp::economy::Wallet;
use game_core::items::Inventory;
use serde::{Deserialize, Serialize};

/// Fed value of a new horse. Also the default of a save record without a `fed` field.
// data: horse_care.json fedStart
pub const FED_START: f32 = 70.0;

/// The bag item that saddles a horse (`data/items.json` `saddle`).
pub const SADDLE_ITEM: &str = "saddle";

/// What one food item does for the horse (`data/horse_care.json` `feedRestore`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FoodEffect {
    /// Fed gained when the horse eats one item.
    pub restore: f32,
    /// Words for the toast, like "an apple".
    pub says: String,
}

/// Horse care numbers (`data/horse_care.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CareConfig {
    pub names: Vec<String>,
    pub horse_price: i32,
    pub saddle_price: i32,
    pub fed_start: f32,
    pub fed_fall_per_sec: f32,
    pub gallop_fed_drain_per_sec: f32,
    pub hungry_below: f32,
    pub feed_max: f32,
    /// Food item id to its effect. Sorted by id, so the horse eats the same food first every time.
    pub feed_restore: BTreeMap<String, FoodEffect>,
    pub whistle_cooldown_sec: f32,
    pub saddle_seconds: f32,
    /// Slots in the saddlebags (`data/horse_care.json` `saddlebagSlots`).
    pub saddlebag_slots: usize,
    /// Weight the saddlebags hold (`data/horse_care.json` `saddlebagMaxWeight`).
    pub saddlebag_max_weight: f32,
}

impl Default for CareConfig {
    fn default() -> Self {
        let food = |restore: f32, says: &str| FoodEffect {
            restore,
            says: says.to_string(),
        };
        Self {
            names: ["Bramble", "Hollow", "Ash", "Juniper", "Copper", "Nell", "Rook", "Sorrel"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            // data: horse_care.json horsePrice
            horse_price: 250,
            // data: horse_care.json saddlePrice
            saddle_price: 40,
            // data: horse_care.json fedStart
            fed_start: 70.0,
            // data: horse_care.json fedFallPerSec
            fed_fall_per_sec: 0.0333333,
            // data: horse_care.json gallopFedDrainPerSec
            gallop_fed_drain_per_sec: 0.5,
            // data: horse_care.json hungryBelow
            hungry_below: 30.0,
            // data: horse_care.json feedMax
            feed_max: 100.0,
            feed_restore: BTreeMap::from([
                // data: horse_care.json feedRestore.apple
                ("apple".to_string(), food(25.0, "an apple")),
                // data: horse_care.json feedRestore.carrot
                ("carrot".to_string(), food(25.0, "a carrot")),
                // data: horse_care.json feedRestore.wheat
                ("wheat".to_string(), food(15.0, "some wheat")),
            ]),
            // data: horse_care.json whistleCooldownSec
            whistle_cooldown_sec: 8.0,
            // data: horse_care.json saddleSeconds
            saddle_seconds: 1.0,
            // data: horse_care.json saddlebagSlots
            saddlebag_slots: 6,
            // data: horse_care.json saddlebagMaxWeight
            saddlebag_max_weight: 30.0,
        }
    }
}

impl CareConfig {
    /// Parses `horse_care.json` text and checks it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/horse_care.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_care.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Checks that the values are in a playable range.
    pub fn validate(&self) -> Result<(), String> {
        let food_ok = self
            .feed_restore
            .values()
            .all(|f| f.restore >= 0.0 && !f.says.is_empty());
        let valid = !self.names.is_empty()
            && self.names.iter().all(|n| !n.trim().is_empty())
            && self.horse_price >= 0
            && self.saddle_price >= 0
            && (0.0..=100.0).contains(&self.fed_start)
            && self.fed_fall_per_sec >= 0.0
            && self.gallop_fed_drain_per_sec >= 0.0
            && self.feed_max > 0.0
            && food_ok
            && self.whistle_cooldown_sec >= 0.0
            && self.saddle_seconds >= 0.0
            && (1..=20).contains(&self.saddlebag_slots)
            && self.saddlebag_max_weight > 0.0;
        if valid {
            Ok(())
        } else {
            Err("horse_care.json has a value out of range".to_string())
        }
    }
}

/// The owned horse's care state: how fed it is, whether it has a saddle or barding on, and its name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HorseCare {
    pub fed: f32,
    pub saddled: bool,
    /// Horse armor fitted (V10 V7): cuts the damage the horse takes.
    pub barded: bool,
    pub name: String,
}

impl Default for HorseCare {
    fn default() -> Self {
        Self {
            fed: FED_START,
            saddled: false,
            barded: false,
            name: String::new(),
        }
    }
}

/// Fed falls while time passes, and faster while galloping. Clamped to 0..feed_max.
pub fn tick_fed(care: &mut HorseCare, dt: f32, galloping: bool, cfg: &CareConfig) {
    let mut drop = cfg.fed_fall_per_sec * dt;
    if galloping {
        drop += cfg.gallop_fed_drain_per_sec * dt;
    }
    care.fed = (care.fed - drop).clamp(0.0, cfg.feed_max);
}

/// True when the horse is hungry (no gallop).
pub fn is_hungry(care: &HorseCare, cfg: &CareConfig) -> bool {
    care.fed < cfg.hungry_below
}

/// Feeds the horse one food item from the bag (the first food in id order that the bag holds).
pub fn try_feed(
    care: &mut HorseCare,
    bag: &mut Inventory,
    cfg: &CareConfig,
) -> Result<String, &'static str> {
    let Some((id, effect)) = cfg
        .feed_restore
        .iter()
        .find(|(id, _)| bag.has(id, 1))
        .map(|(id, effect)| (id.clone(), effect.clone()))
    else {
        return Err("You have no food");
    };
    if care.fed >= cfg.feed_max {
        return Err("The horse is full");
    }
    bag.remove(&id, 1);
    care.fed = (care.fed + effect.restore).min(cfg.feed_max);
    Ok(format!("The horse eats {} (fed {:.0})", effect.says, care.fed))
}

/// Puts a saddle on the horse, using one saddle item from the bag.
pub fn try_saddle(care: &mut HorseCare, bag: &mut Inventory) -> Result<String, &'static str> {
    if care.saddled {
        return Err("Already saddled");
    }
    if !bag.has(SADDLE_ITEM, 1) {
        return Err("You need a saddle");
    }
    bag.remove(SADDLE_ITEM, 1);
    care.saddled = true;
    Ok("You saddle the horse".to_string())
}

/// Fits horse barding from the bag (V10 V7): one `item` gives the horse armor for good.
pub fn try_barding(care: &mut HorseCare, bag: &mut Inventory, item: &str) -> Result<(), &'static str> {
    if care.barded {
        return Err("Already barded");
    }
    if !bag.has(item, 1) {
        return Err("You need horse barding");
    }
    bag.remove(item, 1);
    care.barded = true;
    Ok(())
}

/// The whistle is ready when its cooldown has run out.
pub fn whistle_ready(cooldown_s: f32) -> bool {
    cooldown_s <= 0.0
}

/// A name from the list, the same for the same seed. Seeds 0..8 give 8 different names.
pub fn pick_name(seed: u64, cfg: &CareConfig) -> String {
    if cfg.names.is_empty() {
        return String::new();
    }
    let index = (seed % cfg.names.len() as u64) as usize;
    cfg.names[index].clone()
}

/// Buys a horse with dollars from the wallet. Only one horse at a time.
pub fn buy_horse(wallet: &mut Wallet, has_horse: bool, cfg: &CareConfig) -> Result<(), String> {
    if has_horse {
        return Err("You already have a horse.".to_string());
    }
    let price = cfg.horse_price;
    if wallet.dollars() < price {
        return Err(format!("A horse costs ${price}. You have ${}.", wallet.dollars()));
    }
    if !wallet.try_spend(price) {
        return Err("Not enough dollars.".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barding_needs_the_item_and_fits_once() {
        let mut care = HorseCare::default();
        let mut bag = Inventory::with_capacity(4, 10.0);
        assert!(try_barding(&mut care, &mut bag, "horse_barding").is_err());
        bag.add("horse_barding", 1);
        assert!(try_barding(&mut care, &mut bag, "horse_barding").is_ok());
        assert!(care.barded);
        assert_eq!(bag.count("horse_barding"), 0);
        assert!(try_barding(&mut care, &mut bag, "horse_barding").is_err());
    }
}
