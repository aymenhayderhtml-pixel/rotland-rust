//! fishing catch tests.

use crate::fishing_tests_common::*;

#[test]
fn session_full_catch_and_caught_only_once() {
    let cfg = FishingConfig::default();
    let mut session = FishingSession::new(cfg);

    // Cast with random_01 = 0.0 -> wait duration = cast_wait_min (2.0s)
    let cast_in = FishingInput {
        click: true,
        ..idle_input()
    };
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;
    assert_eq!(session.tick(&cast_in, dt_step), Some(FishingEvent::Cast));
    assert_eq!(session.machine().phase, FishingPhase::Waiting);

    // Wait for bite
    let wait_in = idle_input();
    // data: fishing.json castWaitMin
    assert_eq!(session.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
    assert_eq!(session.machine().phase, FishingPhase::Bite);

    // Advance needle to center of sweet spot (1.0s / 2.0s = 0.5)
    // new: DECISIONS 2026-11-23
    assert_eq!(session.tick(&wait_in, 1.0), None);
    assert!(session.machine().is_in_sweet_spot());

    // Click inside sweet spot -> Caught emitted once
    let mut caught_count = 0;
    if session.tick(&cast_in, dt_step) == Some(FishingEvent::Caught) {
        caught_count += 1;
    }
    assert_eq!(caught_count, 1);
    assert_eq!(session.machine().phase, FishingPhase::Caught);

    // Clicking or ticking again during resultSeconds must NOT emit Caught again
    // new: DECISIONS 2026-11-23
    for _ in 0..10 {
        let ev = session.tick(&cast_in, dt_step);
        assert_ne!(ev, Some(FishingEvent::Caught));
        assert_eq!(ev, None);
    }
    assert_eq!(session.machine().phase, FishingPhase::Caught);

    // Finish resultSeconds -> returns to Idle so player can cast again
    // data: fishing.json resultSeconds
    assert_eq!(session.tick(&wait_in, cfg.result_seconds), None);
    assert_eq!(session.machine().phase, FishingPhase::Idle);

    // Can cast again cleanly
    assert_eq!(session.tick(&cast_in, dt_step), Some(FishingEvent::Cast));
    assert_eq!(session.machine().phase, FishingPhase::Waiting);
}

#[test]
fn session_miss_outside_green_zone() {
    let cfg = FishingConfig::default();
    let click_in = FishingInput {
        click: true,
        ..idle_input()
    };
    let wait_in = idle_input();
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;

    // 1. Click too early (before sweet_spot_min)
    let mut early = FishingSession::new(cfg);
    assert_eq!(early.tick(&click_in, dt_step), Some(FishingEvent::Cast));
    // data: fishing.json castWaitMin
    assert_eq!(early.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
    // new: DECISIONS 2026-11-23
    assert_eq!(early.tick(&wait_in, 0.2), None); // progress = 0.1 < 0.35
    assert_eq!(early.tick(&click_in, dt_step), Some(FishingEvent::Escaped));
    assert_eq!(early.machine().phase, FishingPhase::Escaped);

    // 2. Click too late (after sweet_spot_max)
    let mut late = FishingSession::new(cfg);
    assert_eq!(late.tick(&click_in, dt_step), Some(FishingEvent::Cast));
    // data: fishing.json castWaitMin
    assert_eq!(late.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
    // new: DECISIONS 2026-11-23
    assert_eq!(late.tick(&wait_in, 1.6), None); // progress = 0.8 > 0.65
    assert_eq!(late.tick(&click_in, dt_step), Some(FishingEvent::Escaped));
    assert_eq!(late.machine().phase, FishingPhase::Escaped);
}

#[test]
fn session_too_late_timeout_escapes() {
    let cfg = FishingConfig::default();
    let mut session = FishingSession::new(cfg);
    let click_in = FishingInput {
        click: true,
        ..idle_input()
    };
    let wait_in = idle_input();
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;

    assert_eq!(session.tick(&click_in, dt_step), Some(FishingEvent::Cast));
    // data: fishing.json castWaitMin
    assert_eq!(session.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
    // data: fishing.json biteDuration
    assert_eq!(
        session.tick(&wait_in, cfg.bite_duration),
        Some(FishingEvent::Escaped)
    );
    assert_eq!(session.machine().phase, FishingPhase::Escaped);
}

#[test]
fn session_click_during_wait_reels_in_without_penalty() {
    let cfg = FishingConfig::default();
    let mut session = FishingSession::new(cfg);
    let click_in = FishingInput {
        click: true,
        ..idle_input()
    };
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;

    assert_eq!(session.tick(&click_in, dt_step), Some(FishingEvent::Cast));
    assert_eq!(session.machine().phase, FishingPhase::Waiting);

    // Click during wait cancels cleanly to Idle (not Escaped)
    assert_eq!(
        session.tick(&click_in, dt_step),
        Some(FishingEvent::Cancelled)
    );
    assert_eq!(session.machine().phase, FishingPhase::Idle);
}

#[test]
fn session_cancel_reasons() {
    let cfg = FishingConfig::default();
    let click_in = FishingInput {
        click: true,
        ..idle_input()
    };
    let wait_in = idle_input();
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;

    let reasons = [
        // Walking away from water
        FishingInput {
            can_fish_here: false,
            ..idle_input()
        },
        // Entering deep water (cannot fish here and rod stowed)
        FishingInput {
            has_rod: false,
            can_fish_here: false,
            ..idle_input()
        },
        // Getting hurt
        FishingInput {
            hurt: true,
            ..idle_input()
        },
        // Putting the rod away
        FishingInput {
            has_rod: false,
            ..idle_input()
        },
    ];

    for cancel_in in reasons {
        // Cancel during Waiting
        let mut waiting = FishingSession::new(cfg);
        assert_eq!(waiting.tick(&click_in, dt_step), Some(FishingEvent::Cast));
        assert_eq!(
            waiting.tick(&cancel_in, dt_step),
            Some(FishingEvent::Cancelled)
        );
        assert_eq!(waiting.machine().phase, FishingPhase::Idle);

        // Cancel during Bite
        let mut biting = FishingSession::new(cfg);
        assert_eq!(biting.tick(&click_in, dt_step), Some(FishingEvent::Cast));
        // data: fishing.json castWaitMin
        assert_eq!(biting.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
        assert_eq!(
            biting.tick(&cancel_in, dt_step),
            Some(FishingEvent::Cancelled)
        );
        assert_eq!(biting.machine().phase, FishingPhase::Idle);
    }
}
