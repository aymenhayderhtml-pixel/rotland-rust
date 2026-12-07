//! zombie brain chase tests.

use crate::zombie_brain_tests_common::*;

#[test]
fn an_idle_zombie_with_the_player_in_view_chases_toward_them() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 4.0); // 6 m straight ahead, in view

    let first = tick(&mut brain, &mut body, &r.world, Some(player));
    assert_eq!(first.state, ZombieState::Chase);

    let mut out = first;
    for _ in 0..60 {
        out = tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert_eq!(out.state, ZombieState::Chase);
    assert!(
        out.velocity.z < -1.0,
        "should walk toward the player (-Z), got {:?}",
        out.velocity
    );
    assert!(
        out.velocity.x.abs() < 1e-4,
        "no sideways drift, got {:?}",
        out.velocity
    );
    assert!(
        body.pos.z < start().pos.z - 1.0,
        "should have moved toward the player"
    );
}

#[test]
fn a_zombie_that_loses_the_player_goes_to_the_last_seen_spot_then_gives_up() {
    let r = rig();
    let mut brain = make_brain(&r, 1);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 4.0); // 6 m ahead
    for _ in 0..10 {
        tick(&mut brain, &mut body, &r.world, Some(player));
    }
    assert_eq!(brain.state(), ZombieState::Chase);

    // Then the player sprints away (7 m/s, faster than the zombie) until far out of sight. A real
    // player cannot teleport: sight is re-checked every 0.2 s (as in the C#), so a jump would be "seen".
    let mut runner = player;
    let mut t = 0.0_f32;
    let mut seen: Vec<ZombieState> = Vec::new();
    let mut investigate_at = None;
    while t < 60.0 {
        if runner.z > -200.0 {
            runner.z -= 7.0 * DT;
        }
        let out = tick(&mut brain, &mut body, &r.world, Some(runner));
        t += DT;
        assert_ne!(
            out.state,
            ZombieState::Attack,
            "a player out of view is not bitten"
        );
        if seen.last() != Some(&out.state) {
            seen.push(out.state);
        }
        if out.state == ZombieState::Investigate && investigate_at.is_none() {
            investigate_at = Some(t);
        }
        if out.state == ZombieState::Wander {
            break;
        }
    }
    assert_eq!(
        seen,
        vec![
            ZombieState::Chase,
            ZombieState::Investigate,
            ZombieState::Wander
        ]
    );

    // It keeps chasing for the memory time (6 s) after losing sight. The runner stays in view for about
    // 3 s first (from 6 m apart to past the 18 m sight range at 7 vs 2.6 m/s), so allow up to 4.5 s more.
    let lose = r.def.lose_target_time;
    let at = investigate_at.expect("should give up the chase");
    assert!(
        (lose..=lose + 4.5).contains(&at),
        "gave up at {at} s, memory is {lose} s"
    );
}
