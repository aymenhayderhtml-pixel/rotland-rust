//! Pure logic tests for the Job Board screen: tab names, Radio tab counts, guild column count.

use super::radio_ui::{accepted_header, can_accept, full_text};
use super::tabs::{DistressRow, DistressTabInfo, JobTab};
use crate::camp_ui::draw::guild::GUILD_COLUMNS;
use crate::camp_ui::state::CampUiState;

fn row(id: &str, accepted: bool) -> DistressRow {
    DistressRow {
        id: id.to_string(),
        name: format!("Call {id}"),
        accepted,
    }
}

fn info(rows: Vec<DistressRow>, accepted: usize) -> DistressTabInfo {
    DistressTabInfo {
        rows,
        accepted,
        max_accepted: 3,
    }
}

#[test]
fn job_board_ui_tab_labels_are_the_three_names() {
    assert_eq!(JobTab::ALL.len(), 3);
    assert_eq!(JobTab::Quick.label(), "Quick Bounties");
    assert_eq!(JobTab::Field.label(), "Field Contracts");
    assert_eq!(JobTab::Radio.label(), "Radio Distress");
}

#[test]
fn job_board_ui_default_tab_is_quick_bounties() {
    assert_eq!(JobTab::default(), JobTab::Quick);
    assert_eq!(CampUiState::default().job_tab, JobTab::Quick);
}

#[test]
fn job_board_ui_distress_info_counts_accepted() {
    let rows = vec![row("a", true), row("b", true), row("c", false)];
    let board = info(rows, 2);
    assert_eq!(board.rows.iter().filter(|r| r.accepted).count(), 2);
    assert_eq!(board.accepted, 2);
    assert_eq!(accepted_header(&board), "Accepted 2 of 3");
    assert!(can_accept(&board));
}

#[test]
fn job_board_ui_full_board_blocks_accept() {
    let board = info(vec![row("a", true), row("b", true), row("c", true)], 3);
    assert!(!can_accept(&board));
    assert_eq!(full_text(&board), "Full: 3 of 3");
}

#[test]
fn job_board_ui_guild_screen_has_no_task_column() {
    // The Guild screen has two columns (recruits, shop); tasks moved to Field Contracts.
    assert_eq!(GUILD_COLUMNS, 2);
}
