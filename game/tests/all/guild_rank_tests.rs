//! guild rank tests.

use crate::guild_tests_common::*;

#[test]
fn guild_rank_thresholds() {
    let mut manager = GuildManager::from_repo(1).unwrap();

    assert_eq!(manager.current_rank().id, RANK_ROOKIE);
    assert_eq!(manager.max_recruits(), 1);
    assert_eq!(manager.shop_tier(), 1);
    assert_eq!(manager.rank_progress(), (0, Some(100)));

    // Progress to Veteran at 100 rep
    manager.add_reputation(100);
    assert_eq!(manager.current_rank().id, RANK_VETERAN);
    assert_eq!(manager.max_recruits(), 2);
    assert_eq!(manager.shop_tier(), 2);
    assert_eq!(manager.rank_progress(), (100, Some(250)));

    // Progress to Elite at 250 rep
    manager.add_reputation(150);
    assert_eq!(manager.current_rank().id, RANK_ELITE);
    assert_eq!(manager.max_recruits(), 3);
    assert_eq!(manager.shop_tier(), 3);
    assert_eq!(manager.rank_progress(), (250, Some(500)));

    // Progress to Master at 500 rep
    manager.add_reputation(250);
    assert_eq!(manager.current_rank().id, RANK_MASTER);
    assert_eq!(manager.max_recruits(), 4);
    assert_eq!(manager.shop_tier(), 4);
    assert_eq!(manager.rank_progress(), (500, Some(1000)));

    // Progress to Legend at 1000 rep
    manager.add_reputation(500);
    assert_eq!(manager.current_rank().id, RANK_LEGEND);
    assert_eq!(manager.max_recruits(), 5);
    assert_eq!(manager.shop_tier(), 5);
    assert_eq!(manager.rank_progress(), (1000, None));
}

#[test]
fn guild_display_and_error_formatting() {
    let accept_err1 = GuildAcceptError::NotFound;
    let accept_err2 = GuildAcceptError::LimitReached(3);
    assert!(!accept_err1.to_string().is_empty());
    assert!(!accept_err2.to_string().is_empty());

    let claim_err1 = GuildClaimError::NotFound;
    let claim_err2 = GuildClaimError::NotFinished;
    assert!(!claim_err1.to_string().is_empty());
    assert!(!claim_err2.to_string().is_empty());

    let hire_err1 = RecruitHireError::NotFound;
    let hire_err2 = RecruitHireError::AlreadyHired;
    let hire_err3 = RecruitHireError::SlotsFull(2);
    let hire_err4 = RecruitHireError::InsufficientFunds { needed: 50, available: 10 };
    assert!(!hire_err1.to_string().is_empty());
    assert!(!hire_err2.to_string().is_empty());
    assert!(!hire_err3.to_string().is_empty());
    assert!(!hire_err4.to_string().is_empty());

    let dismiss_err = RecruitDismissError::NotFound;
    assert!(!dismiss_err.to_string().is_empty());

    let order_err1 = RecruitOrderError::NotFound;
    let order_err2 = RecruitOrderError::RecruitDead;
    assert!(!order_err1.to_string().is_empty());
    assert!(!order_err2.to_string().is_empty());

    let shop_err1 = ShopBuyError::ItemNotFound;
    let shop_err2 = ShopBuyError::TierLocked { required_tier: 3, player_tier: 1 };
    let shop_err3 = ShopBuyError::OutOfStock { requested: 5, available: 2 };
    let shop_err4 = ShopBuyError::InsufficientFunds { needed: 100, available: 20 };
    assert!(!shop_err1.to_string().is_empty());
    assert!(!shop_err2.to_string().is_empty());
    assert!(!shop_err3.to_string().is_empty());
    assert!(!shop_err4.to_string().is_empty());

    let load_err = GuildLoadError::NotFound("fake.json".into());
    assert!(!load_err.to_string().is_empty());
}
