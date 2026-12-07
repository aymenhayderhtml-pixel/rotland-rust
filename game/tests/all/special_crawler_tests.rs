use game::zombie::specials::*;
use glam::Vec3;

use crate::special_zombie_tests::{DT, FLOAT_EPS, load_cfg};

// new: DECISIONS 2026-11-23
const LUNGE_TRAVEL_TOLERANCE: f32 = 0.05;

#[test]
fn crawler_lurks_without_sight_or_beyond_lurk_range() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Crawler);
    let own = Vec3::ZERO;

    let d_no_los = state.tick(
        &cfg,
        own,
        Vec3::new(cfg.crawler.lunge_trigger_range * 0.5, 0.0, 0.0),
        false,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_no_los.pose, SpecialPose::Lurk);
    assert_eq!(d_no_los.velocity, Some(Vec3::ZERO));

    let d_far = state.tick(
        &cfg,
        own,
        Vec3::new(cfg.crawler.lurk_range + 1.0, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_far.pose, SpecialPose::Lurk);
    assert_eq!(d_far.velocity, Some(Vec3::ZERO));

    let d_mid = state.tick(
        &cfg,
        own,
        Vec3::new(
            (cfg.crawler.lunge_trigger_range + cfg.crawler.lurk_range) * 0.5,
            0.0,
            0.0,
        ),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_mid.pose, SpecialPose::Normal);
    assert_eq!(d_mid.velocity, None);
}

#[test]
fn crawler_lunge_range_and_travel_distance() {
    let cfg = load_cfg();
    let own = Vec3::ZERO;

    // 3.5 m (> 3.0 m lungeTriggerRange): does not lunge.
    let mut far = SpecialState::new(SpecialKind::Crawler);
    // new: DECISIONS 2026-11-23
    let beyond_lunge = cfg.crawler.lunge_trigger_range + 0.5;
    let d_far = far.tick(&cfg, own, Vec3::new(beyond_lunge, 0.0, 0.0), true, false, DT, 0.0);
    assert_eq!(d_far.pose, SpecialPose::Normal);
    assert_eq!(d_far.velocity, None);

    // 3.0 m (== lungeTriggerRange) with roll 0.0: lunges.
    let mut state = SpecialState::new(SpecialKind::Crawler);
    let mut pos = own;
    let d_start = state.tick(
        &cfg,
        pos,
        Vec3::new(cfg.crawler.lunge_trigger_range, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_start.pose, SpecialPose::Lunge);
    pos += d_start.velocity.expect("lunge velocity") * DT;

    // Player steps out of the lunge path so the lunge travels its full duration.
    let sidestepped = Vec3::new(0.0, 0.0, cfg.crawler.lurk_range);
    loop {
        let d = state.tick(&cfg, pos, sidestepped, true, false, DT, 0.0);
        if d.pose != SpecialPose::Lunge {
            break;
        }
        pos += d.velocity.expect("lunge velocity") * DT;
    }

    let expected_travel = cfg.crawler.lunge_speed * cfg.crawler.lunge_seconds;
    assert!(
        (pos.length() - expected_travel).abs() <= LUNGE_TRAVEL_TOLERANCE,
        "lunge travel {}m vs expected {expected_travel}m",
        pos.length()
    );
}

#[test]
fn crawler_recovers_with_vulnerability_after_lunge() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Crawler);
    let own = Vec3::ZERO;
    let trigger = Vec3::new(cfg.crawler.lunge_trigger_range, 0.0, 0.0);
    let sidestepped = Vec3::new(0.0, 0.0, cfg.crawler.lurk_range);

    let d0 = state.tick(&cfg, own, trigger, true, false, DT, 0.0);
    assert_eq!(d0.pose, SpecialPose::Lunge);

    let first_recover = loop {
        let d = state.tick(&cfg, own, sidestepped, true, false, DT, 0.0);
        if d.pose != SpecialPose::Lunge {
            break d;
        }
    };
    assert_eq!(first_recover.pose, SpecialPose::Recover);
    assert_eq!(first_recover.velocity, Some(Vec3::ZERO));
    assert!(first_recover.vulnerable);

    let mut recover_ticks = 1u32;
    let after_recover = loop {
        let d = state.tick(&cfg, own, trigger, true, false, DT, 0.0);
        if d.pose == SpecialPose::Recover {
            assert_eq!(d.velocity, Some(Vec3::ZERO));
            assert!(d.vulnerable);
            recover_ticks += 1;
        } else {
            break d;
        }
    };
    let recover_time = recover_ticks as f32 * DT;
    assert!((recover_time - cfg.crawler.recover_seconds).abs() <= DT);
    assert_eq!(after_recover.pose, SpecialPose::Normal);
    assert!(!after_recover.vulnerable);
}

#[test]
fn crawler_lunge_damage_hits_once_or_misses_if_player_steps_away() {
    let cfg = load_cfg();

    // Player stays in path -> one hit of lungeDamage with zero knockback.
    let mut hitter = SpecialState::new(SpecialKind::Crawler);
    let mut pos = Vec3::ZERO;
    let player = Vec3::new(cfg.crawler.lunge_trigger_range * 0.5, 0.0, 0.0);
    let mut hits = Vec::new();
    for _ in 0..150 {
        let d = hitter.tick(&cfg, pos, player, true, false, DT, 0.0);
        if let Some(hit) = d.damage {
            hits.push(hit);
        }
        if let Some(v) = d.velocity {
            pos += v * DT;
        }
    }
    assert_eq!(hits.len(), 1);
    assert!((hits[0].amount - cfg.crawler.lunge_damage).abs() <= FLOAT_EPS);
    assert_eq!(hits[0].knockback, Vec3::ZERO);

    // Player steps away after lunge starts -> zero hits.
    let mut misser = SpecialState::new(SpecialKind::Crawler);
    let mut pos2 = Vec3::ZERO;
    let d0 = misser.tick(&cfg, pos2, player, true, false, DT, 0.0);
    assert_eq!(d0.pose, SpecialPose::Lunge);
    assert!(d0.damage.is_none());
    pos2 += d0.velocity.expect("lunge velocity") * DT;

    let stepped_away = Vec3::new(player.x, 0.0, cfg.crawler.hit_range * 4.0);
    for _ in 0..150 {
        let d = misser.tick(&cfg, pos2, stepped_away, true, false, DT, 0.0);
        assert!(d.damage.is_none(), "player stepped away, no hit expected");
        if let Some(v) = d.velocity {
            pos2 += v * DT;
        }
    }
}
