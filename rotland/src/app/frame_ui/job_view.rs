//! Job Board data from the game state: the Radio tab rows, the accepted names, and the tab a
//! `--job-tab` flag picks.

use game::distress::DistressState;
use rotland_ui::camp_ui::{DistressRow, DistressTabInfo, JobTab};

use crate::app::test_flags::JobTabFlag;

/// The Radio tab snapshot: the offers first, then accepted calls that are no longer offered.
#[allow(dead_code)] // used by R60-07 (Radio tab rows and HUD tracker); tests use it now
pub fn distress_info(d: &DistressState, max_accepted: usize) -> DistressTabInfo {
    let mut rows: Vec<DistressRow> = d
        .offers()
        .iter()
        .map(|c| DistressRow {
            id: c.id.clone(),
            name: c.name.clone(),
            accepted: d.accepted().iter().any(|a| a.id == c.id),
        })
        .collect();
    for a in d.accepted() {
        if !rows.iter().any(|r| r.id == a.id) {
            rows.push(DistressRow { id: a.id.clone(), name: a.name.clone(), accepted: true });
        }
    }
    DistressTabInfo { rows, accepted: d.accepted().len(), max_accepted }
}

/// Names of the accepted calls, in accept order (HUD tracker rows).
#[allow(dead_code)] // used by R60-07 (Radio tab rows and HUD tracker); tests use it now
pub fn distress_names(d: &DistressState) -> Vec<String> {
    d.accepted().iter().map(|c| c.name.clone()).collect()
}

/// Maps the `--job-tab` flag to the tab it names.
pub fn tab_for_flag(flag: JobTabFlag) -> JobTab {
    match flag {
        JobTabFlag::Quick => JobTab::Quick,
        JobTabFlag::Field => JobTab::Field,
        JobTabFlag::Radio => JobTab::Radio,
    }
}
