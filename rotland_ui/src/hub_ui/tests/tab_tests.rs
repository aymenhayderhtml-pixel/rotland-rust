use crate::camp_ui::JobTab;
use crate::hub_ui::draw_bounties::{hub_tab_allows_action, HubJobAction};
use crate::hub_ui::screen::{HubScreen, HubTab};
use crate::hub_ui::state::HubUiState;

#[test]
fn test_tab_order_and_wrap() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert_eq!(state.tab(), HubTab::Bag);

    // Forward cycle (TabOrder: Profile, Bag, Skills, Jobs, Map, Journal, Settings)
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Skills);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Bounties);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Map);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Journal);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Settings);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Profile);
    state.next_tab();
    assert_eq!(state.tab(), HubTab::Bag);

    // Backward cycle
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Profile);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Settings);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Journal);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Map);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Bounties);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Skills);
    state.prev_tab();
    assert_eq!(state.tab(), HubTab::Bag);
}

#[test]
fn job_hub_tab_label_is_jobs_j() {
    assert_eq!(HubTab::Bounties.tab_name(), "Jobs (J)");
    assert_eq!(HubTab::Bounties.title(), "Jobs");
}

#[test]
fn job_hub_tab_order_unchanged() {
    assert_eq!(
        HubTab::ALL,
        [
            HubTab::Profile,
            HubTab::Bag,
            HubTab::Skills,
            HubTab::Bounties,
            HubTab::Map,
            HubTab::Journal,
            HubTab::Settings,
        ]
    );
}

#[test]
fn job_hub_quick_and_field_have_no_actions() {
    for tab in [JobTab::Quick, JobTab::Field] {
        for action in [HubJobAction::Accept, HubJobAction::Abandon] {
            assert!(!hub_tab_allows_action(tab, action), "{tab:?} must be read-only");
        }
    }
}

#[test]
fn job_hub_radio_accept_is_allowed() {
    assert!(hub_tab_allows_action(JobTab::Radio, HubJobAction::Accept));
    assert!(hub_tab_allows_action(JobTab::Radio, HubJobAction::Abandon));
}

#[test]
fn test_switch_tab_resets_drag_and_status() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    state.start_drag(4);
    state.set_status("Testing error message");
    assert!(state.is_dragging());
    assert_eq!(state.status(), "Testing error message");

    state.set_tab(HubTab::Skills);
    assert_eq!(state.tab(), HubTab::Skills);
    assert_eq!(state.screen(), HubScreen::Tab(HubTab::Skills));
    assert!(!state.is_dragging());
    assert!(state.status().is_empty());
}

#[test]
fn job_fix_hub_jobs_tab_remembers_its_sub_tab_in_state() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bounties));
    assert_eq!(state.job_tab, JobTab::Quick);
    state.job_tab = JobTab::Radio;
    assert_eq!(state.job_tab, JobTab::Radio);
}
