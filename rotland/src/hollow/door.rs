//! The Hollow's sealed door rule: it opens only with the keycard AND enough mystery fragments.

use super::config::HollowConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorCheck {
    Open,
    /// No keycard: the door refuses outright.
    NoKeycard,
    /// Keycard in hand but too few fragments found.
    MissingFragments,
}

/// The door rule. Pure: the caller counts the keycard and the fragments.
pub fn door_check(has_keycard: bool, fragments: usize, needed: usize) -> DoorCheck {
    if !has_keycard {
        DoorCheck::NoKeycard
    } else if fragments < needed {
        DoorCheck::MissingFragments
    } else {
        DoorCheck::Open
    }
}

/// The line E shows at the door, or None when the door opens.
pub fn door_message(check: DoorCheck, cfg: &HollowConfig) -> Option<&str> {
    match check {
        DoorCheck::Open => None,
        DoorCheck::NoKeycard => Some(&cfg.door_no_keycard),
        DoorCheck::MissingFragments => Some(&cfg.door_missing),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> HollowConfig {
        HollowConfig::from_repo().expect("data/hollow.json")
    }

    #[test]
    fn keycard_and_enough_fragments_open() {
        let needed = cfg().fragments_needed;
        assert_eq!(door_check(true, needed, needed), DoorCheck::Open);
        assert_eq!(door_check(true, needed + 5, needed), DoorCheck::Open);
    }

    #[test]
    fn one_short_of_fragments_is_refused() {
        let needed = cfg().fragments_needed;
        assert_eq!(door_check(true, needed - 1, needed), DoorCheck::MissingFragments);
        assert_eq!(door_check(true, 0, needed), DoorCheck::MissingFragments);
    }

    #[test]
    fn no_keycard_refuses_even_with_all_fragments() {
        let needed = cfg().fragments_needed;
        assert_eq!(door_check(false, 24, needed), DoorCheck::NoKeycard);
    }

    #[test]
    fn messages_match_the_refusal() {
        let c = cfg();
        assert_eq!(door_message(DoorCheck::Open, &c), None);
        assert_eq!(door_message(DoorCheck::NoKeycard, &c), Some("It will not open."));
        assert_eq!(door_message(DoorCheck::MissingFragments, &c), Some("Something is missing."));
    }
}
