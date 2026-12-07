use std::sync::{Arc, Mutex};

use game::DamageInfo;
use game::zombie::{AnimClip, BrainInput, HerdZombie, ZombieHorde, ZombieState};
use glam::Vec3;

use crate::zombie_extras_tests::{
    make_box, make_brain, rig, run_frame, sense, start, tick, Body,
};

#[test]
fn a_leg_hit_with_enough_damage_makes_a_crawler_that_moves_slower() {
    let r = rig();
    let mut brain = make_brain(&r, start().pos, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 4.0); // 6m ahead, within sight range (18m)

    // Running normally first
    let mut out = tick(&mut brain, &mut body, &r.world, Some(player));
    for _ in 0..60 {
        out = tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert!(!brain.is_crawler()); // assert 1
    assert_eq!(out.state, ZombieState::Chase); // assert 2
    assert_eq!(out.anim, AnimClip::Run); // assert 3
    let normal_speed = out.velocity.length();
    assert!(normal_speed > 2.0, "normal speed was {normal_speed}"); // assert 4

    // Apply a leg hit with strong damage (>= 20.0)
    let leg_damage = DamageInfo {
        amount: 25.0,
        leg_hit: true,
        hit_point: body.pos + Vec3::new(0.0, 0.2, 0.0),
        ..DamageInfo::new(25.0)
    };
    let hit_ctx = BrainInput {
        took_damage: Some(leg_damage),
        ..sense(body, &r.world, Some(player))
    };
    let hit_out = run_frame(&mut brain, &mut body, hit_ctx);
    assert!(brain.is_crawler()); // assert 5: became crawler
    assert_eq!(hit_out.anim, AnimClip::Hit); // assert 6: staggered
    assert!(hit_out.staggered); // assert 7

    // Wait out the stagger
    let mut last = hit_out;
    while last.staggered {
        last = tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert!(!last.staggered); // assert 8

    // Now chasing as a crawler: slower speed and crawl clip
    for _ in 0..60 {
        last = tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert_eq!(last.state, ZombieState::Chase); // assert 9
    assert_eq!(last.anim, AnimClip::Crawl); // assert 10: crawl clip!
    let crawl_speed = last.velocity.length();
    let expected_speed = r.tuning.crawler_speed; // 0.8 m/s
    assert!(
        (crawl_speed - expected_speed).abs() < 0.1,
        "crawl speed {crawl_speed} should match crawler_speed {expected_speed}"
    ); // assert 11
    assert!(crawl_speed < normal_speed * 0.5); // assert 12: much slower
}

#[test]
fn a_zombie_walking_into_a_wall_steers_around_it_not_through_it() {
    let mut r = rig();
    // Wall blocking direct path from (10, 0, 10) to (10, 0, 0):
    // Wall center at (10, 0, 5), width 4m (X: 8..12), thickness 0.4m (Z: 4.8..5.2), height 3m
    let wall_pos = Vec3::new(10.0, 0.0, 5.0);
    let wall_box = make_box(2.0, 3.0, 0.2);
    r.world.add_static(&[wall_box], wall_pos, 0.0, 1.0);

    let mut brain = make_brain(&r, start().pos, 1);
    let mut body = start();
    let goal = Vec3::new(10.0, 0.0, 0.0);

    // Goal behind the wall: zombie chases/investigates toward goal
    brain.force_state_for_test(ZombieState::Investigate);
    brain.set_goal_for_test(goal);

    let mut steered_sideways = false;
    let mut passed_wall = false;
    let mut frames = 0;

    while frames < 600 {
        // Up to 10 seconds
        let ctx = BrainInput {
            target: Some(goal),
            ..sense(body, &r.world, Some(goal))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        frames += 1;

        // Verify it NEVER steps inside the wall volume (X in 8.1..11.9 and Z in 4.85..5.15)
        let inside_wall = body.pos.x > 8.1 && body.pos.x < 11.9 && body.pos.z > 4.85 && body.pos.z < 5.15;
        assert!(!inside_wall, "zombie walked through the wall at {:?}", body.pos); // assert 1 per frame

        if out.velocity.x.abs() > 0.2 {
            steered_sideways = true;
        }

        if body.pos.z < 4.0 {
            passed_wall = true;
            break;
        }
    }

    assert!(steered_sideways, "feeler rays should steer sideways around the wall"); // assert 2
    assert!(passed_wall, "zombie should reach the other side of the wall (z < 4.0) within 10s"); // assert 3
    assert!(body.pos.z < 4.0); // assert 4
}

#[test]
fn a_stuck_zombie_escapes() {
    let mut r = rig();
    // Build a 3-sided trap blocking Left, Front, Right:
    // Zombie starts at (10, 0, 10) facing -Z.
    // Front wall at z = 9.0 (blocking -Z)
    let front_pos = Vec3::new(10.0, 0.0, 9.0);
    r.world.add_static(&[make_box(1.5, 2.0, 0.2)], front_pos, 0.0, 1.0);
    // Left wall at x = 9.0 (blocking -X)
    let left_pos = Vec3::new(9.0, 0.0, 10.0);
    r.world.add_static(&[make_box(0.2, 2.0, 1.5)], left_pos, 0.0, 1.0);
    // Right wall at x = 11.0 (blocking +X)
    let right_pos = Vec3::new(11.0, 0.0, 10.0);
    r.world.add_static(&[make_box(0.2, 2.0, 1.5)], right_pos, 0.0, 1.0);

    let mut brain = make_brain(&r, start().pos, 1);
    let mut body = start();
    let goal = Vec3::new(10.0, 0.0, 0.0); // directly ahead beyond front wall

    // Zombie wants to walk toward goal
    brain.force_state_for_test(ZombieState::Investigate);
    brain.set_goal_for_test(goal);

    assert!(!brain.is_escaping()); // assert 1: not escaping initially

    // Tick into the trap: front and sides are blocked (< 0.5m boxed clearance)
    let mut saw_escape = false;
    let mut escaped_pos = body.pos;
    for _ in 0..120 {
        let ctx = BrainInput {
            target: Some(goal),
            ..sense(body, &r.world, Some(goal))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        if brain.is_escaping() {
            saw_escape = true;
            // R78: velocity ramps toward the escape wish (accel limit), so allow more frames
            let mut escape_out = out;
            for _ in 0..40 {
                if escape_out.velocity.z > 0.0 {
                    break;
                }
                let esc_ctx = BrainInput {
                    target: Some(goal),
                    ..sense(body, &r.world, Some(goal))
                };
                escape_out = run_frame(&mut brain, &mut body, esc_ctx);
            }
            // The only open side is backward (+Z)
            assert!(escape_out.velocity.length() > 0.1); // assert 2: moving during escape
            assert!(escape_out.velocity.z > 0.0, "escape direction should head backward (+Z), got {:?}", escape_out.velocity); // assert 3
            escaped_pos = body.pos;
            break;
        }
    }
    assert!(saw_escape, "stuck zombie should trigger escape"); // assert 4

    // Run through the escape duration (~1.2s = 72 frames)
    for _ in 0..80 {
        let ctx = BrainInput {
            target: Some(goal),
            ..sense(body, &r.world, Some(goal))
        };
        run_frame(&mut brain, &mut body, ctx);
    }
    // The zombie backed out of the trap (+Z)
    assert!(body.pos.z > escaped_pos.z && body.pos.z > 10.1, "zombie moved out of trap, pos is {:?}", body.pos); // assert 5

    // Also test ZombieHorde shared wandering
    let horde = Arc::new(Mutex::new(ZombieHorde::new()));
    let mut horde_zombie_1 = make_brain(&r, Vec3::new(10.0, 0.0, 10.0), 10);
    let mut horde_zombie_2 = make_brain(&r, Vec3::new(11.0, 0.0, 10.0), 20);
    horde_zombie_1.set_horde(Some(Arc::clone(&horde)));
    horde_zombie_2.set_horde(Some(Arc::clone(&horde)));

    horde_zombie_1.force_state_for_test(ZombieState::Wander);
    let shared = horde.lock().unwrap().wander_target;
    assert!(shared.is_some()); // assert 6: first member picked shared spot

    horde_zombie_2.force_state_for_test(ZombieState::Wander);
    let target_2 = horde_zombie_2.goal();
    let shared_pt = shared.unwrap();
    let diff = Vec3::new(target_2.x - shared_pt.x, 0.0, target_2.z - shared_pt.z).length();
    assert!(diff <= 2.5, "second zombie wanders near shared spot, diff is {diff}"); // assert 7
}

#[test]
fn herd_chasing_zombie_alerts_idle_one_at_7m_not_at_9m() {
    let r = rig();
    let player = Vec3::new(10.0, 0.0, 2.0);

    // Chasing leader at (10, 0, 10)
    let leader_pos = Vec3::new(10.0, 0.0, 10.0);
    let chasing_info = [HerdZombie::new(leader_pos, ZombieState::Chase, player)];

    // Bystander 1: at 7m away (within Godot HerdRadius = 8m)
    let pos_7m = Vec3::new(10.0, 0.0, 17.0); // 7m away
    let mut brain_7m = make_brain(&r, pos_7m, 101);
    let mut body_7m = Body { pos: pos_7m, yaw: 0.0 };
    let ctx_7m = BrainInput {
        nearby_zombies: &chasing_info,
        ..sense(body_7m, &r.world, None)
    };
    let out_7m = run_frame(&mut brain_7m, &mut body_7m, ctx_7m);
    assert_eq!(out_7m.state, ZombieState::Chase); // alerted at 7 m

    // Bystander 2: at 9m away (outside Godot HerdRadius = 8m)
    let pos_9m = Vec3::new(10.0, 0.0, 19.0); // 9m away
    let mut brain_9m = make_brain(&r, pos_9m, 102);
    let mut body_9m = Body { pos: pos_9m, yaw: 0.0 };
    let ctx_9m = BrainInput {
        nearby_zombies: &chasing_info,
        ..sense(body_9m, &r.world, None)
    };
    let out_9m = run_frame(&mut brain_9m, &mut body_9m, ctx_9m);
    assert_eq!(out_9m.state, ZombieState::Idle); // not alerted at 9 m
}

#[test]
fn leg_hit_at_0_5m_becomes_crawler_at_1_2m_does_not() {
    let r = rig();
    let player = Vec3::new(10.0, 0.0, 4.0);

    // Zombie at feet y = 0.0
    // Hit 1: at y = 0.5m (below LegHitHeight 0.6m in ZombieBehaviourDef.cs:14)
    let mut brain_low = make_brain(&r, start().pos, 201);
    let mut body_low = start();
    let hit_low = DamageInfo {
        amount: 25.0,
        hit_point: body_low.pos + Vec3::new(0.0, 0.5, 0.0),
        ..DamageInfo::new(25.0)
    };
    let ctx_low = BrainInput {
        took_damage: Some(hit_low),
        ..sense(body_low, &r.world, Some(player))
    };
    run_frame(&mut brain_low, &mut body_low, ctx_low);
    assert!(brain_low.is_crawler(), "hit at 0.5m should turn zombie into crawler");

    // Hit 2: at y = 1.2m (above LegHitHeight 0.6m)
    let mut brain_high = make_brain(&r, start().pos, 202);
    let mut body_high = start();
    let hit_high = DamageInfo {
        amount: 25.0,
        hit_point: body_high.pos + Vec3::new(0.0, 1.2, 0.0),
        ..DamageInfo::new(25.0)
    };
    let ctx_high = BrainInput {
        took_damage: Some(hit_high),
        ..sense(body_high, &r.world, Some(player))
    };
    run_frame(&mut brain_high, &mut body_high, ctx_high);
    assert!(!brain_high.is_crawler(), "hit at 1.2m should not turn zombie into crawler");
}
