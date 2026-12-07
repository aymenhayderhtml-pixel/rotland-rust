use game::guild::task_hooks::{GuildTaskEvent, GuildTaskHooks, NamedPlace, TaskRow, tracker_rows};
use glam::Vec3;

use crate::guild_task_hook_tests::{
    clear_task, default_hook_config, explore_task, fetch_task, manager_with_active,
    HOOK_CHECK_SECONDS,
};

#[test]
fn explore_completes_once_within_place_radius() {
    let target = 1; // data: guild.json tasks
    let mut manager = manager_with_active(vec![explore_task(
        "explore_ashford",
        "Scout Ashford Core",
        "Ashford core",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());
    let places = [NamedPlace {
        name: "Ashford core",
        position: Vec3::new(100.0, 0.0, 50.0), // new: DECISIONS 2026-11-23
    }];
    // Horizontal distance is 10.0 <= 12.0; vertical offset is ignored.
    let player = Vec3::new(106.0, 30.0, 58.0); // new: DECISIONS 2026-11-23

    let first = hooks.tick(&mut manager, &places, player, HOOK_CHECK_SECONDS);
    assert_eq!(
        first,
        vec![
            GuildTaskEvent::Progress {
                task_id: "explore_ashford".to_string(),
                progress: target,
                target,
            },
            GuildTaskEvent::Ready {
                task_id: "explore_ashford".to_string(),
            },
        ]
    );
    assert!(manager.board().active()[0].is_done());

    let second = hooks.tick(&mut manager, &places, player, HOOK_CHECK_SECONDS);
    assert!(second.is_empty());
}

#[test]
fn explore_out_of_radius_makes_no_progress() {
    let mut manager = manager_with_active(vec![explore_task(
        "explore_lake",
        "Survey The Lake",
        "the lake",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());
    let places = [NamedPlace {
        name: "the lake",
        position: Vec3::new(20.0, 0.0, 20.0), // new: DECISIONS 2026-11-23
    }];
    let far_player = Vec3::new(33.0, 0.0, 20.0); // new: DECISIONS 2026-11-23

    let events = hooks.tick(&mut manager, &places, far_player, HOOK_CHECK_SECONDS);
    assert!(events.is_empty());
    assert_eq!(manager.board().active()[0].progress, 0);
}

#[test]
fn explore_name_matching_is_case_insensitive() {
    let target = 1; // data: guild.json tasks
    let mut manager = manager_with_active(vec![explore_task(
        "explore_ashford",
        "Scout Ashford Core",
        "Ashford core",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());
    let places = [NamedPlace {
        name: "ASHFORD CORE",
        position: Vec3::ZERO,
    }];

    let events = hooks.tick(&mut manager, &places, Vec3::ZERO, HOOK_CHECK_SECONDS);
    assert_eq!(
        events,
        vec![
            GuildTaskEvent::Progress {
                task_id: "explore_ashford".to_string(),
                progress: target,
                target,
            },
            GuildTaskEvent::Ready {
                task_id: "explore_ashford".to_string(),
            },
        ]
    );
}

#[test]
fn tick_throttle_waits_for_interval_and_avoids_large_dt_burst() {
    let step_dt = 0.1_f32; // new: DECISIONS 2026-11-23
    let pre_steps = 4; // new: DECISIONS 2026-11-23
    let huge_dt = 5.0_f32; // new: DECISIONS 2026-11-23
    let target = 1; // data: guild.json tasks

    let mut manager = manager_with_active(vec![explore_task(
        "explore_watchtower",
        "Recon Watchtower",
        "watchtower",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());
    let places = [NamedPlace {
        name: "watchtower",
        position: Vec3::ZERO,
    }];

    for _ in 0..pre_steps {
        let events = hooks.tick(&mut manager, &places, Vec3::ZERO, step_dt);
        assert!(events.is_empty());
    }
    let fifth = hooks.tick(&mut manager, &places, Vec3::ZERO, step_dt);
    assert_eq!(
        fifth,
        vec![
            GuildTaskEvent::Progress {
                task_id: "explore_watchtower".to_string(),
                progress: target,
                target,
            },
            GuildTaskEvent::Ready {
                task_id: "explore_watchtower".to_string(),
            },
        ]
    );

    // Large dt hitch while out of range must not leave buffered checks for the next frame.
    let mut manager2 = manager_with_active(vec![explore_task(
        "explore_lake",
        "Survey The Lake",
        "the lake",
    )]);
    let mut hooks2 = GuildTaskHooks::new(default_hook_config());
    let lake = [NamedPlace {
        name: "the lake",
        position: Vec3::ZERO,
    }];
    let far = Vec3::new(50.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    assert!(hooks2.tick(&mut manager2, &lake, far, huge_dt).is_empty());
    assert!(hooks2.tick(&mut manager2, &lake, Vec3::ZERO, step_dt).is_empty());
}

#[test]
fn abandoned_task_stops_tracking_and_emits_no_events() {
    let mut manager = manager_with_active(vec![explore_task(
        "explore_ashford",
        "Scout Ashford Core",
        "Ashford core",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());
    let places = [NamedPlace {
        name: "Ashford core",
        position: Vec3::ZERO,
    }];

    assert!(manager.abandon_task("explore_ashford"));
    assert!(tracker_rows(&manager).is_empty());

    let events = hooks.tick(&mut manager, &places, Vec3::ZERO, HOOK_CHECK_SECONDS);
    assert!(events.is_empty());
}

#[test]
fn ready_event_fires_once_for_completed_and_cleared_tasks() {
    let mut manager = manager_with_active(vec![clear_task(
        "clear_house",
        "Clear Small House",
        "house_small",
    )]);
    let mut hooks = GuildTaskHooks::new(default_hook_config());

    let advanced = manager.on_poi_cleared("house_small");
    let expected_advanced = 1; // new: DECISIONS 2026-11-23
    assert_eq!(advanced, expected_advanced);

    let first = hooks.tick(&mut manager, &[], Vec3::ZERO, HOOK_CHECK_SECONDS);
    assert_eq!(
        first,
        vec![GuildTaskEvent::Ready {
            task_id: "clear_house".to_string(),
        }]
    );

    let second = hooks.tick(&mut manager, &[], Vec3::ZERO, HOOK_CHECK_SECONDS);
    assert!(second.is_empty());

    // After death/load clear(), the ready task is announced again once.
    hooks.clear();
    let after_clear = hooks.tick(&mut manager, &[], Vec3::ZERO, HOOK_CHECK_SECONDS);
    assert_eq!(
        after_clear,
        vec![GuildTaskEvent::Ready {
            task_id: "clear_house".to_string(),
        }]
    );
    assert!(
        hooks
            .tick(&mut manager, &[], Vec3::ZERO, HOOK_CHECK_SECONDS)
            .is_empty()
    );
}

#[test]
fn tracker_rows_caps_at_three_and_copies_fields() {
    let target_a = 5; // new: DECISIONS 2026-11-23
    let progress_a = 2; // new: DECISIONS 2026-11-23
    let target_b = 1; // data: guild.json tasks
    let target_c = 4; // new: DECISIONS 2026-11-23
    let target_d = 3; // new: DECISIONS 2026-11-23

    let mut manager = manager_with_active(vec![
        fetch_task("t1", "Timber Reserve", "wood", target_a),
        clear_task("t2", "Clear Small House", "house_small"),
        fetch_task("t3", "Rations Delivery", "canned_beans", target_c),
    ]);
    manager.on_item_delivered("wood", progress_a);
    manager.on_poi_cleared("house_small");
    manager
        .board_mut()
        .active
        .push(fetch_task("t4", "Extra Fourth Task", "bandage", target_d));

    let rows = tracker_rows(&manager);
    assert_eq!(
        rows,
        vec![
            TaskRow {
                title: "Timber Reserve".to_string(),
                progress: progress_a,
                target: target_a,
                ready: false,
            },
            TaskRow {
                title: "Clear Small House".to_string(),
                progress: target_b,
                target: target_b,
                ready: true,
            },
            TaskRow {
                title: "Rations Delivery".to_string(),
                progress: 0,
                target: target_c,
                ready: false,
            },
        ]
    );
}
