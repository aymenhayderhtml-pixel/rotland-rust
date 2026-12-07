use game::zombie::specials::*;
use glam::Vec3;

use crate::special_zombie_tests::{DT, FLOAT_EPS, load_cfg};

fn assert_finite_directive(d: SpecialDirective) {
    if let Some(v) = d.velocity {
        assert!(v.is_finite(), "velocity must be finite: {v:?}");
    }
    if let Some(f) = d.face {
        assert!(f.is_finite(), "face must be finite: {f:?}");
    }
    if let Some(hit) = d.damage {
        assert!(hit.amount.is_finite(), "damage amount must be finite");
        assert!(hit.knockback.is_finite(), "knockback must be finite");
    }
    if let Some(call) = d.call {
        assert!(call.target.is_finite(), "call target must be finite");
        assert!(call.radius.is_finite(), "call radius must be finite");
    }
}

#[test]
fn same_position_never_nans_or_panics_for_any_kind_or_pose() {
    let cfg = load_cfg();
    // new: DECISIONS 2026-11-23
    let same = Vec3::new(5.0, 0.0, -3.0);
    let mut seen_poses = Vec::new();
    let mut record = |d: SpecialDirective| {
        assert_finite_directive(d);
        if !seen_poses.contains(&d.pose) {
            seen_poses.push(d.pose);
        }
    };

    // Brute: Normal, Windup, Charge, Stunned at identical position.
    let mut brute = SpecialState::new(SpecialKind::Brute);
    record(brute.tick(&cfg, same, same, true, false, DT, 0.0));
    let brute_trigger = same + Vec3::new(cfg.brute.charge_min_range + 1.0, 0.0, 0.0);
    record(brute.tick(&cfg, same, brute_trigger, true, false, DT, 0.0));
    loop {
        let d = brute.tick(&cfg, same, same, true, false, DT, 0.0);
        record(d);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }
    let mut brute_wall = SpecialState::new(SpecialKind::Brute);
    loop {
        let d = brute_wall.tick(&cfg, same, brute_trigger, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }
    // The wall tick uses the real player spot: at zero distance the brute reaches the player first (hit wins).
    record(brute_wall.tick(&cfg, same, brute_trigger, true, true, DT, 0.0));
    record(brute_wall.tick(&cfg, same, same, true, false, DT, 0.0));

    // Screamer: Normal, Windup, Scream, Retreat at identical position.
    let mut screamer = SpecialState::new(SpecialKind::Screamer);
    record(screamer.tick(&cfg, same, same, false, false, DT, 0.0));
    for _ in 0..250 {
        record(screamer.tick(&cfg, same, same, true, false, DT, 0.0));
    }

    // Crawler: Lurk, Normal, Lunge, Recover at identical position.
    let mut crawler = SpecialState::new(SpecialKind::Crawler);
    record(crawler.tick(&cfg, same, same, false, false, DT, 0.0));
    record(crawler.tick(&cfg, same, same, true, false, DT, 1.0));
    let mut crawler_lunge = SpecialState::new(SpecialKind::Crawler);
    record(crawler_lunge.tick(&cfg, same, same, true, false, DT, 0.0));
    record(crawler_lunge.tick(&cfg, same, same, true, false, DT, 0.0));

    for pose in [
        SpecialPose::Normal,
        SpecialPose::Windup,
        SpecialPose::Charge,
        SpecialPose::Stunned,
        SpecialPose::Lurk,
        SpecialPose::Lunge,
        SpecialPose::Recover,
        SpecialPose::Scream,
        SpecialPose::Retreat,
    ] {
        assert!(seen_poses.contains(&pose), "missing pose in same-point test: {pose:?}");
    }
}

#[test]
fn phase_durations_stay_stable_across_dt_range() {
    let cfg = load_cfg();
    // new: DECISIONS 2026-11-23
    let dts = [0.001_f32, 0.005, 0.016, 0.033, 0.05, 0.1];
    let own = Vec3::ZERO;
    let brute_in = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );
    let far = Vec3::new(100.0, 0.0, 0.0);
    let screamer_in = Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0);
    let crawler_in = Vec3::new(cfg.crawler.lunge_trigger_range, 0.0, 0.0);

    for dt in dts {
        // Brute: windup -> charge -> stunned.
        let mut brute = SpecialState::new(SpecialKind::Brute);
        let mut b_windup = 0u32;
        let mut b_charge = 0u32;
        let mut b_stun = 0u32;
        loop {
            let target = if b_charge == 0 && b_stun == 0 {
                brute_in
            } else {
                far
            };
            let d = brute.tick(&cfg, own, target, true, false, dt, 0.0);
            assert_finite_directive(d);
            match d.pose {
                SpecialPose::Windup => b_windup += 1,
                SpecialPose::Charge => b_charge += 1,
                SpecialPose::Stunned => b_stun += 1,
                SpecialPose::Normal if b_stun > 0 => break,
                _ => {}
            }
        }
        assert!((b_windup as f32 * dt - cfg.brute.windup_seconds).abs() <= dt + FLOAT_EPS);
        assert!((b_charge as f32 * dt - cfg.brute.charge_seconds).abs() <= dt + FLOAT_EPS);
        assert!((b_stun as f32 * dt - cfg.brute.stun_seconds).abs() <= dt + FLOAT_EPS);

        // Screamer: windup -> scream -> retreat.
        let mut screamer = SpecialState::new(SpecialKind::Screamer);
        let mut s_windup = 0u32;
        let mut s_scream = 0u32;
        let mut s_retreat = 0u32;
        loop {
            let d = screamer.tick(&cfg, own, screamer_in, true, false, dt, 0.0);
            assert_finite_directive(d);
            match d.pose {
                SpecialPose::Windup => s_windup += 1,
                SpecialPose::Scream => s_scream += 1,
                SpecialPose::Retreat => s_retreat += 1,
                SpecialPose::Normal if s_retreat > 0 => break,
                _ => {}
            }
        }
        assert_eq!(s_scream, 1);
        assert!((s_windup as f32 * dt - cfg.screamer.windup_seconds).abs() <= dt + FLOAT_EPS);
        assert!((s_retreat as f32 * dt - cfg.screamer.retreat_seconds).abs() <= dt + FLOAT_EPS);

        // Crawler: lunge -> recover.
        let mut crawler = SpecialState::new(SpecialKind::Crawler);
        let mut c_lunge = 0u32;
        let mut c_recover = 0u32;
        loop {
            let target = if c_lunge == 0 && c_recover == 0 {
                crawler_in
            } else {
                far
            };
            let d = crawler.tick(&cfg, own, target, true, false, dt, 0.0);
            assert_finite_directive(d);
            match d.pose {
                SpecialPose::Lunge => c_lunge += 1,
                SpecialPose::Recover => c_recover += 1,
                _ if c_recover > 0 => break,
                _ => {}
            }
        }
        assert!((c_lunge as f32 * dt - cfg.crawler.lunge_seconds).abs() <= dt + FLOAT_EPS);
        assert!((c_recover as f32 * dt - cfg.crawler.recover_seconds).abs() <= dt + FLOAT_EPS);
    }
}

