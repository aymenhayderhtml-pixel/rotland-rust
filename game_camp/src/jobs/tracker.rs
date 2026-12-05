//! One list of HUD rows for all three job sources: bounties, guild tasks and radio distress calls.

use crate::bounties::BountyDef;
use crate::guild::GuildTask;

/// Where a tracker row comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JobSource {
    Bounty,
    Guild,
    Distress,
}

/// Display snapshot of one accepted job for the HUD tracker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobRow {
    pub source: JobSource,
    pub title: String,
    pub progress: u32,
    pub target: u32,
    pub ready: bool,
}

/// Builds the rows in this order: active bounties, active guild tasks, then one row per distress call.
pub fn job_rows(
    bounties: &[BountyDef],
    guild_tasks: &[GuildTask],
    distress_names: &[String],
) -> Vec<JobRow> {
    let bounty_rows = bounties.iter().map(|def| JobRow {
        source: JobSource::Bounty,
        title: def.text.clone(),
        progress: def.progress.max(0) as u32,
        target: def.target.max(0) as u32,
        ready: def.is_done(),
    });
    let guild_rows = guild_tasks.iter().map(|task| JobRow {
        source: JobSource::Guild,
        title: task.title.clone(),
        progress: task.progress,
        target: task.target,
        ready: task.is_done(),
    });
    let distress_rows = distress_names.iter().map(|name| JobRow {
        source: JobSource::Distress,
        title: format!("Rescue {name}"),
        progress: 0,
        target: 1,
        ready: false,
    });
    bounty_rows.chain(guild_rows).chain(distress_rows).collect()
}

/// The first `max` rows (the list is never made longer).
pub fn cap_rows(rows: &[JobRow], max: usize) -> &[JobRow] {
    &rows[..rows.len().min(max)]
}
