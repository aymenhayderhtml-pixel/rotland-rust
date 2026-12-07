//! guild task tests.

use crate::guild_tests_common::*;

#[test]
fn guild_kill_task_progress_and_complete() {
    let mut manager = GuildManager::from_repo(12345).unwrap();
    let task = GuildTask::new(
        "kill_test",
        "Kill runners in city",
        GuildTaskKind::Kill {
            zombie_type: Some("runner".into()),
            in_city: true,
        },
        2,
        GuildReward {
            dollars: 50,
            reputation: 25,
            item: Some(("bandage".into(), 2)),
        },
    );

    manager.board_mut().set_offered(vec![task]);
    assert_eq!(manager.board().offered().len(), 1);
    manager.accept_task("kill_test").unwrap();

    // Walker in city should not count
    assert_eq!(manager.on_kill("walker", true), 0);

    // Runner outside city should not count
    assert_eq!(manager.on_kill("runner", false), 0);

    // Runner in city should count
    assert_eq!(manager.on_kill("runner", true), 1);
    assert_eq!(manager.board().active()[0].progress, 1);
    assert!(!manager.board().active()[0].is_done());
    assert_eq!(manager.board().active()[0].progress_ratio(), 0.5);

    // Second kill completes task
    assert_eq!(manager.on_kill("runner", true), 1);
    assert!(manager.board().active()[0].is_done());
    assert_eq!(manager.board().active()[0].progress_ratio(), 1.0);

    // Claim reward
    let start_rep = manager.reputation();
    let reward = manager.claim_task("kill_test").unwrap();
    assert_eq!(reward.dollars, 50);
    assert_eq!(reward.reputation, 25);
    assert_eq!(reward.item, Some(("bandage".into(), 2)));
    assert_eq!(manager.reputation(), start_rep + 25);
    assert_eq!(manager.board().active().len(), 0);
    assert!(manager.board().completed_ids().contains(&"kill_test".to_string()));
}

#[test]
fn guild_fetch_task_progress_and_complete() {
    let mut board = GuildBoard::new(5, 3);
    let task = GuildTask::new(
        "fetch_test",
        "Bring wood",
        GuildTaskKind::Fetch { item_id: "wood".into() },
        10,
        GuildReward {
            dollars: 20,
            reputation: 15,
            item: None,
        },
    );

    board.set_offered(vec![task]);
    board.accept("fetch_test").unwrap();

    // Delivering other item does nothing
    assert_eq!(board.on_item_delivered("stone", 5), 0);

    // Delivering 4 wood
    assert_eq!(board.on_item_delivered("wood", 4), 1);
    assert_eq!(board.active()[0].progress, 4);

    // Delivering 10 more wood caps at target (10)
    assert_eq!(board.on_item_delivered("wood", 10), 1);
    assert_eq!(board.active()[0].progress, 10);
    assert!(board.active()[0].is_done());

    let reward = board.claim("fetch_test").unwrap();
    assert_eq!(reward.dollars, 20);
    assert_eq!(reward.reputation, 15);
}

#[test]
fn guild_explore_task_progress_and_complete() {
    let mut board = GuildBoard::new(5, 3);
    let task = GuildTask::new(
        "exp_test",
        "Scout Ashford Core",
        GuildTaskKind::Explore { place_name: "Ashford core".into() },
        1,
        GuildReward {
            dollars: 40,
            reputation: 30,
            item: None,
        },
    );

    board.set_offered(vec![task]);
    board.accept("exp_test").unwrap();

    // Non-matching place
    assert_eq!(board.on_place_reached("the lake"), 0);

    // Matching place (case insensitive)
    assert_eq!(board.on_place_reached("ashford CORE"), 1);
    assert!(board.active()[0].is_done());

    let reward = board.claim("exp_test").unwrap();
    assert_eq!(reward.dollars, 40);
    assert_eq!(reward.reputation, 30);
}

#[test]
fn guild_clear_task_progress_and_complete() {
    let mut board = GuildBoard::new(5, 3);
    let task = GuildTask::new(
        "clear_test",
        "Clear Gas Station",
        GuildTaskKind::Clear { poi_id: "gas_station".into() },
        1,
        GuildReward {
            dollars: 50,
            reputation: 35,
            item: Some(("pistol_ammo".into(), 16)),
        },
    );

    board.set_offered(vec![task]);
    board.accept("clear_test").unwrap();

    // Non-matching building
    assert_eq!(board.on_poi_cleared("house_small"), 0);

    // Matching building
    assert_eq!(board.on_poi_cleared("gas_station"), 1);
    assert!(board.active()[0].is_done());

    let reward = board.claim("clear_test").unwrap();
    assert_eq!(reward.dollars, 50);
    assert_eq!(reward.item, Some(("pistol_ammo".into(), 16)));
}
