//! R50-N1 shop fixes: bank keeps wear/mods, fit price matches the charge, room limits, overflow guard.
use std::sync::Arc;
use game::economy::*;
use game::guild::{GuildShop, GuildShopItem, ShopBuyError};
use game::gunsmith::*;
use game::items::{Inventory, ItemRegistry, ItemStack};
use game::weapons::AttachmentRegistry;

fn regs() -> (Arc<ItemRegistry>, AttachmentRegistry, GunsmithConfig) {
    let items = Arc::new(ItemRegistry::from_repo().expect("ItemRegistry::from_repo"));
    let atts = AttachmentRegistry::from_repo().expect("AttachmentRegistry::from_repo");
    let cfg = GunsmithConfig::from_repo().expect("GunsmithConfig::from_repo");
    (items, atts, cfg)
}

fn worn_ak() -> ItemStack {
    let mut s = ItemStack::new("ak47", 1); // new: DECISIONS 2026-11-29 (one gun per stack)
    s.wear = Some(0.4); // new: DECISIONS 2026-11-29 (part-worn test gun)
    s.mods = vec!["suppressor".to_string()];
    s
}

#[test]
fn bank_moves_keep_wear_and_mods_both_ways() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_registry(items.clone());
    let mut bag = Inventory::with_registry(items.clone());
    bag.slots_mut()[0] = Some(worn_ak()); // new: DECISIONS 2026-11-29 (first bag slot)
    assert_eq!(bank.move_to_bank(&mut bag, 0, 0), 1); // new: DECISIONS 2026-11-29 (0 = whole stack, 1 gun)
    assert!(bag.slot(0).is_none()); // new: DECISIONS 2026-11-29 (slot 0 emptied)
    let stored = bank.items().slot(0).expect("gun in bank"); // new: DECISIONS 2026-11-29 (first bank slot)
    assert_eq!(stored.wear, Some(0.4)); // new: DECISIONS 2026-11-29 (wear survives storage)
    assert_eq!(stored.mods, vec!["suppressor".to_string()]);
    assert_eq!(bank.move_to_bag(&mut bag, 0, 0), 1); // new: DECISIONS 2026-11-29 (whole stack back)
    let held = bag.slot(0).expect("gun back in bag"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(held.wear, Some(0.4)); // new: DECISIONS 2026-11-29 (wear survives withdrawal)
    assert_eq!(held.mods, vec!["suppressor".to_string()]);
}

#[test]
fn bank_partial_move_splits_without_losing_data() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_registry(items.clone());
    let mut bag = Inventory::with_registry(items.clone());
    let mut stack = ItemStack::new("canned_beans", 5); // new: DECISIONS 2026-11-29 (stackable fixture, 5 units)
    stack.wear = Some(0.5); // new: DECISIONS 2026-11-29 (instance data on a stackable item)
    stack.mods = vec!["scope_2x".to_string()];
    bag.slots_mut()[0] = Some(stack); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(bank.move_to_bank(&mut bag, 0, 2), 2); // new: DECISIONS 2026-11-29 (partial move of 2)
    let left = bag.slot(0).expect("remainder stays"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(left.count, 3); // new: DECISIONS 2026-11-29 (5 - 2 remain)
    assert_eq!(left.wear, Some(0.5)); // new: DECISIONS 2026-11-29 (remainder keeps wear)
    assert_eq!(left.mods, vec!["scope_2x".to_string()]);
    let got = bank.items().slot(0).expect("moved part"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(got.count, 2); // new: DECISIONS 2026-11-29 (moved part count)
    assert_eq!(got.wear, Some(0.5)); // new: DECISIONS 2026-11-29 (moved part keeps wear)
    assert_eq!(got.mods, vec!["scope_2x".to_string()]);
}

#[test]
fn bank_full_target_keeps_the_gun_in_the_bag() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_slots_and_registry(1, items.clone()); // new: DECISIONS 2026-11-29 (one-slot bank)
    bank.items_mut().add("crowbar", 1); // new: DECISIONS 2026-11-29 (fills the only slot)
    let mut bag = Inventory::with_registry(items.clone());
    bag.slots_mut()[0] = Some(worn_ak()); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(bank.move_to_bank(&mut bag, 0, 0), 0); // new: DECISIONS 2026-11-29 (nothing may move)
    let kept = bag.slot(0).expect("gun stays in bag"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(kept.wear, Some(0.4)); // new: DECISIONS 2026-11-29 (untouched wear)
    assert_eq!(kept.mods, vec!["suppressor".to_string()]);
    assert_eq!(bank.items().count("ak47"), 0); // new: DECISIONS 2026-11-29 (nothing copied)
}

#[test]
fn bank_weight_full_target_keeps_item() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_registry(items.clone());
    bank.items_mut().set_max_weight(0.0); // new: DECISIONS 2026-11-29 (weight-full bank)
    let mut bag = Inventory::with_registry(items.clone());
    bag.slots_mut()[0] = Some(worn_ak()); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(bank.move_to_bank(&mut bag, 0, 0), 0); // new: DECISIONS 2026-11-29 (nothing may move)
    assert_eq!(bag.slot(0).expect("gun stays").wear, Some(0.4)); // new: DECISIONS 2026-11-29 (slot 0, wear intact)
}

