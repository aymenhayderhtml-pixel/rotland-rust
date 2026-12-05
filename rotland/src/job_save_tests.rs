//! Old-save test for the job board (R60-09): a save written before R60 (no `distress` key)
//! keeps every bounty, guild task and rescued survivor, and the tracker shows them.

use std::sync::Arc;

use game::guild::GuildTask;
use game::jobs::{cap_rows, job_rows, JobSource, TrackerConfig};
use game::rescue::{RescueConfig, RescueState};
use game::rescue_place::RescueSpot;
use game::ItemRegistry;
use glam::Vec3;
use save::SaveFile;

use crate::camp::Camp;
use crate::rescue_play::save_rescued_ids;

fn camp() -> Camp {
    let items = Arc::new(ItemRegistry::from_repo().unwrap());
    Camp::new(7, items).unwrap()
}

fn spot(i: usize) -> RescueSpot {
    RescueSpot {
        id: format!("spot_{i}"),
        poi_id: "house_small".into(),
        building_id: format!("building_{i}"),
        name: format!("Survivor {i}"),
        role: game::guild::RecruitRole::Fighter,
        level: 1,
        daily_wage: 0,
        max_health: 100,
        position: Vec3::new(i as f32, 0.0, 2.0),
        yaw: 0.0,
    }
}

/// Rescue state with four spots, where `spot_1` is already rescued.
fn rescue_with_one_rescued() -> RescueState {
    let config = RescueConfig::from_repo().unwrap();
    let mut state = RescueState::new(config, (0..4).map(spot).collect());
    state.restore_rescued(&["spot_1".to_string()]);
    state
}

/// Builds the file an OLD game would have written: one active bounty, one active guild task,
/// `rescued_ids` inside the `guild` entry, and no `distress` key.
fn old_save_file() -> (SaveFile, String, String) {
    let mut camp = camp();
    camp.tick(1, 12.0);
    let bounty_id = camp.bounties.offered().first().expect("a bounty is offered").id.clone();
    camp.bounties.accept(&bounty_id).expect("bounty accepted");
    let task_id: String = camp.guild.manager().board().offered().first().expect("a guild task is offered").id.clone();
    let task: GuildTask = camp.guild.accept_task(&task_id).expect("guild task accepted");
    let mut file = SaveFile::new();
    camp.save_into(&mut file.systems);
    file.systems.extra.remove("distress");
    save_rescued_ids(Some(&rescue_with_one_rescued()), &mut file);
    (file, bounty_id, task.id)
}

#[test]
fn job_save_old_save_keeps_bounty_guild_and_rescued() {
    let (file, bounty_id, task_id) = old_save_file();
    // Round trip through the text form a real save file uses.
    let text = file.to_json_pretty().expect("save writes");
    let file = SaveFile::from_json_str(&text).expect("save reads");
    assert!(!file.systems.extra.contains_key("distress"));

    let mut loaded = camp();
    let warnings = loaded.load_from(&file.systems);
    assert!(warnings.is_empty(), "old save loads with no warning: {warnings:?}");
    assert_eq!(loaded.bounties.active().len(), 1);
    assert_eq!(loaded.bounties.active()[0].id, bounty_id);
    assert_eq!(loaded.guild.manager().board().active().len(), 1);
    assert_eq!(loaded.guild.manager().board().active()[0].id, task_id);
    assert!(loaded.distress.offers().is_empty());
    assert!(loaded.distress.accepted().is_empty());

    let ids: Vec<String> = file.systems.extra["guild"]["rescued_ids"]
        .as_array()
        .expect("rescued_ids is a list")
        .iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let mut rescue = RescueState::new(RescueConfig::from_repo().unwrap(), (0..4).map(spot).collect());
    rescue.restore_rescued(&ids);
    assert!(rescue.is_rescued("spot_1"));
    assert!(!rescue.is_rescued("spot_0"));
}

#[test]
fn job_save_tracker_shows_two_rows_under_the_cap() {
    let (file, _, _) = old_save_file();
    let mut loaded = camp();
    loaded.load_from(&file.systems);
    let rows = job_rows(loaded.bounties.active(), loaded.guild.manager().board().active(), &[]);
    assert_eq!(rows.len(), 2, "one bounty row and one guild row");
    assert_eq!(rows[0].source, JobSource::Bounty);
    assert_eq!(rows[1].source, JobSource::Guild);
    let max = TrackerConfig::from_repo().unwrap().max_rows;
    assert_eq!(max, 4);
    assert_eq!(cap_rows(&rows, max).len(), 2);
}

#[test]
fn job_save_resave_keeps_rescued_ids_in_guild_entry() {
    let (file, bounty_id, task_id) = old_save_file();
    let mut loaded = camp();
    loaded.load_from(&file.systems);
    let mut again = SaveFile::new();
    loaded.save_into(&mut again.systems);
    save_rescued_ids(Some(&rescue_with_one_rescued()), &mut again);
    let guild = &again.systems.extra["guild"];
    let ids = guild["rescued_ids"].as_array().expect("rescued_ids survives a re-save");
    assert!(ids.iter().any(|v| v.as_str() == Some("spot_1")));
    assert_eq!(again.systems.extra["bounties"]["active"][0]["id"].as_str(), Some(bounty_id.as_str()));
    assert!(guild["active_tasks"].as_array().is_some_and(|t| t.iter().any(|v| v["id"].as_str() == Some(task_id.as_str()))));
}
