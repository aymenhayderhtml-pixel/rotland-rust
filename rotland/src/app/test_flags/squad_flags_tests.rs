//! Unit tests for the R59-04 squad and pen flags: parsers, camp pose names and flag reading.


use super::camp_pose::CampPose;
use super::squad_flags::{parse_hp_frac, parse_pen_run, PenAnimal};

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
}

#[test]
fn squad_flag_camp_pose_names_stable_and_kennel() {
    assert_eq!(CampPose::parse("stable"), Some(CampPose::Stable));
    assert_eq!(CampPose::parse("Kennel"), Some(CampPose::Kennel));
    assert_eq!(CampPose::Stable.key(), "stable");
    assert_eq!(CampPose::Kennel.key(), "kennel");
    assert!(CampPose::Stable.is_pen() && CampPose::Kennel.is_pen());
    assert!(!CampPose::Tower.is_pen());
    // Old names keep their meaning
    assert_eq!(CampPose::parse("north"), Some(CampPose::North));
    assert_eq!(CampPose::parse("tower"), Some(CampPose::Tower));
    assert_eq!(CampPose::parse("cat"), None);
}
