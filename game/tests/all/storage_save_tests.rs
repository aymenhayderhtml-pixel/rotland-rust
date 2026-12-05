//! R61-02: saddlebag and boat hold rules, config and optional saves.

use game::horses::bags::{SaddlebagConfig, can_open};
use game::horses::care::{CareConfig, HorseCare};
use game::boats::hold::{HoldConfig, can_open_hold};

#[test]
fn storage_save_saddlebag_config_reads_json() {
    let cfg = CareConfig::from_repo().expect("data/horse_care.json loads");
    let bags = SaddlebagConfig::from_care(&cfg);
    assert_eq!(bags.slots, 6);
    assert_eq!(bags.max_weight, 30.0);
}

#[test]
fn storage_save_saddlebag_config_rejects_zero_slots() {
    let cfg = CareConfig {
        saddlebag_slots: 0,
        ..CareConfig::default()
    };
    assert!(cfg.validate().is_err());
}

#[test]
fn storage_save_can_open_needs_saddle_and_stop() {
    let saddled = HorseCare {
        saddled: true,
        ..HorseCare::default()
    };
    let bare = HorseCare::default();
    assert!(can_open(&saddled, true), "saddled and stopped opens");
    assert!(!can_open(&bare, true), "not saddled stays shut");
    assert!(!can_open(&saddled, false), "moving stays shut");
    assert!(!can_open(&bare, false), "both wrong stays shut");
}

#[test]
fn storage_save_hold_reads_motor_json() {
    let text = std::fs::read_to_string(paths::repo_path("data/motor_boat.json"))
        .expect("data/motor_boat.json loads");
    let cfg = HoldConfig::from_motor_json(&text).expect("hold keys are there");
    assert_eq!(cfg.slots, 8);
    assert_eq!(cfg.max_weight, 60.0);
}

#[test]
fn storage_save_hold_missing_keys_is_error() {
    assert!(HoldConfig::from_motor_json("{}").is_err());
}

#[test]
fn storage_save_can_open_hold_rules() {
    assert!(can_open_hold(1.0, 2.5, false), "near, not riding opens");
    assert!(!can_open_hold(5.0, 2.5, false), "far stays shut");
    assert!(!can_open_hold(1.0, 2.5, true), "riding stays shut");
}
