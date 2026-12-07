use game::zombie::specials::*;
use glam::Vec3;

use crate::special_zombie_tests::{DT, FLOAT_EPS, load_cfg};

#[test]
fn screamer_windup_is_visible_for_full_duration() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Screamer);
    let own = Vec3::ZERO;
    let player = Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0);

    let mut windup_ticks = 0u32;
    let first_after = loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.pose == SpecialPose::Windup {
            assert_eq!(d.velocity, Some(Vec3::ZERO));
            assert_eq!(d.face, Some(Vec3::X));
            assert!(d.call.is_none());
            windup_ticks += 1;
            assert!(windup_ticks < 1000, "windup never ended");
        } else {
            break d;
        }
    };

    let elapsed = windup_ticks as f32 * DT;
    assert!(
        (elapsed - cfg.screamer.windup_seconds).abs() <= DT,
        "screamer windup {elapsed}s not within {DT}s of {}s",
        cfg.screamer.windup_seconds
    );
    assert_eq!(first_after.pose, SpecialPose::Scream);
    assert!(first_after.call.is_some());
}

#[test]
fn screamer_killed_during_windup_never_calls() {
    let cfg = load_cfg();
    let own = Vec3::ZERO;
    let player = Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0);

    // Case 1: killed midway through windup.
    let mut mid = SpecialState::new(SpecialKind::Screamer);
    let half_ticks = ((cfg.screamer.windup_seconds * 0.5) / DT) as u32;
    for _ in 0..half_ticks {
        let d = mid.tick(&cfg, own, player, true, false, DT, 0.0);
        assert_eq!(d.pose, SpecialPose::Windup);
        assert!(d.call.is_none());
    }
    mid.on_hit(true);
    for _ in 0..300 {
        let d = mid.tick(&cfg, own, player, true, false, DT, 0.0);
        assert!(d.call.is_none());
        assert_ne!(d.pose, SpecialPose::Scream);
    }

    // Case 2: killed right after the final windup tick before Scream fires.
    let mut late = SpecialState::new(SpecialKind::Screamer);
    let full_ticks = (cfg.screamer.windup_seconds / DT).round() as u32;
    for _ in 0..full_ticks {
        let d = late.tick(&cfg, own, player, true, false, DT, 0.0);
        assert_eq!(d.pose, SpecialPose::Windup);
    }
    late.on_hit(true);
    for _ in 0..100 {
        let d = late.tick(&cfg, own, player, true, false, DT, 0.0);
        assert!(d.call.is_none());
    }
}

#[test]
fn screamer_call_and_retreat_sequence() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Screamer);
    let own = Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0);
    let player = Vec3::ZERO;

    // Trigger windup, then lose sight partway through — windup must still complete.
    let d0 = state.tick(&cfg, own, player, true, false, DT, 0.0);
    assert_eq!(d0.pose, SpecialPose::Windup);
    let mut calls = Vec::new();
    let scream_tick = loop {
        let d = state.tick(&cfg, own, player, false, false, DT, 0.0);
        assert!(!d.vulnerable);
        if let Some(c) = d.call {
            calls.push(c);
        }
        if d.pose != SpecialPose::Windup {
            break d;
        }
    };

    assert_eq!(scream_tick.pose, SpecialPose::Scream);
    assert_eq!(scream_tick.velocity, Some(Vec3::ZERO));
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].target, player);
    assert!((calls[0].radius - cfg.screamer.call_radius).abs() <= FLOAT_EPS);
    assert_eq!(calls[0].max_zombies, cfg.screamer.call_max_zombies);

    let mut retreat_ticks = 0u32;
    let after_retreat = loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        assert!(!d.vulnerable);
        assert!(d.call.is_none());
        if d.pose == SpecialPose::Retreat {
            let v = d.velocity.expect("retreat must set velocity");
            assert!(v.x > 0.0, "retreat must move away from player (+X)");
            assert!((v.length() - cfg.screamer.retreat_speed).abs() <= FLOAT_EPS);
            retreat_ticks += 1;
        } else {
            break d;
        }
    };
    let retreat_time = retreat_ticks as f32 * DT;
    assert!((retreat_time - cfg.screamer.retreat_seconds).abs() <= DT);
    assert_eq!(after_retreat.pose, SpecialPose::Normal);
}

#[test]
fn screamer_call_cooldown_blocks_then_allows_second_call() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Screamer);
    let own = Vec3::ZERO;
    let player = Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0);

    // Wait for first call.
    loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.call.is_some() {
            break;
        }
    }

    // Measure time until second windup starts, then confirm second call fires.
    let mut ticks_after_call = 0u32;
    loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        ticks_after_call += 1;
        assert!(d.call.is_none(), "no call should fire before second windup finishes");
        if d.pose == SpecialPose::Windup {
            break;
        }
        assert!(ticks_after_call < 5000, "screamer cooldown never expired");
    }
    let cooldown_elapsed = ticks_after_call as f32 * DT;
    assert!(
        (cooldown_elapsed - cfg.screamer.call_cooldown_seconds).abs() <= DT,
        "second sighting triggered after {cooldown_elapsed}s vs {}s",
        cfg.screamer.call_cooldown_seconds
    );

    let mut second_calls = 0u32;
    for _ in 0..200 {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.call.is_some() {
            second_calls += 1;
        }
    }
    assert_eq!(second_calls, 1);
}
