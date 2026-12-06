use game::economy::*;

fn load_config() -> EconomyConfigData {
    EconomyConfigData::from_repo().expect("data/economy.json loads")
}

fn economy_json_text() -> String {
    let path = paths::repo_path("data/economy.json");
    std::fs::read_to_string(path).expect("read data/economy.json")
}

#[test]
fn r94_economy_json_has_supply_section() {
    let config = load_config();
    assert!(config.supply_demand.validate());
    assert!(config.validate(None).is_ok());
    assert_eq!(config.supply_demand, SupplyDemand::default());
    assert!(config.supply_demand.enabled);
    assert!((config.supply_demand.min_mult - 0.5).abs() < 1e-6);
    assert!((config.supply_demand.max_mult - 2.0).abs() < 1e-6);
    assert!((config.supply_demand.sensitivity - 1.0).abs() < 1e-6);
    assert!((config.supply_demand.sell_cap_factor - 1.5).abs() < 1e-6);
}

#[test]
fn r94_old_economy_json_without_supply_still_loads() {
    let mut value: serde_json::Value =
        serde_json::from_str(&economy_json_text()).expect("economy.json is JSON");
    let object = value.as_object_mut().expect("economy.json is an object");
    assert!(object.remove("supplyDemand").is_some(), "supplyDemand key present");
    let text = serde_json::to_string(&value).expect("re-serialize");

    let config = EconomyConfigData::from_json(&text).expect("old format loads");
    assert_eq!(config.supply_demand, SupplyDemand::default());
    assert!(!config.stock.is_empty());
}

#[test]
fn r94_old_trader_save_still_loads() {
    let config = load_config();
    let mut qty_map = serde_json::Map::new();
    for entry in &config.stock {
        let saved = entry.qty.saturating_sub(1);
        qty_map.insert(entry.id.clone(), serde_json::Value::from(saved));
    }
    let save = serde_json::json!({
        "qty": serde_json::Value::Object(qty_map),
        "restockDay": 3
    });

    let trader = TraderStock::from_save_value(&save, &config);
    for entry in &config.stock {
        assert_eq!(trader.qty(&entry.id), entry.qty.saturating_sub(1), "qty of {}", entry.id);
        assert_eq!(trader.base_qty(&entry.id), entry.qty, "base of {}", entry.id);
    }
    assert_eq!(trader.last_restock_day(), 3);
    assert_eq!(trader.supply_demand(), &SupplyDemand::default());
}

#[test]
fn r94_trader_set_supply_demand_is_not_saved() {
    let config = load_config();
    let mut trader = TraderStock::new(&config);
    let changed = SupplyDemand {
        enabled: false,
        min_mult: 0.25,
        ..SupplyDemand::default()
    };
    trader.set_supply_demand(&changed);
    assert_eq!(trader.supply_demand(), &changed);

    let saved = trader.to_save();
    let object = saved.as_object().expect("save is an object");
    let mut keys: Vec<&str> = object.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(keys, vec!["qty", "restockDay"]);

    let reloaded = TraderStock::from_save_value(&saved, &config);
    assert_eq!(reloaded.supply_demand(), &SupplyDemand::default());
}

#[test]
fn r94_base_qty_matches_config_stock() {
    let config = load_config();
    let trader = TraderStock::new(&config);
    for entry in &config.stock {
        assert_eq!(trader.base_qty(&entry.id), entry.qty, "base of {}", entry.id);
    }
    assert_eq!(trader.base_qty("no_such_item_r94"), 0);
}
