//! zombie brain combat tests.

use crate::zombie_brain_tests_common::*;

#[test]
fn a_zombie_in_bite_range_bites_once_after_the_windup() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 9.0); // 1 m away, inside the 1.4 m attack range

    tick(&mut brain, &mut body, &r.world, Some(player)); // sees the player: chase
    let first_attack = tick(&mut brain, &mut body, &r.world, Some(player)); // in range: attack starts
    assert_eq!(first_attack.state, ZombieState::Attack);

    let windup = r.def.attack_windup;
    let mut elapsed = 0.0_f32;
    let mut hits = Vec::new();
    while elapsed < windup + 0.5 {
        let out = tick(&mut brain, &mut body, &r.world, Some(player));
        elapsed += DT;
        assert_eq!(
            out.state,
            ZombieState::Attack,
            "stays in attack through the windup and cooldown"
        );
        if let Some(hit) = out.attack_hit {
            hits.push((elapsed, hit));
        }
    }
    assert_eq!(hits.len(), 1, "one bite in the window, got {hits:?}");
    let (when, hit) = hits[0];
    assert!(
        (when - windup).abs() <= 2.0 * DT,
        "bite at {when} s, windup is {windup} s"
    );
    assert_eq!(hit.damage, r.def.attack_damage);
}

#[test]
fn a_light_hit_flinches_the_zombie_and_alerts_it() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let attacker = Vec3::new(10.0, 0.0, -200.0); // out of view, but the hit says where it came from
    let light = DamageInfo::new(10.0);
    assert!(
        light.amount < r.tuning.strong_hit_damage,
        "test needs a light hit"
    );

    let ctx = BrainInput {
        took_damage: Some(light),
        ..sense(body, &r.world, Some(attacker))
    };
    let out = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(out.anim, AnimClip::Hit);
    assert!(!out.staggered, "a light hit does not stagger");
    assert_eq!(out.state, ZombieState::Chase, "a hit alerts the zombie");

    let next = tick(&mut brain, &mut body, &r.world, Some(attacker));
    assert_ne!(next.anim, AnimClip::Hit, "the flinch is one frame");
}

#[test]
fn a_strong_hit_staggers_the_zombie_for_a_moment_then_it_walks_on() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, -5.0); // 15 m ahead: in view, out of bite range
    for _ in 0..60 {
        tick(&mut brain, &mut body, &r.world, Some(player));
    }
    let before = tick(&mut brain, &mut body, &r.world, Some(player));
    let speed_before = before.velocity.length();
    assert!(
        speed_before > 2.0,
        "should be chasing at speed, got {speed_before}"
    );

    let strong = DamageInfo::new(r.tuning.strong_hit_damage);
    let ctx = BrainInput {
        took_damage: Some(strong),
        ..sense(body, &r.world, Some(player))
    };
    let hit = run_frame(&mut brain, &mut body, ctx);
    assert!(hit.staggered, "a strong hit staggers");
    assert_eq!(hit.anim, AnimClip::Hit);
    assert!(
        hit.velocity.length() < speed_before * 0.9,
        "the walk eases to a stop, got {:?} from {speed_before}",
        hit.velocity
    );

    // Counts the frames until the stagger ends: about the stagger time from the data
    let mut staggered_frames = 0;
    loop {
        let out = tick(&mut brain, &mut body, &r.world, Some(player));
        if !out.staggered {
            break;
        }
        staggered_frames += 1;
        assert!(staggered_frames < 600, "the stagger never ended");
    }
    let secs = (staggered_frames + 1) as f32 * DT;
    let stagger = r.tuning.stagger_fallback_seconds;
    assert!(
        (secs - stagger).abs() <= 2.0 * DT,
        "stagger lasted {secs} s, data says {stagger} s"
    );

    let mut last = hit;
    for _ in 0..60 {
        last = tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert!(
        last.velocity.length() > 2.0,
        "walks on after the stagger, got {:?}",
        last.velocity
    );
}

#[test]
fn zero_health_is_dead_and_the_zombie_stops_for_good() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 4.0);
    for _ in 0..60 {
        tick(&mut brain, &mut body, &r.world, Some(player));
    }

    let ctx = BrainInput {
        is_dead: true,
        ..sense(body, &r.world, Some(player))
    };
    let out = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(out.state, ZombieState::Dead);
    assert_eq!(out.velocity, Vec3::ZERO);
    assert_eq!(out.anim, AnimClip::Die);
    assert!(out.attack_hit.is_none());

    let resting = body;
    for _ in 0..120 {
        let o = tick(&mut brain, &mut body, &r.world, Some(player));
        assert_eq!(o.state, ZombieState::Dead, "death is final");
        assert_eq!(o.velocity, Vec3::ZERO);
    }
    assert_eq!(body.pos, resting.pos, "a dead zombie does not move");
}
