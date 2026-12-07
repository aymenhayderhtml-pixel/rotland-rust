use game::zombie::specials::*;
use glam::Vec3;

// new: DECISIONS 2026-11-23
pub(crate) const DT: f32 = 0.016;
// new: DECISIONS 2026-11-23
pub(crate) const FLOAT_EPS: f32 = 1e-4;

pub(crate) fn load_cfg() -> SpecialConfig {
    SpecialConfig::from_repo().expect("data/special_zombies.json should load")
}

#[test]
fn brute_windup_is_visible_for_full_duration() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let own = Vec3::ZERO;
    let player = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );

    let mut windup_ticks = 0u32;
    let first_after = loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.pose == SpecialPose::Windup {
            assert_eq!(d.velocity, Some(Vec3::ZERO));
            assert_eq!(d.face, Some(Vec3::X));
            windup_ticks += 1;
            assert!(windup_ticks < 1000, "windup never ended");
        } else {
            break d;
        }
    };

    let elapsed = windup_ticks as f32 * DT;
    assert!(
        (elapsed - cfg.brute.windup_seconds).abs() <= DT,
        "brute windup {elapsed}s not within {DT}s of {}s",
        cfg.brute.windup_seconds
    );
    assert_eq!(first_after.pose, SpecialPose::Charge);
}

#[test]
fn brute_charge_range_bounds() {
    let cfg = load_cfg();
    let own = Vec3::ZERO;
    // new: DECISIONS 2026-11-23
    let margin = 0.5_f32;

    let mut close = SpecialState::new(SpecialKind::Brute);
    let d_close = close.tick(
        &cfg,
        own,
        Vec3::new(cfg.brute.charge_min_range - margin, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_close.pose, SpecialPose::Normal);
    assert_eq!(d_close.velocity, None);

    let mut far = SpecialState::new(SpecialKind::Brute);
    let d_far = far.tick(
        &cfg,
        own,
        Vec3::new(cfg.brute.charge_max_range + margin, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_far.pose, SpecialPose::Normal);
    assert_eq!(d_far.velocity, None);

    let mut at_min = SpecialState::new(SpecialKind::Brute);
    let d_min = at_min.tick(
        &cfg,
        own,
        Vec3::new(cfg.brute.charge_min_range, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_min.pose, SpecialPose::Windup);

    let mut at_max = SpecialState::new(SpecialKind::Brute);
    let d_max = at_max.tick(
        &cfg,
        own,
        Vec3::new(cfg.brute.charge_max_range, 0.0, 0.0),
        true,
        false,
        DT,
        0.0,
    );
    assert_eq!(d_max.pose, SpecialPose::Windup);
}

#[test]
fn brute_cooldown_blocks_new_charge_until_elapsed() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let own = Vec3::ZERO;
    let in_range = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );
    let far = Vec3::new(cfg.brute.charge_max_range * 4.0, 0.0, 0.0);

    // Run windup and charge until the charge ends (timeout -> stunned).
    loop {
        let d = state.tick(&cfg, own, in_range, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }
    loop {
        let d = state.tick(&cfg, own, far, true, false, DT, 0.0);
        if d.pose == SpecialPose::Stunned {
            break;
        }
    }

    // One tick of cooldown has already passed on the first Stunned tick.
    let mut ticks_since_charge_end = 1u32;
    loop {
        let d = state.tick(&cfg, own, in_range, true, false, DT, 0.0);
        ticks_since_charge_end += 1;
        if d.pose == SpecialPose::Windup {
            break;
        }
        assert!(ticks_since_charge_end < 5000, "brute cooldown never ended");
    }

    let waited = ticks_since_charge_end as f32 * DT;
    assert!(
        (waited - cfg.brute.cooldown_seconds).abs() <= DT,
        "brute waited {waited}s vs cooldown {}s",
        cfg.brute.cooldown_seconds
    );
}

#[test]
fn brute_charge_timeout_causes_stun_and_vulnerability() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let own = Vec3::ZERO;
    let trigger_pos = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );
    let far = Vec3::new(cfg.brute.charge_max_range * 5.0, 0.0, 0.0);

    loop {
        let d = state.tick(&cfg, own, trigger_pos, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }

    let mut charge_ticks = 1u32;
    let first_stun = loop {
        let d = state.tick(&cfg, own, far, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            assert!(!d.stunned && !d.vulnerable);
            charge_ticks += 1;
        } else {
            break d;
        }
    };
    let charge_time = charge_ticks as f32 * DT;
    assert!((charge_time - cfg.brute.charge_seconds).abs() <= DT);
    assert_eq!(first_stun.pose, SpecialPose::Stunned);
    assert_eq!(first_stun.velocity, Some(Vec3::ZERO));
    assert!(first_stun.stunned && first_stun.vulnerable);

    let mut stun_ticks = 1u32;
    let after_stun = loop {
        let d = state.tick(&cfg, own, far, true, false, DT, 0.0);
        if d.pose == SpecialPose::Stunned {
            assert_eq!(d.velocity, Some(Vec3::ZERO));
            assert!(d.stunned && d.vulnerable);
            stun_ticks += 1;
        } else {
            break d;
        }
    };
    let stun_time = stun_ticks as f32 * DT;
    assert!((stun_time - cfg.brute.stun_seconds).abs() <= DT);
    assert_eq!(after_stun.pose, SpecialPose::Normal);
    assert!(!after_stun.stunned && !after_stun.vulnerable);
}

#[test]
fn brute_wall_hit_causes_stun_and_vulnerability() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let own = Vec3::ZERO;
    let player = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );

    loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }

    let d_wall = state.tick(&cfg, own, player, true, true, DT, 0.0);
    assert_eq!(d_wall.pose, SpecialPose::Stunned);
    assert_eq!(d_wall.velocity, Some(Vec3::ZERO));
    assert!(d_wall.stunned && d_wall.vulnerable);

    let mut stun_ticks = 1u32;
    loop {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        if d.pose == SpecialPose::Stunned {
            assert!(d.stunned && d.vulnerable);
            stun_ticks += 1;
        } else {
            break;
        }
    }
    let stun_time = stun_ticks as f32 * DT;
    assert!((stun_time - cfg.brute.stun_seconds).abs() <= DT);
}