#[test]
fn non_lethal_hit_changes_nothing() {
    let cfg = load_cfg();
    let own = Vec3::ZERO;

    for (kind, player) in [
        (
            SpecialKind::Brute,
            Vec3::new(cfg.brute.charge_min_range + 1.0, 0.0, 0.0),
        ),
        (
            SpecialKind::Screamer,
            Vec3::new(cfg.screamer.trigger_range * 0.5, 0.0, 0.0),
        ),
        (
            SpecialKind::Crawler,
            Vec3::new(cfg.crawler.lunge_trigger_range, 0.0, 0.0),
        ),
    ] {
        let mut baseline = SpecialState::new(kind);
        let mut hit_state = SpecialState::new(kind);
        for _ in 0..250 {
            hit_state.on_hit(false);
            let d_base = baseline.tick(&cfg, own, player, true, false, DT, 0.0);
            let d_hit = hit_state.tick(&cfg, own, player, true, false, DT, 0.0);
            assert_eq!(d_base, d_hit, "on_hit(false) altered {kind:?} behaviour");
        }
    }
}

#[test]
fn special_kind_from_id_maps_only_specials() {
    assert_eq!(SpecialKind::from_id("brute"), Some(SpecialKind::Brute));
    assert_eq!(SpecialKind::from_id("screamer"), Some(SpecialKind::Screamer));
    assert_eq!(SpecialKind::from_id("crawler"), Some(SpecialKind::Crawler));
    assert_eq!(SpecialKind::from_id("walker"), None);
    assert_eq!(SpecialKind::from_id("runner"), None);
    assert_eq!(SpecialKind::from_id("unknown"), None);

    assert_eq!(SpecialState::new(SpecialKind::Brute).kind(), SpecialKind::Brute);
    assert_eq!(
        SpecialState::new(SpecialKind::Screamer).kind(),
        SpecialKind::Screamer
    );
    assert_eq!(
        SpecialState::new(SpecialKind::Crawler).kind(),
        SpecialKind::Crawler
    );
}

#[test]
fn from_repo_loads_and_matches_json_numbers() {
    let cfg = load_cfg();

    // data: special_zombies.json vulnerableMultiplier
    assert!((cfg.vulnerable_multiplier - 2.0).abs() <= FLOAT_EPS);

    // data: special_zombies.json brute
    assert!((cfg.brute.charge_min_range - 6.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.charge_max_range - 16.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.windup_seconds - 0.9).abs() <= FLOAT_EPS);
    assert!((cfg.brute.charge_seconds - 1.8).abs() <= FLOAT_EPS);
    assert!((cfg.brute.charge_speed - 6.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.turn_rate_deg - 25.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.hit_range - 1.6).abs() <= FLOAT_EPS);
    assert!((cfg.brute.hit_damage - 25.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.knockback_speed - 5.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.stun_seconds - 2.0).abs() <= FLOAT_EPS);
    assert!((cfg.brute.cooldown_seconds - 14.0).abs() <= FLOAT_EPS);

    // data: special_zombies.json screamer
    assert!((cfg.screamer.trigger_range - 24.0).abs() <= FLOAT_EPS);
    assert!((cfg.screamer.windup_seconds - 1.2).abs() <= FLOAT_EPS);
    assert!((cfg.screamer.call_radius - 25.0).abs() <= FLOAT_EPS);
    assert_eq!(cfg.screamer.call_max_zombies, 6);
    assert!((cfg.screamer.call_cooldown_seconds - 20.0).abs() <= FLOAT_EPS);
    assert!((cfg.screamer.retreat_seconds - 2.5).abs() <= FLOAT_EPS);
    assert!((cfg.screamer.retreat_speed - 1.8).abs() <= FLOAT_EPS);

    // data: special_zombies.json crawler
    assert!((cfg.crawler.lurk_range - 14.0).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.lunge_trigger_range - 3.0).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.lunge_speed - 7.0).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.lunge_seconds - 0.35).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.hit_range - 1.0).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.lunge_damage - 8.0).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.lunge_chance - 0.6).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.recover_seconds - 1.2).abs() <= FLOAT_EPS);
    assert!((cfg.crawler.retry_seconds - 2.0).abs() <= FLOAT_EPS);
}
