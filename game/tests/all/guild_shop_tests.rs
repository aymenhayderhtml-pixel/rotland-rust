//! guild shop tests.

use crate::guild_tests_common::*;

#[test]
fn guild_shop_stock_by_rank() {
    let mut manager = GuildManager::from_repo(1).unwrap();
    let mut wallet = 500;

    // At rookie rank (tier 1)
    assert_eq!(manager.shop_tier(), 1);
    let tier1_items = manager.shop().available_items(1);
    assert!(tier1_items.iter().all(|i| i.tier <= 1));

    // Bandage is tier 1
    assert!(manager.buy_shop_item("bandage", 2, &mut wallet).is_ok());
    assert_eq!(wallet, 500 - 12 * 2);

    // Medkit is tier 2: locked for rookie
    assert!(matches!(
        manager.buy_shop_item("medkit", 1, &mut wallet),
        Err(ShopBuyError::TierLocked { required_tier: 2, player_tier: 1 })
    ));

    // Advance rank to Veteran (tier 2)
    manager.add_reputation(100);
    assert_eq!(manager.shop_tier(), 2);

    // Now medkit can be purchased
    assert!(manager.buy_shop_item("medkit", 1, &mut wallet).is_ok());

    // Out of stock check
    assert!(matches!(
        manager.buy_shop_item("medkit", 999, &mut wallet),
        Err(ShopBuyError::OutOfStock { .. })
    ));

    // Insufficient funds check
    wallet = 1;
    assert!(matches!(
        manager.buy_shop_item("bandage", 1, &mut wallet),
        Err(ShopBuyError::InsufficientFunds { .. })
    ));

    // Restock
    manager.shop_mut().restock();
    let bandage = manager.shop().items().iter().find(|i| i.item_id == "bandage").unwrap();
    assert_eq!(bandage.stock, bandage.max_stock);
}

#[test]
fn guild_morning_refresh() {
    let mut manager = GuildManager::from_repo(555).unwrap();
    let mut wallet = 200;

    // Initial state before any refresh
    assert_eq!(manager.board().offered().len(), 0);
    assert_eq!(manager.last_refresh_day(), -1);

    // Hire a recruit
    let rec_id = manager.recruits().available()[0].id.clone();
    manager.hire_recruit(&rec_id, &mut wallet).unwrap();

    // Morning refresh on day 1 at 6:00
    let report = manager.refresh_morning(1, 6.0, Some(&mut wallet));
    assert!(report.is_some());
    let rep = report.unwrap();
    assert_eq!(rep.day, 1);
    assert_eq!(rep.rolled_task_count, 5);
    assert_eq!(manager.board().offered().len(), 5);
    assert_eq!(manager.last_refresh_day(), 1);

    // Calling again at hour 7 on day 1 does nothing
    assert!(manager.refresh_morning(1, 7.0, Some(&mut wallet)).is_none());

    // Next day at hour 6:00 refreshes board again
    let next_report = manager.refresh_morning(2, 6.0, Some(&mut wallet));
    assert!(next_report.is_some());
    assert_eq!(manager.last_refresh_day(), 2);
}
