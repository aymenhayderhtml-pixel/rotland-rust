//! Tests for the Journal tab's UI state (V10 P6).

use game::journal::JournalCategory;

use crate::hub_ui::screen::{HubScreen, HubTab};
use crate::hub_ui::state::HubUiState;

#[test]
fn journal_tab_is_in_the_hub() {
    assert_eq!(HubTab::Journal.title(), "Journal");
    assert_eq!(HubTab::Journal.tab_name(), "Journal");
    assert!(HubTab::ALL.contains(&HubTab::Journal));
}

#[test]
fn journal_starts_on_zombies() {
    let state = HubUiState::new(HubScreen::Tab(HubTab::Journal));
    assert_eq!(state.journal_category(), JournalCategory::Zombies);
    assert_eq!(state.journal_index, 0);
}

#[test]
fn changing_page_resets_the_selected_entry() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Journal));
    state.select_journal_entry(3, 5);
    assert_eq!(state.journal_index, 3);
    state.select_journal_category(JournalCategory::Ores);
    assert_eq!(state.journal_category(), JournalCategory::Ores);
    assert_eq!(state.journal_index, 0);
}

#[test]
fn selecting_an_entry_stays_inside_the_list() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Journal));
    state.select_journal_entry(9, 4);
    assert_eq!(state.journal_index, 3);
    state.select_journal_entry(0, 0);
    assert_eq!(state.journal_index, 0);
}
