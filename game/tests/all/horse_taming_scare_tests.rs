use game::horses::{
    apply_shot_scare, scare, tame_tick, try_feed, HorseConfig, TameOutcome, WildTameState,
};
use glam::Vec3;

use crate::horse_taming_tests::bag_with;

#[test]
fn horse_taming_scares_rear_and_recover() {
    let cfg = HorseConfig::default();

    // Close sprint (<= rearRangeM) -> Spooked { rear: true }.
    let mut close = WildTameState {
        trust: 60.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut close,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: true,
            trust: 60.0 - cfg.scare_trust_loss
        }
    );
    assert!(close.spooked);

    // Sprinting beside horse for 5 s costs scareTrustLoss only once.
    for _ in 0..50 {
        let out = tame_tick(
            &mut close,
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, 5.0),
            false,
            true,
            7.0,
            &[],
            0.1,
            &cfg,
        );
        assert!(matches!(out, TameOutcome::Spooked { rear: true, .. }));
    }
    assert_eq!(close.trust, 60.0 - cfg.scare_trust_loss);
    assert_eq!(close.spook_timer, cfg.flee_seconds + cfg.calm_down_sec);

    // Refuses feed while spooked; clears after timer and feeding works again.
    let mut bag = bag_with(&[("apple", 2)]);
    assert!(try_feed(&mut close, 2.0, &mut bag, &cfg).is_err());

    tame_tick(
        &mut close,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 30.0),
        false,
        false,
        0.0,
        &[],
        cfg.flee_seconds + cfg.calm_down_sec,
        &cfg,
    );
    assert!(!close.spooked);
    assert!(try_feed(&mut close, 2.0, &mut bag, &cfg).is_ok());

    // Far sprint (> rearRangeM, <= scareSprintRangeM) -> Spooked { rear: false }.
    let mut far = WildTameState {
        trust: 50.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut far,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 10.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: false,
            trust: 50.0 - cfg.scare_trust_loss
        }
    );

    // Loud noise scares; quiet noise (< loudNoiseMinRadiusM) does not.
    let mut quiet_ok = WildTameState {
        trust: 50.0,
        ..WildTameState::default()
    };
    let out = tame_tick(
        &mut quiet_ok,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[(Vec3::new(1.0, 0.0, 0.0), cfg.loud_noise_min_radius_m - 1.0)],
        0.1,
        &cfg,
    );
    assert!(!quiet_ok.spooked);
    assert_eq!(out, TameOutcome::None);

    let out = tame_tick(
        &mut quiet_ok,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[(Vec3::new(8.0, 0.0, 0.0), cfg.loud_noise_min_radius_m)],
        0.1,
        &cfg,
    );
    assert_eq!(
        out,
        TameOutcome::Spooked {
            rear: false,
            trust: 50.0 - cfg.scare_trust_loss
        }
    );
}

#[test]
fn horse_taming_shot_plus_noise_same_frame_and_win_back_after_3_feeds() {
    let cfg = HorseConfig::default();

    // Shot + its own noise in the same frame costs shotTrustLoss only.
    let mut shot_state = WildTameState {
        trust: 80.0,
        ..WildTameState::default()
    };
    let shot_out = apply_shot_scare(&mut shot_state, 5.0, &cfg);
    assert_eq!(
        shot_out,
        TameOutcome::Spooked {
            rear: true,
            trust: 80.0 - cfg.shot_trust_loss
        }
    );
    let noise_out = tame_tick(
        &mut shot_state,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        false,
        0.0,
        &[(Vec3::new(0.0, 0.0, 5.0), 40.0)],
        0.016,
        &cfg,
    );
    assert_eq!(
        noise_out,
        TameOutcome::Spooked {
            rear: true,
            trust: 80.0 - cfg.shot_trust_loss
        }
    );
    assert_eq!(shot_state.trust, 80.0 - cfg.shot_trust_loss);

    // Direct scare call also caps trust at 0.
    let mut low = WildTameState {
        trust: 10.0,
        ..WildTameState::default()
    };
    assert_eq!(
        scare(&mut low, cfg.shot_trust_loss, 20.0, &cfg),
        TameOutcome::Spooked {
            rear: false,
            trust: 0.0
        }
    );

    // A horse scared after 3 feeds can still be tamed with more food.
    let mut almost = WildTameState {
        trust: 90.0,
        feeds: 3,
        calm_trust: cfg.calm_trust_max,
        ..WildTameState::default()
    };
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 5.0),
        false,
        true,
        7.0,
        &[],
        0.1,
        &cfg,
    );
    assert_eq!(almost.trust, 90.0 - cfg.scare_trust_loss); // 65.0

    // Wait out spook timer.
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.flee_seconds + cfg.calm_down_sec,
        &cfg,
    );
    assert!(!almost.spooked);

    let mut bag = bag_with(&[("wheat", 2)]);
    // Feed #4: 65 -> 90, wait eat+cooldown, feed #5: 90 -> 100.
    assert!(try_feed(&mut almost, 2.0, &mut bag, &cfg).is_ok());
    tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 20.0),
        false,
        false,
        0.0,
        &[],
        cfg.eat_seconds + cfg.feed_cooldown_sec,
        &cfg,
    );
    assert!(try_feed(&mut almost, 2.0, &mut bag, &cfg).is_ok());
    assert_eq!(almost.feeds, 5);
    assert_eq!(almost.trust, 100.0);

    // Must still eat first, then become Tamed once eat_timer hits 0.
    let eating = tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 2.0),
        true,
        false,
        0.0,
        &[],
        1.0,
        &cfg,
    );
    assert_eq!(eating, TameOutcome::Eating);

    let tamed = tame_tick(
        &mut almost,
        Vec3::ZERO,
        Vec3::new(0.0, 0.0, 2.0),
        true,
        false,
        0.0,
        &[],
        cfg.eat_seconds,
        &cfg,
    );
    assert_eq!(tamed, TameOutcome::Tamed);
}
