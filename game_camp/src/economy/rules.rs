use crate::economy::supply_demand::adjusted_price;
use crate::economy::trader::TraderStock;
use crate::economy::wallet::Wallet;
use game_core::items::{Inventory, ItemDef, ItemRegistry};

/// Why one unit cannot be bought right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuyBlocker {
    SoldOut,
    /// The trader's town was overrun (R95).
    Closed,
    /// The trader's faction refuses to trade (V10 N1: rep too low).
    Refused,
    NotEnoughDollars,
    TooHeavy,
    BagIsFull,
}

impl BuyBlocker {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SoldOut => "Sold out",
            Self::Closed => "Overrun",
            Self::Refused => "Refuses to trade",
            Self::NotEnoughDollars => "Not enough dollars",
            Self::TooHeavy => "Too heavy",
            Self::BagIsFull => "Bag is full",
        }
    }
}

impl std::fmt::Display for BuyBlocker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Hook for returning rounds when selling weapons.
pub trait WeaponUnloader {
    fn return_rounds(&mut self, bag: &mut Inventory, def: &ItemDef);
}

struct NoUnloader;

impl WeaponUnloader for NoUnloader {
    fn return_rounds(&mut self, _bag: &mut Inventory, _def: &ItemDef) {}
}

fn scaled_value(value: u32, rate: f32) -> i32 {
    ((value as f32 * rate).floor() as i32).max(1)
}

fn scaled_price(def: &ItemDef, rate: f32) -> i32 {
    scaled_value(def.value, rate)
}

/// What one unit costs the player. At least $1.
/// // Godot: TradeRules.cs BuyPrice
pub fn buy_price(def: &ItemDef, buy_rate: f32) -> i32 {
    scaled_price(def, buy_rate)
}

/// What the trader pays for one unit. At least $1, or 0 when the trader never buys it
/// (sell_value 0 in items.json, e.g. river water).
/// // Godot: TradeRules.cs SellPrice
pub fn sell_price(def: &ItemDef, sell_rate: f32) -> i32 {
    match def.sell_value {
        Some(0) => 0, // data: items.json sellValue 0 = never sold
        Some(value) => scaled_value(value, sell_rate),
        None => scaled_price(def, sell_rate),
    }
}

/// What the player pays for one unit from this shelf: base price x supply and demand multiplier.
/// A closed trader (its town was overrun, R95) sells at no price, so buy and sell refuse.
pub fn buy_price_now(stock: &TraderStock, def: &ItemDef, buy_rate: f32) -> i32 {
    if stock.is_closed() {
        return 0;
    }
    adjusted_price(buy_price(def, buy_rate), stock.price_multiplier_for(&def.id))
}

/// What the trader pays for one unit now: base sell price x multiplier. 0 stays 0.
pub fn sell_price_now(stock: &TraderStock, def: &ItemDef, sell_rate: f32) -> i32 {
    if stock.is_closed() {
        return 0;
    }
    adjusted_price(sell_price(def, sell_rate), stock.price_multiplier_for(&def.id))
}

/// Why one unit cannot be bought right now, or None when it can.
/// // Godot: TradeRules.cs BuyBlocker
pub fn buy_blocker(
    wallet: &Wallet,
    bag: &Inventory,
    stock: &TraderStock,
    id: &str,
    buy_rate: f32,
    registry: &ItemRegistry,
) -> Option<BuyBlocker> {
    if stock.is_closed() {
        return Some(BuyBlocker::Closed);
    }
    if stock.faction_refuses() {
        return Some(BuyBlocker::Refused);
    }
    if stock.qty(id) == 0 {
        return Some(BuyBlocker::SoldOut);
    }
    let Some(def) = registry.get(id) else {
        return Some(BuyBlocker::SoldOut);
    };
    if wallet.dollars() < buy_price_now(stock, def, buy_rate) {
        return Some(BuyBlocker::NotEnoughDollars);
    }
    if bag.can_add_with(id, 1, registry) {
        return None;
    }
    if bag.total_weight_with(registry) + def.weight > bag.max_weight() {
        Some(BuyBlocker::TooHeavy)
    } else {
        Some(BuyBlocker::BagIsFull)
    }
}

/// Buys up to amount units, as many as the stock, the wallet and the bag allow.
/// Returns how many were bought.
/// // Godot: TradeRules.cs Buy
pub fn buy(
    wallet: &mut Wallet,
    bag: &mut Inventory,
    stock: &mut TraderStock,
    id: &str,
    amount: u32,
    buy_rate: f32,
    registry: &ItemRegistry,
) -> u32 {
    let Some(def) = registry.get(id) else {
        return 0;
    };
    if stock.faction_refuses() {
        return 0;
    }
    let price = buy_price_now(stock, def, buy_rate);
    if price <= 0 {
        return 0;
    }

    let affordable = (wallet.dollars().max(0) as u32) / (price as u32);
    let mut n = amount.min(stock.qty(id)).min(affordable);

    while n > 0 && !bag.can_add_with(id, n, registry) {
        n -= 1;
    }
    if n == 0 {
        return 0;
    }

    let total_cost = (price as u32 * n) as i32;
    if !wallet.try_spend(total_cost) {
        return 0;
    }
    bag.add_with_registry(id, n, registry);
    stock.take(id, n);
    n
}

/// Sells up to amount units from the bag. Sold items do not join trader stock.
/// Returns how many were sold.
/// // Godot: TradeRules.cs Sell
pub fn sell(
    wallet: &mut Wallet,
    bag: &mut Inventory,
    id: &str,
    amount: u32,
    sell_rate: f32,
    registry: &ItemRegistry,
) -> u32 {
    sell_with_unloader(wallet, bag, id, amount, sell_rate, registry, &mut NoUnloader)
}

/// Sells with weapon unloader hook to return loaded rounds when selling a gun.
/// // Godot: TradeRules.cs Sell
pub fn sell_with_unloader(
    wallet: &mut Wallet,
    bag: &mut Inventory,
    id: &str,
    amount: u32,
    sell_rate: f32,
    registry: &ItemRegistry,
    unloader: &mut impl WeaponUnloader,
) -> u32 {
    let Some(def) = registry.get(id) else {
        return 0;
    };
    let price = sell_price(def, sell_rate);
    sell_units(wallet, bag, id, amount, def, price, unloader)
}

/// Sells to the trader at the shelf price. The sold units go back on the shelf (up to the cap),
/// so selling into an empty shelf lowers the next sell price. Returns how many were sold.
pub fn sell_to_trader(
    wallet: &mut Wallet,
    bag: &mut Inventory,
    stock: &mut TraderStock,
    id: &str,
    amount: u32,
    sell_rate: f32,
    registry: &ItemRegistry,
) -> u32 {
    let Some(def) = registry.get(id) else {
        return 0;
    };
    if stock.faction_refuses() {
        return 0;
    }
    let price = sell_price_now(stock, def, sell_rate);
    let n = sell_units(wallet, bag, id, amount, def, price, &mut NoUnloader);
    stock.receive(id, n);
    n
}

/// Removes up to amount units from the bag and pays `price` for each. Returns how many.
fn sell_units(
    wallet: &mut Wallet,
    bag: &mut Inventory,
    id: &str,
    amount: u32,
    def: &ItemDef,
    price: i32,
    unloader: &mut impl WeaponUnloader,
) -> u32 {
    let n = amount.min(bag.count(id));
    if n == 0 || price == 0 {
        return 0;
    }
    for _ in 0..n {
        bag.remove(id, 1);
        if def.is_weapon() {
            unloader.return_rounds(bag, def);
        }
        wallet.add(price);
    }
    n
}
