//! The Hollow's play state (W6-HOLLOW-LITE): the sealed door in the deepest mine hall and the heart.
//! Pure: the caller passes the keycard and fragment counts, and reads the messages and the fade.

use game::mystery::MysteryState;
use serde::{Deserialize, Serialize};

use super::config::HollowConfig;
use super::door::{door_check, door_message, DoorCheck};
use super::heart::{reach, HeartFade};

/// What E at the door did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoorAction {
    /// The door just opened (the caller removes its collider and hides it).
    Opened,
    /// Already open: nothing to show.
    AlreadyOpen,
    /// Refused: show this line.
    Refused(String),
}

/// The Hollow's saved and running state. `opened` is saved with serde defaults.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HollowPlay {
    pub opened: bool,
    /// Set once the heart was touched; the white fade runs from there.
    pub heart_touched: bool,
    /// The ending choice was opened after the fade (once per game).
    pub ending_offered: bool,
    #[serde(skip)]
    pub fade: HeartFade,
}

impl HollowPlay {
    /// E at the sealed door. `fragments` is the count of mystery fragments found.
    pub fn try_door(&mut self, cfg: &HollowConfig, has_keycard: bool, fragments: usize) -> DoorAction {
        if self.opened {
            return DoorAction::AlreadyOpen;
        }
        let check = door_check(has_keycard, fragments, cfg.fragments_needed);
        if check == DoorCheck::Open {
            self.opened = true;
            return DoorAction::Opened;
        }
        match door_message(check, cfg) {
            Some(line) => DoorAction::Refused(line.to_string()),
            None => DoorAction::AlreadyOpen,
        }
    }

    /// E at the heart. Returns the heart line the first time only (starts the white fade).
    pub fn touch_heart(&mut self, cfg: &HollowConfig, mystery: &mut MysteryState) -> Option<String> {
        if self.heart_touched {
            return None;
        }
        reach(mystery);
        self.heart_touched = true;
        self.fade.start(cfg.fade_seconds);
        Some(cfg.heart_line.clone())
    }

    /// Steps the white fade by `dt` seconds; returns the overlay alpha (0 to 1).
    pub fn tick_fade(&mut self, dt: f32) -> f32 {
        self.fade.tick(dt)
    }

    /// True when the fade is over and the ending choice may open (once per touch).
    pub fn fade_done(&self) -> bool {
        self.heart_touched && self.fade.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> HollowConfig {
        HollowConfig::from_repo().expect("data/hollow.json")
    }

    #[test]
    fn door_opens_once_with_keycard_and_fragments() {
        let c = cfg();
        let mut p = HollowPlay::default();
        assert_eq!(p.try_door(&c, true, c.fragments_needed), DoorAction::Opened);
        assert!(p.opened);
        assert_eq!(p.try_door(&c, true, c.fragments_needed), DoorAction::AlreadyOpen);
    }

    #[test]
    fn door_refuses_with_the_right_line() {
        let c = cfg();
        let mut p = HollowPlay::default();
        assert_eq!(p.try_door(&c, false, 99), DoorAction::Refused("It will not open.".into()));
        assert_eq!(p.try_door(&c, true, 0), DoorAction::Refused("Something is missing.".into()));
        assert!(!p.opened);
    }

    #[test]
    fn heart_line_and_fade_only_once() {
        let c = cfg();
        let mut m = MysteryState::default();
        let mut p = HollowPlay::default();
        assert!(!p.fade_done());
        assert_eq!(p.touch_heart(&c, &mut m), Some(c.heart_line.clone()));
        assert!(m.reached_heart);
        assert_eq!(p.touch_heart(&c, &mut m), None);
        p.tick_fade(c.fade_seconds + 0.1);
        assert!(p.fade_done());
    }
}
