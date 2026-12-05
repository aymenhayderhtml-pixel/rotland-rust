//! HUD job tracker rows: bounties, guild tasks and distress calls in one capped list.

use game::bounties::BountyDef;
use game::guild::{GuildReward, GuildTask, GuildTaskKind};
use game::jobs::{JobRow, JobSource, TrackerConfig, cap_rows, job_rows};

fn bounty(text: &str, progress: i32, target: i32) -> BountyDef {
    BountyDef {
        id: format!("b_{text}"),
        text: text.to_string(),
        progress,
        target,
        ..BountyDef::default()
    }
}

fn guild_task(title: &str, progress: u32, target: u32) -> GuildTask {
    let reward = GuildReward { dollars: 0, reputation: 0, item: None };
    let mut task = GuildTask::new(format!("g_{title}"), title, GuildTaskKind::Kill { zombie_type: None, in_city: false }, target, reward);
    task.progress = progress;
    task
}

fn dummy_row(i: u32) -> JobRow {
    JobRow {
        source: JobSource::Bounty,
        title: format!("row {i}"),
        progress: 0,
        target: 1,
        ready: false,
    }
}

#[test]
fn job_tracker_rows_order_is_bounty_guild_distress() {
    let bounties = [bounty("Clear 2 houses", 0, 2)];
    let tasks = [guild_task("Timber Reserve", 1, 5)];
    let distress = ["Ellen".to_string()];
    let rows = job_rows(&bounties, &tasks, &distress);
    let sources: Vec<JobSource> = rows.iter().map(|r| r.source).collect();
    assert_eq!(sources, vec![JobSource::Bounty, JobSource::Guild, JobSource::Distress]);
    assert_eq!(rows[0].title, "Clear 2 houses");
    assert_eq!(rows[1].title, "Timber Reserve");
}

#[test]
fn job_tracker_done_bounty_is_ready() {
    let bounties = [bounty("Done one", 2, 2), bounty("Half", 1, 2)];
    let rows = job_rows(&bounties, &[], &[]);
    assert!(rows[0].ready);
    assert_eq!((rows[0].progress, rows[0].target), (2, 2));
    assert!(!rows[1].ready);
    assert_eq!((rows[1].progress, rows[1].target), (1, 2));
}

#[test]
fn job_tracker_distress_row_title_and_target() {
    let rows = job_rows(&[], &[], &["Mill Road".to_string()]);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].source, JobSource::Distress);
    assert_eq!(rows[0].title, "Rescue Mill Road");
    assert_eq!((rows[0].progress, rows[0].target), (0, 1));
    assert!(!rows[0].ready);
}

#[test]
fn job_tracker_cap_is_four_by_default() {
    let rows: Vec<JobRow> = (0..10).map(dummy_row).collect();
    let max = TrackerConfig::default().max_rows;
    assert_eq!(max, 4);
    let shown = cap_rows(&rows, max);
    assert_eq!(shown.len(), 4);
    assert_eq!(shown[3].title, "row 3");
}

#[test]
fn job_tracker_cap_never_grows_list() {
    let rows: Vec<JobRow> = (0..3).map(dummy_row).collect();
    assert_eq!(cap_rows(&rows, 20).len(), 3);
}

#[test]
fn job_tracker_empty_when_no_jobs() {
    let rows = job_rows(&[], &[], &[]);
    assert!(rows.is_empty());
    assert!(cap_rows(&rows, 4).is_empty());
}

#[test]
fn job_tracker_config_defaults_without_keys() {
    let cfg = TrackerConfig::from_json("{}").expect("empty object parses");
    assert_eq!(cfg.max_rows, 4);
    let custom = TrackerConfig::from_json(r#"{"trackerMaxRows": 6}"#).expect("key parses");
    assert_eq!(custom.max_rows, 6);
}
