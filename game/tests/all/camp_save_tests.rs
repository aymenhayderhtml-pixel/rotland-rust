//! camp save tests.

use crate::camp_tests_common::*;

#[test]
fn settlement_watcher_save_round_trip() {
    let mut compared = 0;
    let mut watcher = SettlementWatcher::new();

    assert_eq!(watcher.save_id(), "settlements");
    assert!(watcher.visited().is_empty());
    assert_eq!(watcher.respawn_id(), None);
    compared += 3;

    watcher.mark_visited("camp_1");
    watcher.mark_visited("camp_2");
    watcher.set_respawn(Some("camp_2".to_string()));

    assert_eq!(watcher.visited().len(), 2);
    assert!(watcher.is_visited("camp_1"));
    assert!(watcher.is_visited("camp_2"));
    assert_eq!(watcher.respawn_id(), Some("camp_2"));
    compared += 4;

    let saved = watcher.to_save();
    assert_eq!(saved["respawn"], "camp_2");
    let arr = saved["visited"].as_array().expect("visited must be array");
    assert_eq!(arr.len(), 2);
    assert_eq!(arr[0], "camp_1");
    assert_eq!(arr[1], "camp_2");
    compared += 4;

    let mut second = SettlementWatcher::new();
    second.from_save(&saved);

    assert_eq!(second.visited().len(), 2);
    assert!(second.is_visited("camp_1"));
    assert!(second.is_visited("camp_2"));
    assert_eq!(second.respawn_id(), Some("camp_2"));
    compared += 4;

    // Empty save clears state
    let mut empty_watcher = SettlementWatcher::new();
    empty_watcher.from_save(&json!({}));
    assert!(empty_watcher.visited().is_empty());
    assert_eq!(empty_watcher.respawn_id(), None);
    compared += 2;

    println!("settlement_watcher_save_round_trip compared {compared} items");
    assert!(compared > 0);
}
