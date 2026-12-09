use crate::hub_ui::screen::{HubScreen, HubTab};
use crate::hub_ui::state::HubUiState;

#[test]
fn test_selected_slot_and_moves() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert_eq!(state.selected_slot(), 0);

    state.select_slot(7);
    assert_eq!(state.selected_slot(), 7);

    // Moving the selected slot moves the selection to destination
    state.handle_slot_move(7, 15);
    assert_eq!(state.selected_slot(), 15);

    // Moving an unrelated slot does not alter current selection
    state.handle_slot_move(2, 3);
    assert_eq!(state.selected_slot(), 15);
}

#[test]
fn test_drag_and_drop_state() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert!(!state.is_dragging());
    assert_eq!(state.dragged_slot(), None);

    state.start_drag(5);
    assert!(state.is_dragging());
    assert_eq!(state.dragged_slot(), Some(5));
    assert_eq!(state.selected_slot(), 5);

    // Dropping onto same slot cancels and returns None
    assert_eq!(state.drop_drag(5), None);
    assert!(!state.is_dragging());

    // Starting drag and cancelling
    state.start_drag(2);
    assert!(state.is_dragging());
    state.cancel_drag();
    assert!(!state.is_dragging());
    assert_eq!(state.dragged_slot(), None);

    // Dropping onto different slot returns (from, to) and updates selection
    state.start_drag(3);
    let drop = state.drop_drag(8);
    assert_eq!(drop, Some((3, 8)));
    assert_eq!(state.selected_slot(), 8);
    assert!(!state.is_dragging());
}

#[test]
fn test_split_count_clamps() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert_eq!(state.split_count(), 1);

    state.clamp_split_count(10);
    assert_eq!(state.split_count(), 1);

    state.step_split_up(10);
    assert_eq!(state.split_count(), 2);
    state.step_split_up(10);
    assert_eq!(state.split_count(), 3);

    state.step_split_down();
    assert_eq!(state.split_count(), 2);
    state.step_split_down();
    assert_eq!(state.split_count(), 1);
    state.step_split_down();
    assert_eq!(state.split_count(), 1);

    // Clamping large count down to max
    state.set_split_count(20);
    assert_eq!(state.split_count(), 20);
    state.clamp_split_count(6);
    assert_eq!(state.split_count(), 6);

    state.clamp_split_count(0);
    assert_eq!(state.split_count(), 1);
}

#[test]
fn test_selected_skill_and_stat_labels() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Skills));
    assert_eq!(state.selected_skill(), "combat");
    state.select_skill("medicine");
    assert_eq!(state.selected_skill(), "medicine");
    assert_eq!(crate::hub_ui::skills_tree::format_stat_name("healBonus"), "Medical Healing");
    assert_eq!(crate::hub_ui::skills_tree::format_stat_name("stealthReduce"), "Stealth Cover");
}