#[test]
fn bank_keeps_different_instances_apart() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_registry(items.clone());
    let mut bag = Inventory::with_registry(items.clone());
    let mut a = ItemStack::new("canned_beans", 2); // new: DECISIONS 2026-11-29 (2 units, instance A)
    a.wear = Some(0.5); // new: DECISIONS 2026-11-29 (wear A)
    let mut b = ItemStack::new("canned_beans", 2); // new: DECISIONS 2026-11-29 (2 units, instance B)
    b.wear = Some(0.7); // new: DECISIONS 2026-11-29 (wear B differs)
    bag.slots_mut()[0] = Some(a); // new: DECISIONS 2026-11-29 (slot 0)
    bag.slots_mut()[1] = Some(b); // new: DECISIONS 2026-11-29 (slot 1)
    assert_eq!(bank.move_to_bank(&mut bag, 0, 0), 2); // new: DECISIONS 2026-11-29 (move A)
    assert_eq!(bank.move_to_bank(&mut bag, 1, 0), 2); // new: DECISIONS 2026-11-29 (move B)
    let s0 = bank.items().slot(0).expect("instance A"); // new: DECISIONS 2026-11-29 (slot 0)
    let s1 = bank.items().slot(1).expect("instance B separate"); // new: DECISIONS 2026-11-29 (slot 1, no merge)
    assert_eq!(s0.wear, Some(0.5)); // new: DECISIONS 2026-11-29 (wear A kept)
    assert_eq!(s1.wear, Some(0.7)); // new: DECISIONS 2026-11-29 (wear B kept)
    assert_eq!(s0.count, 2); // new: DECISIONS 2026-11-29 (counts unchanged)
    assert_eq!(s1.count, 2); // new: DECISIONS 2026-11-29 (counts unchanged)
}

