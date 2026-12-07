//! zombie brain sense tests.

use crate::zombie_brain_tests_common::*;

#[test]
fn a_heard_noise_sends_an_idle_zombie_to_investigate_it() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let noise_at = Vec3::new(10.0, 0.0, -20.0); // 30 m away, straight ahead
    let heard = [Noise {
        position: noise_at,
        radius: 50.0,
    }]; // hearing reaches 50 m
    let ctx = BrainInput {
        heard: &heard,
        ..sense(body, &r.world, None)
    };
    let first = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(first.state, ZombieState::Investigate);

    // It walks toward the noise, looks about at the spot, then wanders on
    let mut seen = vec![first.state];
    let mut walked_toward = false;
    let mut t = 0.0_f32;
    while t < 40.0 {
        let out = tick(&mut brain, &mut body, &r.world, None);
        t += DT;
        if out.velocity.z < -0.5 {
            walked_toward = true;
        }
        if seen.last() != Some(&out.state) {
            seen.push(out.state);
        }
        if out.state == ZombieState::Wander {
            break;
        }
    }
    assert!(walked_toward, "should walk toward -Z, where the noise was");
    assert_eq!(seen, vec![ZombieState::Investigate, ZombieState::Wander]);

    // A sound beyond its hearing changes nothing
    let mut deaf = make_brain(&r, 2);
    let mut deaf_body = start();
    let faint = [Noise {
        position: noise_at,
        radius: 0.5,
    }];
    let ctx = BrainInput {
        heard: &faint,
        ..sense(deaf_body, &r.world, None)
    };
    assert_eq!(
        run_frame(&mut deaf, &mut deaf_body, ctx).state,
        ZombieState::Idle
    );
}

#[test]
fn the_same_seed_gives_the_same_wander_path() {
    let r = rig();
    let walk = |seed: u64| -> Vec<(Vec3, Vec3, f32)> {
        let mut brain = make_brain(&r, seed);
        let mut body = start();
        (0..60 * 40)
            .map(|_| {
                let out = tick(&mut brain, &mut body, &r.world, None);
                (body.pos, out.velocity, out.yaw)
            })
            .collect()
    };

    let a = walk(7);
    let b = walk(7);
    let c = walk(8);
    assert_eq!(a, b, "the same seed must give the same path");
    assert_ne!(a, c, "a different seed should wander differently");

    let home = start().pos;
    assert!(
        a.iter().any(|(p, _, _)| (*p - home).length() > 1.0),
        "the zombie should have wandered off"
    );
}
