//! Unit tests for `--hit-feel=fight|gun|horde20` flag parsing (R55-01).

use engine::EngineArgs;

use super::{HitFeelFlag, TestFlags, HIT_FEEL_FLAG_NAMES};

fn make_args(raw: &[&str]) -> EngineArgs {
    EngineArgs::parse(raw.iter().map(|s| (*s).to_string()).collect())
}

#[test]
fn hit_feel_flag_round_trip_and_unknown() {
    let names: Vec<&str> = HIT_FEEL_FLAG_NAMES.split('|').collect();
    assert_eq!(names, ["fight", "gun", "horde20"]);
    for (raw, want) in [
        ("fight", HitFeelFlag::Fight),
        ("gun", HitFeelFlag::Gun),
        ("horde20", HitFeelFlag::Horde20),
    ] {
        assert_eq!(HitFeelFlag::parse(raw), Some(want));
        assert_eq!(HitFeelFlag::parse(&format!(" {} ", raw.to_ascii_uppercase())), Some(want));
        assert_eq!(want.key(), raw);
    }
    assert_eq!(HitFeelFlag::parse("bogus"), None);
    assert_eq!(HitFeelFlag::parse(""), None);
}

#[test]
fn hit_feel_flag_from_args_parses_and_ignores_bad() {
    let ok = TestFlags::from_args(&make_args(&["rotland", "--hit-feel=horde20"]));
    assert_eq!(ok.hit_feel, Some(HitFeelFlag::Horde20));

    let bad = TestFlags::from_args(&make_args(&["rotland", "--hit-feel=bad"]));
    assert_eq!(bad.hit_feel, None);

    let none = TestFlags::from_args(&make_args(&["rotland"]));
    assert_eq!(none.hit_feel, None);
}
