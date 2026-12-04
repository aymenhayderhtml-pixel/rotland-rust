//! Unit tests for `--broken-loops=<name>` parsing.

use engine::EngineArgs;
use game::MapMarkerKind;

use super::broken_loops::BrokenLoopFlag;
use super::TestFlags;

fn make_args(raw: &[&str]) -> EngineArgs {
    EngineArgs::parse(raw.iter().map(|s| (*s).to_string()).collect())
}

#[test]
fn broken_loop_names_round_trip() {
    for flag in [
        BrokenLoopFlag::Bounty,
        BrokenLoopFlag::Water,
        BrokenLoopFlag::Cars,
        BrokenLoopFlag::Ammo,
        BrokenLoopFlag::Pins,
    ] {
        assert_eq!(BrokenLoopFlag::parse(flag.key()), Some(flag));
    }
}

#[test]
fn broken_loop_parse_is_case_insensitive_and_rejects_unknown() {
    assert_eq!(BrokenLoopFlag::parse("Water"), Some(BrokenLoopFlag::Water));
    assert_eq!(BrokenLoopFlag::parse("BOGUS"), None);
    assert_eq!(BrokenLoopFlag::parse(""), None);
}

#[test]
fn broken_loops_flag_parses_from_args() {
    let flags = TestFlags::from_args(&make_args(&["--broken-loops=ammo"]));
    assert_eq!(flags.broken_loop, Some(BrokenLoopFlag::Ammo));
}

#[test]
fn broken_loops_flag_bad_name_is_none_without_panic() {
    let flags = TestFlags::from_args(&make_args(&["--broken-loops=bad"]));
    assert_eq!(flags.broken_loop, None);
}

#[test]
fn broken_loops_flag_absent_is_none() {
    let flags = TestFlags::from_args(&make_args(&[]));
    assert_eq!(flags.broken_loop, None);
}

#[test]
fn car_marker_is_distinct_from_death() {
    assert_ne!(MapMarkerKind::Car, MapMarkerKind::Death);
}
