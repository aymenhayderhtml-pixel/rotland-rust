//! guild state tests.

use crate::guild_tests_common::*;

#[test]
fn guild_save_round_trip() {
    let mut manager = GuildManager::from_repo(777).unwrap();
    let mut wallet = 300;

    manager.add_reputation(150);
    manager.refresh_morning(3, 6.0, Some(&mut wallet));
    assert_eq!(manager.board().offered().len(), 5);

    let first_task_id = manager.board().offered()[0].id.clone();
    manager.accept_task(&first_task_id).unwrap();

    let rec_id = manager.recruits().available()[0].id.clone();
    manager.hire_recruit(&rec_id, &mut wallet).unwrap();

    // Serialize to GuildState
    let state = manager.to_state();
    assert_eq!(state.reputation, 150);
    assert_eq!(state.last_refresh_day, 3);
    assert_eq!(state.active_tasks.len(), 1);
    assert_eq!(state.hired_recruits.len(), 1);

    // JSON round-trip
    let json = serde_json::to_string(&state).unwrap();
    let loaded_state: GuildState = serde_json::from_str(&json).unwrap();
    assert_eq!(state, loaded_state);

    // Default JSON deserialization from "{}"
    let empty_state: GuildState = serde_json::from_str("{}").unwrap();
    assert_eq!(empty_state, GuildState::default());

    // Restore into a fresh manager
    let mut new_manager = GuildManager::from_repo(777).unwrap();
    new_manager.from_state(loaded_state);
    assert_eq!(new_manager.reputation(), 150);
    assert_eq!(new_manager.last_refresh_day(), 3);
    assert_eq!(new_manager.board().active().len(), 1);
    assert_eq!(new_manager.recruits().hired().len(), 1);
}