#[test]
fn brute_charge_hit_deals_damage_and_knockback_without_stun() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let mut own = Vec3::ZERO;
    let player = Vec3::new(cfg.brute.charge_min_range + 1.0, 0.0, 0.0);

    let mut hits = Vec::new();
    for _ in 0..400 {
        let d = state.tick(&cfg, own, player, true, false, DT, 0.0);
        assert!(!d.stunned, "hitting the player must not stun the brute");
        assert!(!d.vulnerable, "hitting the player must not make brute vulnerable");
        assert_ne!(d.pose, SpecialPose::Stunned);
        if let Some(hit) = d.damage {
            hits.push(hit);
        }
        if let Some(v) = d.velocity {
            own += v * DT;
        }
    }

    assert_eq!(hits.len(), 1, "expected exactly one hit");
    assert!((hits[0].amount - cfg.brute.hit_damage).abs() <= FLOAT_EPS);
    assert!(hits[0].knockback.x > 0.0, "knockback must point away from brute");
    assert_eq!(hits[0].knockback.y, 0.0);
    assert!((hits[0].knockback.length() - cfg.brute.knockback_speed).abs() <= FLOAT_EPS);
}

#[test]
fn brute_charge_turn_rate_is_clamped() {
    let cfg = load_cfg();
    let mut state = SpecialState::new(SpecialKind::Brute);
    let own = Vec3::ZERO;
    let start_player = Vec3::new(
        (cfg.brute.charge_min_range + cfg.brute.charge_max_range) * 0.5,
        0.0,
        0.0,
    );
    let side_player = Vec3::new(0.0, 0.0, start_player.x);

    // Finish windup facing +X.
    loop {
        let d = state.tick(&cfg, own, start_player, true, false, DT, 0.0);
        if d.pose == SpecialPose::Charge {
            break;
        }
    }

    let max_turn = cfg.brute.turn_rate_deg.to_radians() * DT;
    let mut prev_dir = Vec3::X;
    let mut turned = false;
    loop {
        let d = state.tick(&cfg, own, side_player, true, false, DT, 0.0);
        if d.pose != SpecialPose::Charge {
            break;
        }
        let dir = d.velocity.expect("charge must set velocity").normalize();
        let angle = prev_dir.dot(dir).clamp(-1.0, 1.0).acos();
        assert!(
            angle <= max_turn + FLOAT_EPS,
            "turn {angle} exceeded max_turn {max_turn}"
        );
        if dir.z > 0.0 {
            turned = true;
        }
        prev_dir = dir;
    }
    assert!(turned, "brute should gradually turn toward the sidestepped player");
}
