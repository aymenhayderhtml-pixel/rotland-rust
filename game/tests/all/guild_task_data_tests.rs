use game::guild::task_hooks::{
    GuildTaskEvent, GuildTaskHookConfig, GuildTaskHooks, HandIn, NamedPlace,
};
use game::guild::{GuildManager, GuildTaskKind};
use glam::Vec3;

use crate::guild_task_hook_tests::{
    default_hook_config, manager_with_active, HAND_IN_RADIUS, HOOK_CHECK_SECONDS, PLACE_RADIUS,
};

#[test]
fn data_tasks_from_repo_roll_all_kinds_and_hooks_handle_each() {
    let initial_seed = 1; // new: DECISIONS 2026-11-23
    let max_seed = 40; // new: DECISIONS 2026-11-23
    let day = 1; // new: DECISIONS 2026-11-23
    let hour = 7.0; // new: DECISIONS 2026-11-23

    let mut sample_kill = None;
    let mut sample_fetch = None;
    let mut sample_explore = None;
    let mut sample_clear = None;

    for seed in initial_seed..=max_seed {
        let mut rolled =
            GuildManager::from_repo(seed).expect("load guild manager from data/guild.json");
        rolled.refresh_morning(day, hour, None);
        assert!(!rolled.board().offered().is_empty());

        for task in rolled.board().offered() {
            match &task.kind {
                GuildTaskKind::Kill { .. } if sample_kill.is_none() => {
                    sample_kill = Some(task.clone());
                }
                GuildTaskKind::Fetch { .. } if sample_fetch.is_none() => {
                    sample_fetch = Some(task.clone());
                }
                GuildTaskKind::Explore { .. } if sample_explore.is_none() => {
                    sample_explore = Some(task.clone());
                }
                GuildTaskKind::Clear { .. } if sample_clear.is_none() => {
                    sample_clear = Some(task.clone());
                }
                _ => {}
            }
        }

        if sample_kill.is_some()
            && sample_fetch.is_some()
            && sample_explore.is_some()
            && sample_clear.is_some()
        {
            break;
        }
    }

    let kill_task = sample_kill.expect("data/guild.json must roll a kill task");
    let fetch_task = sample_fetch.expect("data/guild.json must roll a fetch task");
    let explore_task = sample_explore.expect("data/guild.json must roll an explore task");
    let clear_task = sample_clear.expect("data/guild.json must roll a clear task");

    let cfg = default_hook_config();
    let origin = Vec3::ZERO;

    // Kill task finished via manager.on_kill -> hooks emit Ready.
    let mut kill_mgr = manager_with_active(vec![kill_task.clone()]);
    let mut hooks = GuildTaskHooks::new(cfg.clone());
    if let GuildTaskKind::Kill {
        zombie_type,
        in_city,
    } = &kill_task.kind
    {
        let kind_str = zombie_type.as_deref().unwrap_or("walker");
        for _ in 0..kill_task.target {
            kill_mgr.on_kill(kind_str, *in_city);
        }
    }
    assert_eq!(
        hooks.tick(&mut kill_mgr, &[], origin, HOOK_CHECK_SECONDS),
        vec![GuildTaskEvent::Ready {
            task_id: kill_task.id,
        }]
    );

    // Fetch task finished via plan_hand_in + apply_hand_in -> Progress + Ready.
    let mut fetch_mgr = manager_with_active(vec![fetch_task.clone()]);
    let mut hooks = GuildTaskHooks::new(cfg.clone());
    let fetch_item = match &fetch_task.kind {
        GuildTaskKind::Fetch { item_id } => item_id.clone(),
        _ => unreachable!(),
    };
    let plan = hooks.plan_hand_in(
        &fetch_mgr,
        |id| if id == fetch_item { fetch_task.target } else { 0 },
        origin,
        origin,
    );
    assert_eq!(
        plan,
        vec![HandIn {
            task_id: fetch_task.id.clone(),
            item_id: fetch_item,
            count: fetch_task.target,
        }]
    );
    assert_eq!(
        hooks.apply_hand_in(&mut fetch_mgr, &plan),
        vec![
            GuildTaskEvent::Progress {
                task_id: fetch_task.id.clone(),
                progress: fetch_task.target,
                target: fetch_task.target,
            },
            GuildTaskEvent::Ready {
                task_id: fetch_task.id,
            },
        ]
    );

    // Explore task finished via tick within place_radius -> Progress + Ready.
    let mut explore_mgr = manager_with_active(vec![explore_task.clone()]);
    let mut hooks = GuildTaskHooks::new(cfg.clone());
    let place_name = match &explore_task.kind {
        GuildTaskKind::Explore { place_name } => place_name.clone(),
        _ => unreachable!(),
    };
    let places = [NamedPlace {
        name: &place_name,
        position: origin,
    }];
    assert_eq!(
        hooks.tick(&mut explore_mgr, &places, origin, HOOK_CHECK_SECONDS),
        vec![
            GuildTaskEvent::Progress {
                task_id: explore_task.id.clone(),
                progress: explore_task.target,
                target: explore_task.target,
            },
            GuildTaskEvent::Ready {
                task_id: explore_task.id,
            },
        ]
    );

    // Clear task finished via manager.on_poi_cleared -> hooks emit Ready.
    let mut clear_mgr = manager_with_active(vec![clear_task.clone()]);
    let mut hooks = GuildTaskHooks::new(cfg);
    let poi_id = match &clear_task.kind {
        GuildTaskKind::Clear { poi_id } => poi_id.clone(),
        _ => unreachable!(),
    };
    clear_mgr.on_poi_cleared(&poi_id);
    assert_eq!(
        hooks.tick(&mut clear_mgr, &[], origin, HOOK_CHECK_SECONDS),
        vec![GuildTaskEvent::Ready {
            task_id: clear_task.id,
        }]
    );
}

#[test]
fn config_from_repo_loads_hook_check_seconds() {
    let cfg = GuildTaskHookConfig::from_repo().expect("load hook config from data/guild.json");
    assert!((cfg.hand_in_radius - HAND_IN_RADIUS).abs() < f32::EPSILON);
    assert!((cfg.place_radius - PLACE_RADIUS).abs() < f32::EPSILON);
    assert!((cfg.hook_check_seconds - HOOK_CHECK_SECONDS).abs() < f32::EPSILON);
}

#[test]
fn config_from_json_reads_keys_and_ignores_others() {
    let json = r#"{
        "reset_hour": 6.0,
        "max_active": 3,
        "hand_in_radius": 8.5,
        "place_radius": 15.0,
        "hook_check_seconds": 0.25,
        "ranks": []
    }"#;
    let cfg = GuildTaskHookConfig::from_json(json).expect("parse custom hook config");
    let expected_hand_in = 8.5_f32; // new: DECISIONS 2026-11-23
    let expected_place = 15.0_f32; // new: DECISIONS 2026-11-23
    let expected_interval = 0.25_f32; // new: DECISIONS 2026-11-23
    assert!((cfg.hand_in_radius - expected_hand_in).abs() < f32::EPSILON);
    assert!((cfg.place_radius - expected_place).abs() < f32::EPSILON);
    assert!((cfg.hook_check_seconds - expected_interval).abs() < f32::EPSILON);
}
