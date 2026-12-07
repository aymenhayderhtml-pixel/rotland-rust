//! fishing state tests.

use crate::fishing_tests_common::*;

#[test]
fn fishing_timing_window_and_state_machine() {
    let cfg = FishingConfig {
        // data: fishing.json maxWaterDistance
        max_water_distance: 3.0,
        // data: fishing.json castWaitMin
        cast_wait_min: 2.0,
        // new: DECISIONS 2026-11-23
        cast_wait_max: 4.0,
        // data: fishing.json biteDuration
        bite_duration: 2.0,
        // data: fishing.json sweetSpotMin
        sweet_spot_min: 0.35,
        // data: fishing.json sweetSpotMax
        sweet_spot_max: 0.65,
        // data: fishing.json resultSeconds
        result_seconds: 2.0,
    };

    // 1. Initial state is Idle
    let mut machine = FishingMachine::new(&cfg);
    assert_eq!(machine.phase, FishingPhase::Idle);

    // 2. Start cast transitions to Waiting
    // data: fishing.json castWaitMin
    assert!(machine.start_cast(2.0));
    assert_eq!(machine.phase, FishingPhase::Waiting);

    // Premature pull during waiting resets to Idle
    let mut premature = machine.clone();
    assert!(!premature.pull_rod());
    assert_eq!(premature.phase, FishingPhase::Idle);

    // 3. Waiting progresses and transitions to Bite when timer elapses
    // new: DECISIONS 2026-11-23
    let ev = machine.update(1.0);
    assert_eq!(ev, None);
    assert_eq!(machine.phase, FishingPhase::Waiting);

    // new: DECISIONS 2026-11-23
    let ev2 = machine.update(1.1);
    assert_eq!(ev2, Some(FishingPhase::Bite));
    assert_eq!(machine.phase, FishingPhase::Bite);

    // 4. Bite phase: pull in sweet spot catches fish
    let mut catch_machine = machine.clone();
    // Progress is bite_timer / bite_duration. Advance 1.0s -> progress = 0.5 (between 0.35 and 0.65)
    // new: DECISIONS 2026-11-23
    catch_machine.update(1.0);
    assert!(catch_machine.is_in_sweet_spot());
    assert!(catch_machine.pull_rod());
    assert_eq!(catch_machine.phase, FishingPhase::Caught);

    // 5. Bite phase: pull too early escapes
    let mut early_machine = machine.clone();
    // new: DECISIONS 2026-11-23
    early_machine.update(0.2); // progress = 0.1 (< 0.35)
    assert!(!early_machine.is_in_sweet_spot());
    assert!(!early_machine.pull_rod());
    assert_eq!(early_machine.phase, FishingPhase::Escaped);

    // 6. Bite phase: timeout escapes
    let mut timeout_machine = machine.clone();
    // new: DECISIONS 2026-11-23
    let ev_timeout = timeout_machine.update(2.1);
    assert_eq!(ev_timeout, Some(FishingPhase::Escaped));
    assert_eq!(timeout_machine.phase, FishingPhase::Escaped);
}

#[test]
fn session_wants_click_in_each_phase() {
    let cfg = FishingConfig::default();
    let mut session = FishingSession::new(cfg);
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;

    // Idle (initial / away from water / no rod): does not claim click
    assert_eq!(session.machine().phase, FishingPhase::Idle);
    assert!(!session.wants_click());
    let no_rod = FishingInput {
        has_rod: false,
        ..idle_input()
    };
    session.tick(&no_rod, dt_step);
    assert!(!session.wants_click());

    // Idle while holding rod and facing water: claims click to cast
    let wait_in = idle_input();
    session.tick(&wait_in, dt_step);
    assert_eq!(session.machine().phase, FishingPhase::Idle);
    assert!(session.wants_click());

    // Waiting: claims click
    let click_in = FishingInput {
        click: true,
        ..idle_input()
    };
    assert_eq!(session.tick(&click_in, dt_step), Some(FishingEvent::Cast));
    assert_eq!(session.machine().phase, FishingPhase::Waiting);
    assert!(session.wants_click());

    // Bite: claims click
    // data: fishing.json castWaitMin
    assert_eq!(session.tick(&wait_in, 2.0), Some(FishingEvent::Bite));
    assert_eq!(session.machine().phase, FishingPhase::Bite);
    assert!(session.wants_click());

    // Caught: claims click while holding rod at water, releases once rod put away
    let mut caught_session = session.clone();
    // new: DECISIONS 2026-11-23
    caught_session.tick(&wait_in, 1.0);
    assert_eq!(
        caught_session.tick(&click_in, dt_step),
        Some(FishingEvent::Caught)
    );
    assert_eq!(caught_session.machine().phase, FishingPhase::Caught);
    assert!(caught_session.wants_click());
    caught_session.tick(&no_rod, dt_step);
    assert_eq!(caught_session.machine().phase, FishingPhase::Idle);
    assert!(!caught_session.wants_click());

    // Escaped: claims click while holding rod at water, releases once rod put away
    let mut escaped_session = session;
    assert_eq!(
        escaped_session.tick(&click_in, dt_step),
        Some(FishingEvent::Escaped)
    );
    assert_eq!(escaped_session.machine().phase, FishingPhase::Escaped);
    assert!(escaped_session.wants_click());
    escaped_session.tick(&no_rod, dt_step);
    assert_eq!(escaped_session.machine().phase, FishingPhase::Idle);
    assert!(!escaped_session.wants_click());
}

#[test]
fn session_wait_duration_scales_between_min_and_max() {
    let cfg = FishingConfig::default();
    let mut session = FishingSession::new(cfg);
    // new: DECISIONS 2026-11-23
    let dt_step = 0.1;
    let cast_max = FishingInput {
        click: true,
        // new: DECISIONS 2026-11-23
        random_01: 1.0,
        ..idle_input()
    };
    assert_eq!(session.tick(&cast_max, dt_step), Some(FishingEvent::Cast));
    assert_eq!(session.machine().wait_duration, cfg.cast_wait_max);
}