#[test]
fn bank_save_round_trip_keeps_wear_and_mods_and_old_saves_load() {
    let (items, _a, _c) = regs();
    let mut bank = Bank::with_registry(items.clone());
    bank.items_mut().slots_mut()[0] = Some(worn_ak()); // new: DECISIONS 2026-11-29 (slot 0)
    let saved = bank.to_save();
    let loaded = Bank::from_save_value(&saved, items.clone(), DEFAULT_BANK_SLOTS);
    let gun = loaded.items().slot(0).expect("gun after load"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(gun.wear, Some(0.4)); // new: DECISIONS 2026-11-29 (wear persisted)
    assert_eq!(gun.mods, vec!["suppressor".to_string()]);
    // Old save: strip the per-instance keys; the gun must still load, as brand new.
    let mut old = saved.clone();
    let stacks = old["items"]["stacks"]
        .as_array_mut()
        .expect("saved stacks array");
    for s in stacks {
        if let Some(obj) = s.as_object_mut() {
            obj.remove("wear");
            obj.remove("mods");
        }
    }
    let old_loaded = Bank::from_save_value(&old, items.clone(), DEFAULT_BANK_SLOTS);
    let old_gun = old_loaded.items().slot(0).expect("old gun loads"); // new: DECISIONS 2026-11-29 (slot 0)
    assert_eq!(old_gun.count, 1); // new: DECISIONS 2026-11-29 (count survives)
    assert_eq!(old_gun.condition(), 1.0); // new: DECISIONS 2026-11-29 (missing wear = brand new)
    assert!(old_gun.mods.is_empty());
}

#[test]
fn max_add_matches_can_add_and_respects_slots_and_weight() {
    let (items, _a, _c) = regs();
    let mut bag = Inventory::with_capacity_and_registry(2, 40.0, items.clone()); // new: DECISIONS 2026-11-29 (2 slots, default 40 kg)
    for n in 0..=30u32 { // new: DECISIONS 2026-11-29 (probe counts around stack limits)
        // new: DECISIONS 2026-11-29 (0 always fits)
        assert_eq!(
            bag.can_add("canned_beans", n),
            n == 0 || n <= bag.max_add("canned_beans")
        );
    }
    assert_eq!(bag.max_add("no_such_item"), 0); // new: DECISIONS 2026-11-29 (unknown item fits nothing)
    bag.add("crowbar", 1); // new: DECISIONS 2026-11-29 (fill slot 1)
    bag.add("axe", 1); // new: DECISIONS 2026-11-29 (fill slot 2)
    assert_eq!(bag.max_add("canned_beans"), 0); // new: DECISIONS 2026-11-29 (no slots left)
    let light = Inventory::with_capacity_and_registry(4, 1.0, items.clone()); // new: DECISIONS 2026-11-29 (1 kg cap)
    assert_eq!(light.max_add("fuel_can"), 0); // new: DECISIONS 2026-11-29 (10 kg can cannot fit)
}

#[test]
fn fit_price_shown_matches_scrap_charged() {
    let (items, atts, cfg) = regs();
    let mut bag = Inventory::with_capacity_and_registry(24, 120.0, items.clone()); // new: DECISIONS 2026-11-29 (roomy test bag)
    bag.add("scrap_metal", 200); // new: DECISIONS 2026-11-29 (enough scrap for both fits)
    let mut ak = ItemStack::new("ak47", 1); // new: DECISIONS 2026-11-29 (one gun)
    let buy_price = fit_cost_for("suppressor", false, &cfg, &atts);
    assert_eq!(buy_price, fit_cost("suppressor", &cfg, &atts));
    let mut stock = GunsmithStock::new(&cfg);
    let kind = ShopKind::Camp { tier: 3 }; // new: DECISIONS 2026-11-29 (tier 3 stocks suppressor)
    let charged = fit_at_shop(
        &kind, &mut stock, &mut ak, "suppressor", &mut bag, &cfg, &items, &atts,
    )
    .unwrap();
    assert_eq!(charged, buy_price);
    remove_mod(&mut ak, "suppressor", &mut bag, &items).unwrap();
    let labour_price = fit_cost_for("suppressor", true, &cfg, &atts);
    assert_eq!(labour_price, cfg.fit_labour);
    let before = bag.count("scrap_metal");
    let charged2 = fit(&mut ak, "suppressor", &mut bag, &cfg, &items, &atts).unwrap();
    assert_eq!(charged2, labour_price);
    assert_eq!(bag.count("scrap_metal"), before - labour_price);
}

#[test]
fn guild_shop_refuses_cost_above_i32_range() {
    // new: DECISIONS 2026-11-29 (price beyond i32::MAX proves the cost cannot wrap negative; tier 0, stock 5)
    let mut shop = GuildShop::new(vec![GuildShopItem::new("beans", 0, 3_000_000_000, 5)]);
    let mut funds = 100; // new: DECISIONS 2026-11-29 (wallet fixture)
    let res = shop.buy("beans", 1, 0, &mut funds); // new: DECISIONS 2026-11-29 (buy 1 at tier 0)
    assert!(matches!(res, Err(ShopBuyError::InsufficientFunds { .. })));
    assert_eq!(funds, 100); // new: DECISIONS 2026-11-29 (no money moved or created)
    assert_eq!(shop.items()[0].stock, 5); // new: DECISIONS 2026-11-29 (stock untouched)
}
