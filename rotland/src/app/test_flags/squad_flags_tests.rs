//! Unit tests for the R59-04 squad and pen flags: parsers, camp pose names and flag reading.

use engine::EngineArgs;

use super::camp_pose::{CampPose, CAMP_POSE_FLAG_NAMES};
use super::squad_flags::{parse_hp_frac, parse_pen_run, PenAnimal, PEN_RUN_NAMES};
use super::TestFlags;

#[test]
fn squad_flag_parse_hp_accepts_unit_range_only() {
    assert_eq!(parse_hp_frac("0"), Some(0.0));
    assert_eq!(parse_hp_frac("0.4"), Some(0.4));
    assert_eq!(parse_hp_frac("1"), Some(1.0));
    assert_eq!(parse_hp_frac("-0.1"), None);
    assert_eq!(parse_hp_frac("1.5"), None);
    assert_eq!(parse_hp_frac("x"), None);
}

#[test]
fn squad_flag_parse_pen_run_any_case() {
    assert_eq!(parse_pen_run("Horse"), Some(PenAnimal::Horse));
    assert_eq!(parse_pen_run("DOG"), Some(PenAnimal::Dog));
    assert_eq!(parse_pen_run("cat"), None);
    assert_eq!(PEN_RUN_NAMES, "horse|dog");
}

#[test]
fn squad_flag_camp_pose_names_stable_and_kennel() {
    assert_eq!(CampPose::parse("stable"), Some(CampPose::Stable));
    assert_eq!(CampPose::parse("Kennel"), Some(CampPose::Kennel));
    assert_eq!(CampPose::Stable.key(), "stable");
    assert_eq!(CampPose::Kennel.key(), "kennel");
    assert!(CampPose::Stable.is_pen() && CampPose::Kennel.is_pen());
    assert!(!CampPose::Tower.is_pen());
    assert!(CAMP_POSE_FLAG_NAMES.ends_with("|stable|kennel"));
    // Old names keep their meaning
    assert_eq!(CampPose::parse("north"), Some(CampPose::North));
    assert_eq!(CampPose::parse("tower"), Some(CampPose::Tower));
    assert_eq!(CampPose::parse("cat"), None);
}

#[test]
fn squad_flag_from_args_parses_all_new_flags() {
    let args = EngineArgs::parse(vec![
        "rotland".into(),
        "--horse-hp-frac=0.4".into(),
        "--dog-hp-frac=0.5".into(),
        "--downed-recruit".into(),
        "--pen-run=dog".into(),
    ]);
    let flags = TestFlags::from_args(&args);
    assert_eq!(flags.horse_hp_frac, Some(0.4));
    assert_eq!(flags.dog_hp_frac, Some(0.5));
    assert!(flags.downed_recruit);
    assert_eq!(flags.pen_run, Some(PenAnimal::Dog));
    let state = flags.pen_run_state.expect("pen run judge");
    assert_eq!(state.animal, PenAnimal::Dog);
    assert!(!state.is_done());

    let none = TestFlags::from_args(&EngineArgs::parse(vec!["rotland".into()]));
    assert_eq!(none.horse_hp_frac, None);
    assert!(!none.downed_recruit);
    assert!(none.pen_run_state.is_none());
}
