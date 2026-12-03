use game::{BloodMark, BloodPool, HitFeelConfig, HitPause, MeleeShake};
use glam::Vec3;

#[test]
fn hit_feel_rules_config_from_repo_matches_default() {
    let cfg = HitFeelConfig::from_repo().expect("load data/hit_feel.json");
    assert_eq!(cfg, HitFeelConfig::default());
    assert!((cfg.hit_pause_sec - 0.045).abs() < 1e-6);
    assert!((cfg.hit_pause_cooldown_sec - 0.08).abs() < 1e-6);
    assert!((cfg.flash_duration_sec - 0.12).abs() < 1e-6);
    assert!((cfg.shake_amplitude_m - 0.045).abs() < 1e-6);
    assert!((cfg.shake_duration_sec - 0.14).abs() < 1e-6);
    assert!((cfg.shake_freq_hz - 38.0).abs() < 1e-6);
    assert_eq!(cfg.blood_max_marks, 48);
    assert!((cfg.blood_lifetime_sec - 25.0).abs() < 1e-6);
    assert!((cfg.blood_fade_sec - 4.0).abs() < 1e-6);
    assert!((cfg.blood_hit_radius_m - 0.38).abs() < 1e-6);
    assert!((cfg.blood_kill_radius_m - 0.62).abs() < 1e-6);
    assert!((cfg.blood_y_offset_m - 0.025).abs() < 1e-6);
}

#[test]
fn hit_feel_rules_hit_pause_triggers_ticks_and_does_not_stack() {
    let cfg = HitFeelConfig::default();
    let mut pause = HitPause::new();
    assert!(!pause.is_paused());

    pause.trigger(&cfg);
    assert!(pause.is_paused());

    // Repeated trigger while paused must not extend or reset the pause duration.
    assert!(pause.tick(0.020));
    pause.trigger(&cfg);
    assert!(pause.tick(0.020));
    // Total elapsed = 0.040s (< 0.045s); advancing 0.010s more must unpause.
    assert!(!pause.tick(0.010));
    assert!(!pause.is_paused());

    // Inside cooldown (0.050s elapsed < 0.080s), triggering again does nothing.
    pause.trigger(&cfg);
    assert!(!pause.is_paused());

    // Once cooldown finishes (0.035s more -> 0.085s total), a new hit pauses again.
    assert!(!pause.tick(0.035));
    pause.trigger(&cfg);
    assert!(pause.is_paused());
}

#[test]
fn hit_feel_rules_melee_shake_decays_and_stops_when_driving() {
    let cfg = HitFeelConfig::default();
    let mut shake = MeleeShake::new();
    assert_eq!(shake.offset(Vec3::X, Vec3::Y), Vec3::ZERO);

    shake.trigger(&cfg);
    let first = shake.offset(Vec3::X, Vec3::Y);
    assert!(first.length() > 0.0);

    // Consecutive trigger alternates kick sign.
    shake.trigger(&cfg);
    let second = shake.offset(Vec3::X, Vec3::Y);
    assert!(second.length() > 0.0);
    assert_eq!(first, -second);

    // Mid-shake stays non-zero, then decays to zero after shake_duration_sec.
    shake.update(0.05, false, &cfg);
    assert!(shake.offset(Vec3::X, Vec3::Y).length() > 0.0);
    shake.update(0.10, false, &cfg);
    assert_eq!(shake.offset(Vec3::X, Vec3::Y), Vec3::ZERO);

    // Driving immediately clears active shake.
    shake.trigger(&cfg);
    assert!(shake.offset(Vec3::X, Vec3::Y).length() > 0.0);
    shake.update(0.01, true, &cfg);
    assert_eq!(shake.offset(Vec3::X, Vec3::Y), Vec3::ZERO);

    // Explicit clear also zeroes offset.
    shake.trigger(&cfg);
    shake.clear();
    assert_eq!(shake.offset(Vec3::X, Vec3::Y), Vec3::ZERO);
}

#[test]
fn hit_feel_rules_blood_pool_caps_reuses_oldest_expires_and_fades() {
    let mut pool = BloodPool::new(3);
    assert!(pool.marks().is_empty());

    pool.spawn(Vec3::new(1.0, 0.0, 0.0), Vec3::Y, 0.0, 0.4, 10.0);
    pool.update(2.0);
    pool.spawn(Vec3::new(2.0, 0.0, 0.0), Vec3::Y, 0.5, 0.4, 10.0);
    pool.update(2.0);
    pool.spawn(Vec3::new(3.0, 0.0, 0.0), Vec3::Y, 1.0, 0.4, 10.0);
    assert_eq!(pool.marks().len(), 3);

    // Spawning at cap reuses the oldest mark (x == 1.0, age == 4.0) while keeping newer ones.
    pool.spawn(Vec3::new(4.0, 0.0, 0.0), Vec3::Y, 1.5, 0.6, 10.0);
    assert_eq!(pool.marks().len(), 3);
    assert!(!pool.marks().iter().any(|m| (m.pos.x - 1.0).abs() < 1e-6));
    assert!(pool.marks().iter().any(|m| (m.pos.x - 2.0).abs() < 1e-6));
    assert!(pool.marks().iter().any(|m| (m.pos.x - 3.0).abs() < 1e-6));
    assert!(pool.marks().iter().any(|m| (m.pos.x - 4.0).abs() < 1e-6));

    // Advancing 8.0s expires x == 2.0 (age 2 + 8 = 10.0), leaving x == 3.0 and x == 4.0.
    pool.update(8.0);
    assert_eq!(pool.marks().len(), 2);
    assert!(!pool.marks().iter().any(|m| (m.pos.x - 2.0).abs() < 1e-6));

    // Scale factor stays 1.0 before the last fade_sec, then shrinks linearly to 0.0.
    let early = BloodMark { pos: Vec3::ZERO, normal: Vec3::Y, yaw: 0.0, radius: 0.5, age: 10.0, lifetime: 25.0 };
    let start_fade = BloodMark { age: 21.0, ..early };
    let mid_fade = BloodMark { age: 23.0, ..early };
    let end_fade = BloodMark { age: 25.0, ..early };
    assert!((BloodPool::scale_factor(&early, 4.0) - 1.0).abs() < 1e-6);
    assert!((BloodPool::scale_factor(&start_fade, 4.0) - 1.0).abs() < 1e-6);
    assert!((BloodPool::scale_factor(&mid_fade, 4.0) - 0.5).abs() < 1e-6);
    assert!((BloodPool::scale_factor(&end_fade, 4.0) - 0.0).abs() < 1e-6);

    pool.clear();
    assert!(pool.marks().is_empty());

    // Zero-cap or invalid spawns are ignored cleanly.
    let mut zero_pool = BloodPool::new(0);
    zero_pool.spawn(Vec3::ZERO, Vec3::Y, 0.0, 0.4, 10.0);
    assert!(zero_pool.marks().is_empty());
}
