//! guild board tests.

use crate::guild_tests_common::*;

#[test]
fn guild_config_load_from_repo() {
    let config = GuildConfig::from_repo().expect("failed to load data/guild.json");
    assert_eq!(config.reset_hour, 6.0);
    assert_eq!(config.max_offered, 5);
    assert_eq!(config.max_active, 3);
    assert_eq!(config.ranks.len(), 5);
    assert!(!config.tasks.is_empty());
    assert!(!config.recruits.is_empty());
    assert!(!config.shop.is_empty());

    let json_str = serde_json::to_string(&config).unwrap();
    let loaded_from_json = GuildConfig::from_json(&json_str).unwrap();
    assert_eq!(config, loaded_from_json);
}

#[test]
fn guild_board_refresh_deterministic() {
    let config = GuildConfig::from_repo().expect("failed to load data/guild.json");
    let seed = 424242;

    let roll_day1_a = GuildTaskRoller::roll_board(seed, 1, 5, &config.tasks);
    let roll_day1_b = GuildTaskRoller::roll_board(seed, 1, 5, &config.tasks);
    assert_eq!(roll_day1_a, roll_day1_b);
    assert_eq!(roll_day1_a.len(), 5);

    let roll_day2 = GuildTaskRoller::roll_board(seed, 2, 5, &config.tasks);
    assert_ne!(roll_day1_a, roll_day2);

    let roll_diff_seed = GuildTaskRoller::roll_board(99999, 1, 5, &config.tasks);
    assert_ne!(roll_day1_a, roll_diff_seed);
}

#[test]
fn guild_accept_limit() {
    let mut board = GuildBoard::new(5, 3);
    let task1 = GuildTask::new("t1", "Task 1", GuildTaskKind::Fetch { item_id: "wood".into() }, 5, GuildReward::default());
    let task2 = GuildTask::new("t2", "Task 2", GuildTaskKind::Fetch { item_id: "wood".into() }, 5, GuildReward::default());
    let task3 = GuildTask::new("t3", "Task 3", GuildTaskKind::Fetch { item_id: "wood".into() }, 5, GuildReward::default());
    let task4 = GuildTask::new("t4", "Task 4", GuildTaskKind::Fetch { item_id: "wood".into() }, 5, GuildReward::default());

    board.set_offered(vec![task1, task2, task3, task4]);
    assert_eq!(board.offered().len(), 4);
    assert_eq!(board.active().len(), 0);

    // Accept non-existent
    assert_eq!(board.accept("non_existent"), Err(GuildAcceptError::NotFound));

    // Accept up to 3
    assert!(board.accept("t1").is_ok());
    assert!(board.accept("t2").is_ok());
    assert!(board.accept("t3").is_ok());
    assert_eq!(board.active().len(), 3);
    assert_eq!(board.offered().len(), 1);

    // 4th acceptance fails due to limit
    assert_eq!(board.accept("t4"), Err(GuildAcceptError::LimitReached(3)));

    // Abandoning one frees a slot
    assert!(board.abandon("t2"));
    assert_eq!(board.active().len(), 2);
    assert!(board.accept("t4").is_ok());
    assert_eq!(board.active().len(), 3);

    // Test abandon through manager as well
    let mut mgr = GuildManager::default();
    let t = GuildTask::new("m_t1", "Title", GuildTaskKind::Fetch { item_id: "wood".into() }, 1, GuildReward::default());
    mgr.board_mut().set_offered(vec![t]);
    assert!(mgr.accept_task("m_t1").is_ok());
    assert!(mgr.abandon_task("m_t1"));
    assert_eq!(mgr.board().active().len(), 0);
}
