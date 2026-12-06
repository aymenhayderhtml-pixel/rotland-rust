use std::sync::Arc;

use game::economy::*;
use game::items::{Inventory, ItemRegistry};

const ITEM: &str = "canned_beans";

struct Shop {
    items: ItemRegistry,
    reg: Arc<ItemRegistry>,
    config: EconomyConfigData,
}

fn shop() -> Shop {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let reg = Arc::new(items.clone());
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    Shop { items, reg, config }
}

fn bag_with(shop: &Shop, id: &str, count: u32) -> Inventory {
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, shop.reg.clone());
    bag.add_with_registry(id, count, &shop.items);
    bag
}

#[test]
fn r94_buying_out_stock_raises_price() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    let base = buy_price(def, s.config.buy_rate);
    assert_eq!(buy_price_now(&stock, def, s.config.buy_rate), base);

    let mut wallet = Wallet::new(1000);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, s.reg.clone());
    let bought = buy(&mut wallet, &mut bag, &mut stock, ITEM, 6, s.config.buy_rate, &s.items);
    assert_eq!(bought, 6);
    assert_eq!(stock.qty(ITEM), 0);
    let empty_price = buy_price_now(&stock, def, s.config.buy_rate);
    assert!(empty_price as f32 >= base as f32 * 1.5, "base {base}, empty {empty_price}");
}

#[test]
fn r94_price_shown_equals_price_charged() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    let mut wallet = Wallet::new(100);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, s.reg.clone());

    let shown = buy_price_now(&stock, def, s.config.buy_rate);
    let before = wallet.dollars();
    let bought = buy(&mut wallet, &mut bag, &mut stock, ITEM, 1, s.config.buy_rate, &s.items);
    assert_eq!(bought, 1);
    assert_eq!(before - wallet.dollars(), shown);
}

#[test]
fn r94_selling_adds_stock_up_to_cap() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    let base_qty = stock.base_qty(ITEM);
    let cap = (base_qty as f32 * SupplyDemand::default().sell_cap_factor).floor() as u32;
    let mut wallet = Wallet::new(0);
    let mut bag = bag_with(&s, ITEM, 5);

    let shown = sell_price_now(&stock, def, s.config.sell_rate);
    let sold = sell_to_trader(&mut wallet, &mut bag, &mut stock, ITEM, 5, s.config.sell_rate, &s.items);
    assert_eq!(sold, 5);
    assert_eq!(stock.qty(ITEM), cap);
    assert_eq!(wallet.dollars(), 5 * shown);
    assert!(shown <= sell_price(def, s.config.sell_rate));
}

#[test]
fn r94_sell_price_falls_when_overstocked() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    let mut wallet = Wallet::new(0);
    let mut bag = bag_with(&s, ITEM, 5);
    sell_to_trader(&mut wallet, &mut bag, &mut stock, ITEM, 5, s.config.sell_rate, &s.items);

    let base_sell = sell_price(def, s.config.sell_rate);
    let now = sell_price_now(&stock, def, s.config.sell_rate);
    assert!(now < base_sell, "base {base_sell}, overstocked {now}");
    assert!(now >= 1);
}

#[test]
fn r94_buy_then_sell_money_conserved() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    let mut wallet = Wallet::new(100);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, s.reg.clone());

    let buy_price_each = buy_price_now(&stock, def, s.config.buy_rate);
    let bought = buy(&mut wallet, &mut bag, &mut stock, ITEM, 2, s.config.buy_rate, &s.items);
    assert_eq!(bought, 2);
    assert!(wallet.dollars() >= 0);

    let sell_each = sell_price_now(&stock, def, s.config.sell_rate);
    let sold = sell_to_trader(&mut wallet, &mut bag, &mut stock, ITEM, 2, s.config.sell_rate, &s.items);
    assert_eq!(sold, 2);
    assert_eq!(wallet.dollars(), 100 - 2 * buy_price_each + 2 * sell_each);
    assert!(wallet.dollars() >= 0);
}

#[test]
fn r94_old_save_prices_start_at_base() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let save = serde_json::json!({
        "qty": s.config.stock.iter().map(|e| (e.id.clone(), serde_json::Value::from(e.qty))).collect::<serde_json::Map<_, _>>(),
        "restockDay": 2
    });
    let stock = TraderStock::from_save_value(&save, &s.config);
    assert_eq!(buy_price_now(&stock, def, s.config.buy_rate), buy_price(def, s.config.buy_rate));
    assert_eq!(sell_price_now(&stock, def, s.config.sell_rate), sell_price(def, s.config.sell_rate));
}

#[test]
fn r94_supply_disabled_means_old_prices() {
    let s = shop();
    let def = s.items.get(ITEM).expect("canned_beans exists");
    let mut stock = TraderStock::new(&s.config);
    stock.set_supply_demand(&SupplyDemand {
        enabled: false,
        ..SupplyDemand::default()
    });
    let mut wallet = Wallet::new(1000);
    let mut bag = bag_with(&s, ITEM, 5);
    let mut buy_bag = Inventory::with_capacity_and_registry(24, 40.0, s.reg.clone());

    buy(&mut wallet, &mut buy_bag, &mut stock, ITEM, 6, s.config.buy_rate, &s.items);
    assert_eq!(buy_price_now(&stock, def, s.config.buy_rate), buy_price(def, s.config.buy_rate));

    sell_to_trader(&mut wallet, &mut bag, &mut stock, ITEM, 5, s.config.sell_rate, &s.items);
    assert_eq!(sell_price_now(&stock, def, s.config.sell_rate), sell_price(def, s.config.sell_rate));
    assert_eq!(stock.qty(ITEM), 0, "disabled model keeps sold units off the shelf");
}
