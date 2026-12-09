//! Mine entrance ore shop tests (MINE-6): config, rarity prices, sell all, money & stack counts.

use std::sync::Arc;

use game::economy::{BuyBlocker, MineShopConfig, Wallet};
use game::items::{Inventory, ItemRegistry};
use world::mine::MineConfig;

#[test]
fn mine_shop_config_loads_and_validates() {
    let items = ItemRegistry::from_repo().expect("data/items.json");
    let cfg = MineShopConfig::from_repo().expect("data/mine.json shop");
    cfg.validate(&items).expect("mine shop config must validate against items.json");
    assert_eq!(cfg.map_label, "Mine Shop");
    assert!(cfg.stock.iter().any(|g| g.id == "pickaxe"));
    assert!(cfg.stock.iter().any(|g| g.id == "flashlight"));
    assert_eq!(cfg.ore_prices.len(), 7);
}

#[test]
fn mine_shop_ore_prices_scale_with_rarity() {
    let cfg = MineShopConfig::from_repo().expect("data/mine.json shop");
    let ordered = cfg.ordered_ores();
    let ids: Vec<&str> = ordered.iter().map(|(id, _)| *id).collect();
    assert_eq!(
        ids,
        vec![
            "coal",
            "copper_ore",
            "iron_ore",
            "quartz",
            "silver_ore",
            "gold_ore",
            "raw_gem",
        ]
    );
    for pair in ordered.windows(2) {
        assert!(
            pair[0].1 < pair[1].1,
            "expected {} (${}) < {} (${})",
            pair[0].0,
            pair[0].1,
            pair[1].0,
            pair[1].1
        );
    }
}

#[test]
fn mine_shop_sell_one_and_sell_all_across_multiple_stacks() {
    let items = Arc::new(ItemRegistry::from_repo().expect("data/items.json"));
    let cfg = MineShopConfig::from_repo().expect("data/mine.json shop");
    let mut stock = cfg.mine_stock();
    let mut wallet = Wallet::new(0);
    let mut bag = Inventory::with_capacity_and_registry(20, 200.0, items);

    // 25 coal spans two stacks (maxStack 20 + 5), plus gold, raw gem, and non-ore items.
    assert_eq!(bag.add("coal", 25), 0);
    assert_eq!(bag.add("gold_ore", 2), 0);
    assert_eq!(bag.add("raw_gem", 1), 0);
    assert_eq!(bag.add("wood", 5), 0);
    assert_eq!(bag.add("pickaxe", 1), 0);

    let coal_price = stock.ore_price("coal").unwrap();
    let gold_price = stock.ore_price("gold_ore").unwrap();
    let gem_price = stock.ore_price("raw_gem").unwrap();

    let (sold_one, earned_one) = stock.sell_ore(&mut wallet, &mut bag, "coal", 1);
    assert_eq!(sold_one, 1);
    assert_eq!(earned_one, coal_price);
    assert_eq!(bag.count("coal"), 24);
    assert_eq!(wallet.dollars(), coal_price);

    let (units_val, expected_rest) = stock.bag_ores_value(&bag);
    assert_eq!(units_val, 24 + 2 + 1);
    assert_eq!(expected_rest, 24 * coal_price + 2 * gold_price + gem_price);

    let (sold_all, earned_all) = stock.sell_all_ores(&mut wallet, &mut bag);
    assert_eq!(sold_all, 27);
    assert_eq!(earned_all, expected_rest);
    assert_eq!(wallet.dollars(), coal_price + expected_rest);

    assert_eq!(bag.count("coal"), 0);
    assert_eq!(bag.count("gold_ore"), 0);
    assert_eq!(bag.count("raw_gem"), 0);
    // Non-ore items remain untouched.
    assert_eq!(bag.count("wood"), 5);
    assert_eq!(bag.count("pickaxe"), 1);

    // Selling again when no ores remain is a no-op.
    assert_eq!(stock.sell_all_ores(&mut wallet, &mut bag), (0, 0));
}

#[test]
fn mine_shop_buy_respects_money_stack_counts_and_stock() {
    let items = Arc::new(ItemRegistry::from_repo().expect("data/items.json"));
    let cfg = MineShopConfig::from_repo().expect("data/mine.json shop");
    let mut stock = cfg.mine_stock();

    let pick_price = stock.buy_price("pickaxe").expect("pickaxe price");
    let lamp_price = stock.buy_price("flashlight").expect("flashlight price");
    let start_pick_qty = stock.qty("pickaxe");

    let mut wallet = Wallet::new(pick_price - 5);
    let mut bag = Inventory::with_capacity_and_registry(10, 100.0, items.clone());

    assert_eq!(
        stock.buy_blocker(&wallet, &bag, "pickaxe", &items),
        Some(BuyBlocker::NotEnoughDollars)
    );
    assert_eq!(stock.buy(&mut wallet, &mut bag, "pickaxe", 1, &items), 0);
    assert_eq!(wallet.dollars(), pick_price - 5);
    assert_eq!(bag.count("pickaxe"), 0);
    assert_eq!(stock.qty("pickaxe"), start_pick_qty);

    // Give enough for 1 pickaxe + 2 flashlights.
    wallet.add(5 + lamp_price * 2);
    assert_eq!(stock.buy_blocker(&wallet, &bag, "pickaxe", &items), None);
    assert_eq!(stock.buy(&mut wallet, &mut bag, "pickaxe", 1, &items), 1);
    assert_eq!(bag.count("pickaxe"), 1);
    assert_eq!(stock.qty("pickaxe"), start_pick_qty - 1);

    // Buying 2 flashlights (maxStack 1) adds two separate slots and deducts 2 from stock.
    let bought_lamps = stock.buy(&mut wallet, &mut bag, "flashlight", 2, &items);
    assert_eq!(bought_lamps, 2);
    assert_eq!(bag.count("flashlight"), 2);
    assert_eq!(wallet.dollars(), 0);
    let lamp_slots = bag
        .slots()
        .iter()
        .filter(|s| s.as_ref().is_some_and(|st| st.item_id == "flashlight"))
        .count();
    assert_eq!(lamp_slots, 2);

    // Save/load round-trip preserves remaining stock quantities.
    let saved = stock.to_save();
    let mut restored = cfg.mine_stock();
    restored.from_save(&saved);
    assert_eq!(restored.qty("pickaxe"), start_pick_qty - 1);
    assert_eq!(restored.qty("flashlight"), stock.qty("flashlight"));
}

#[test]
fn mine_shop_stand_is_beside_pad_not_blocking_mouth() {
    let mine_cfg = MineConfig::load().expect("data/mine.json");
    let shop_cfg = MineShopConfig::from_repo().expect("data/mine.json shop");
    let [hx, hz] = mine_cfg.site.pad_half_m;
    let cut = mine_cfg.site.portal_cut_m;
    let centre_x = hx - cut * 0.5;
    let half_x = hx + cut * 0.5;
    let [sx, _sy, sz] = shop_cfg.stand_offset_m;
    assert!(
        (sx - centre_x).abs() <= half_x && sz.abs() <= hz,
        "shop stand {:?} must sit on the flat entrance pad",
        shop_cfg.stand_offset_m
    );
    assert!(
        sz.abs() >= 3.0,
        "shop stand z={sz} must sit beside the pad, not in front of the mine mouth"
    );
    assert!(shop_cfg.props.iter().any(|p| p.model == "mine_table"));
    assert!(shop_cfg.props.iter().any(|p| p.model == "mine_crates_stack"));
}
