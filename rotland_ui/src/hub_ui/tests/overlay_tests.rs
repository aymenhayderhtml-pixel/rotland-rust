use crate::hub_ui::screen::{HubScreen, HubTab};
use crate::hub_ui::state::{HubUiState, LEVEL_UP_BANNER_DURATION, XP_TOAST_LIFETIME};

#[test]
fn test_level_up_banner() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert!(state.level_up_banner.is_none());

    state.trigger_level_up("Combat", 2);
    let banner = state.level_up_banner.as_ref().expect("banner must exist");
    assert_eq!(banner.text, "COMBAT LEVEL 2");
    assert!((banner.time_left - LEVEL_UP_BANNER_DURATION).abs() < 1e-4);

    state.update_overlays(1.0);
    assert!((state.level_up_banner.as_ref().unwrap().time_left - 1.5).abs() < 1e-4);

    // Second level-up replaces existing banner and resets duration
    state.trigger_level_up("Agility", 3);
    assert_eq!(state.pending_level_ups.len(), 2);
    let banner2 = state.level_up_banner.as_ref().expect("banner must exist");
    assert_eq!(banner2.text, "AGILITY LEVEL 3");
    assert!((banner2.time_left - LEVEL_UP_BANNER_DURATION).abs() < 1e-4);

    // Expiration after remaining time
    state.update_overlays(2.6);
    assert!(state.level_up_banner.is_none());
}

#[test]
fn test_xp_toast_stack_merging_and_expiration() {
    let mut state = HubUiState::new(HubScreen::Tab(HubTab::Bag));
    assert!(state.xp_toasts.is_empty());

    state.add_xp_toast("combat", "Combat", 25.0);
    assert_eq!(state.xp_toasts.len(), 1);
    assert_eq!(state.xp_toasts[0].skill_name, "Combat");
    assert_eq!(state.xp_toasts[0].amount, 25.0);
    assert_eq!(state.xp_toasts[0].age, 0.0);

    state.update_overlays(0.5);
    assert!((state.xp_toasts[0].age - 0.5).abs() < 1e-4);

    // Merges because age (0.5s) is within XP_TOAST_MERGE_WINDOW (1.0s)
    state.add_xp_toast("combat", "Combat", 15.0);
    assert_eq!(state.xp_toasts.len(), 1);
    assert_eq!(state.xp_toasts[0].amount, 40.0);
    assert_eq!(state.xp_toasts[0].age, 0.0);

    // Adding different skill creates new row
    state.add_xp_toast("survival", "Survival", 10.0);
    assert_eq!(state.xp_toasts.len(), 2);
    assert_eq!(state.xp_toasts[1].skill_name, "Survival");
    assert_eq!(state.xp_toasts[1].amount, 10.0);

    // Advancing past XP_TOAST_LIFETIME (1.5s) expires all
    state.update_overlays(XP_TOAST_LIFETIME + 0.1);
    assert!(state.xp_toasts.is_empty());
}
