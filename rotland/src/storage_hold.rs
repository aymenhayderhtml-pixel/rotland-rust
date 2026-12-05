//! Tap or hold E for the storage screens (R61-13). Owner choice: a quick tap rides or boards as
//! before; holding E for `storageHoldSeconds` opens the saddlebags or the boat hold. Where storage is
//! possible, a tap acts on key RELEASE, so a hold never mounts or boards first. Pure timer.

use std::sync::OnceLock;

use game::boats::hold::{HoldConfig, empty_hold_config};

/// What the timer says this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HoldEvent {
    /// Nothing to do this frame.
    Idle,
    /// E was let go before the hold time: the tap action (ride, board) runs now.
    Tap,
    /// E has been held for the hold time: open the storage (once per press).
    Open,
}

/// One E press, followed frame by frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HoldKey {
    /// E was down on the last frame.
    down: bool,
    /// Seconds E has been held in this press.
    held_s: f32,
    /// The storage already opened for this press (no tap after it).
    fired: bool,
}

impl HoldKey {
    /// Moves the timer on by one frame. `held` is E down now, `dt` the frame time in seconds.
    pub fn step(&mut self, held: bool, dt: f32, hold_s: f32) -> HoldEvent {
        if !held {
            let tap = self.down && !self.fired;
            *self = Self::default();
            return if tap { HoldEvent::Tap } else { HoldEvent::Idle };
        }
        self.down = true;
        if self.fired {
            return HoldEvent::Idle;
        }
        self.held_s += dt.max(0.0);
        if self.held_s >= hold_s {
            self.fired = true;
            HoldEvent::Open
        } else {
            HoldEvent::Idle
        }
    }

    /// Forgets the press (used when storage is not possible here).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The hold time from `data/motor_boat.json`, read once. If the data cannot be read, storage never
/// opens by holding (taps still work), and a warning is logged.
pub fn hold_seconds() -> f32 {
    static SECONDS: OnceLock<f32> = OnceLock::new();
    *SECONDS.get_or_init(|| load_hold_config().hold_seconds)
}

/// The hold config from `data/motor_boat.json`, or an empty one (with a warning) if it fails.
pub fn load_hold_config() -> HoldConfig {
    let text = std::fs::read_to_string(paths::repo_path("data/motor_boat.json"));
    match text.map_err(|e| e.to_string()).and_then(|t| HoldConfig::from_motor_json(&t)) {
        Ok(cfg) => cfg,
        Err(e) => {
            log::warn!("motor_boat.json hold keys not loaded: {e}");
            empty_hold_config()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_fix_hold_tap_before_hold_time_is_a_tap() {
        let mut key = HoldKey::default();
        assert_eq!(key.step(true, 0.1, 0.6), HoldEvent::Idle);
        assert_eq!(key.step(true, 0.1, 0.6), HoldEvent::Idle);
        assert_eq!(key.step(false, 0.1, 0.6), HoldEvent::Tap, "released early: ride or board");
        assert_eq!(key.step(false, 0.1, 0.6), HoldEvent::Idle, "no second tap");
    }

    #[test]
    fn storage_fix_hold_opens_once_and_no_tap_after() {
        let mut key = HoldKey::default();
        let mut opens = 0;
        for _ in 0..20 {
            if key.step(true, 0.1, 0.6) == HoldEvent::Open {
                opens += 1;
            }
        }
        assert_eq!(opens, 1, "the hold opens storage once per press");
        assert_eq!(key.step(false, 0.1, 0.6), HoldEvent::Idle, "a hold that opened never taps");
    }

    #[test]
    fn storage_fix_hold_reset_forgets_the_press() {
        let mut key = HoldKey::default();
        key.step(true, 0.5, 0.6);
        key.reset();
        assert_eq!(key.step(false, 0.1, 0.6), HoldEvent::Idle, "a reset press is not a tap");
    }

    #[test]
    fn storage_fix_hold_seconds_come_from_data() {
        let cfg = load_hold_config();
        assert_eq!(cfg.hold_seconds, 0.6);
        assert_eq!(hold_seconds(), 0.6);
    }
}
