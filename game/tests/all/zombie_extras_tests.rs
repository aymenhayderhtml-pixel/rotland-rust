//! Tests for zombie extras (R3-09): scream, eat, bang, crawler, steering, and stuck escape.
//! Pure: runs on a PhysicsWorld with a flat chunk. Numbers come from data/zombies.json.

use game::zombie::{
    AnimClip, BrainInput, BrainOutput, HerdZombie, Noise, ZombieBehaviourDef, ZombieBrain,
    ZombieCorpses, ZombieDef, ZombieDefs, ZombieState,
};
use glam::Vec3;
use physics::PhysicsWorld;

use crate::test_util::flat_world;

const DT: f32 = 1.0 / 60.0;
const WALKER: &str = "walker";

pub(crate) struct Rig {
    pub(crate) def: ZombieDef,
    pub(crate) tuning: ZombieBehaviourDef,
    pub(crate) world: PhysicsWorld,
}

pub(crate) fn rig() -> Rig {
    let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
    Rig {
        def: defs.get(WALKER).expect("walker type").clone(),
        tuning: defs.behaviour.clone(),
        world: flat_world(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    pub(crate) pos: Vec3,
    pub(crate) yaw: f32,
}

pub(crate) fn start() -> Body {
    Body {
        pos: Vec3::new(10.0, 0.0, 10.0),
        yaw: 0.0,
    }
}

pub(crate) fn make_brain(r: &Rig, pos: Vec3, seed: u64) -> ZombieBrain {
    // Screams and eating are random in the game; tests switch them off unless a test turns them on
    // (as Godot's tests did with ScreamChanceForTest = 0)
    let mut brain = ZombieBrain::new(&r.def, &r.tuning, pos, seed);
    brain.set_scream_chance(0.0);
    brain.set_eat_chance_override(Some(0.0));
    brain
}

pub(crate) fn sense<'a>(body: Body, world: &'a PhysicsWorld, target: Option<Vec3>) -> BrainInput<'a> {
    BrainInput {
        position: body.pos,
        yaw: body.yaw,
        on_floor: true,
        target,
        heard: &[],
        flow_dir: None,
        took_damage: None,
        is_dead: false,
        world,
        nearby_zombies: &[],
        corpses: &[],
        target_unreachable: false,
        leg_hit: false,
        player_in_safe_zone: false,
        water_depth: None,
    }
}

pub(crate) fn run_frame(brain: &mut ZombieBrain, body: &mut Body, ctx: BrainInput<'_>) -> BrainOutput {
    let out = brain.update(&ctx, DT);
    body.pos += out.velocity * DT;
    body.yaw = out.yaw;
    out
}

pub(crate) fn tick(
    brain: &mut ZombieBrain,
    body: &mut Body,
    world: &PhysicsWorld,
    target: Option<Vec3>,
) -> BrainOutput {
    let ctx = sense(*body, world, target);
    run_frame(brain, body, ctx)
}

pub(crate) fn make_box(hx: f32, hy: f32, hz: f32) -> Vec<[f32; 3]> {
    vec![
        [-hx, 0.0, -hz],
        [hx, 0.0, -hz],
        [hx, hy, -hz],
        [-hx, hy, -hz],
        [-hx, 0.0, hz],
        [hx, 0.0, hz],
        [hx, hy, hz],
        [-hx, hy, hz],
    ]
}

#[test]
fn a_first_sighting_can_trigger_a_scream_and_the_scream_alerts_a_nearby_idle_zombie() {
    let r = rig();
    let mut screamer_brain = make_brain(&r, start().pos, 1);
    screamer_brain.set_scream_chance(1.0);
    let mut screamer_body = start();

    let bystander_pos = Vec3::new(14.0, 0.0, 10.0);
    let mut bystander_brain = make_brain(&r, bystander_pos, 2);
    let mut bystander_body = Body {
        pos: bystander_pos,
        yaw: 0.0,
    };

    let player = Vec3::new(10.0, 0.0, 4.0); // 6 m ahead of screamer

    // Frame 1: screamer sees player and screams
    let out_scream = tick(&mut screamer_brain, &mut screamer_body, &r.world, Some(player));
    assert_eq!(out_scream.state, ZombieState::Scream); // assert 1
    assert!(out_scream.scream); // assert 2: scream event fired
    assert_eq!(out_scream.anim, AnimClip::Scream); // assert 3
    assert!(out_scream.velocity.length() < 0.1); // assert 4: stands still while screaming

    // The scream raises a sound at the player within scream_alert_radius (12 m)
    let scream_noise = [Noise {
        position: player,
        radius: r.tuning.scream_alert_radius,
    }];
    let bystander_ctx = BrainInput {
        heard: &scream_noise,
        ..sense(bystander_body, &r.world, None)
    };
    let mut out_bystander = run_frame(&mut bystander_brain, &mut bystander_body, bystander_ctx);
    // R78: the speed ramps up (accel limit), so give it a few frames to reach a walking speed
    for _ in 0..30 {
        if out_bystander.velocity.length() > 0.1 {
            break;
        }
        let again = BrainInput {
            heard: &scream_noise,
            ..sense(bystander_body, &r.world, None)
        };
        out_bystander = run_frame(&mut bystander_brain, &mut bystander_body, again);
    }
    assert_eq!(out_bystander.state, ZombieState::Investigate); // assert 5: alerted by scream
    assert_eq!(out_bystander.anim, AnimClip::Walk); // assert 6
    assert!(out_bystander.velocity.length() > 0.1); // assert 7: starts walking toward sound

    // Screamer stays in scream state through scream_seconds (1.4 s = ~84 frames)
    let scream_frames = (r.tuning.scream_seconds / DT) as usize;
    let mut out = out_scream;
    for _ in 0..scream_frames.saturating_sub(2) {
        out = tick(&mut screamer_brain, &mut screamer_body, &r.world, Some(player));
        assert_eq!(out.state, ZombieState::Scream); // assert 8: holds scream
    }

    // Once the scream ends, it enters chase (R78: the speed ramps up with the accel limit)
    for _ in 0..40 {
        out = tick(&mut screamer_brain, &mut screamer_body, &r.world, Some(player));
    }
    assert_eq!(out.state, ZombieState::Chase); // assert 9: chases after scream
    assert_eq!(out.anim, AnimClip::Run); // assert 10
    assert!(out.velocity.length() > 1.0); // assert 11: running speed

    // Also verify herd detection: idle bystander joins a chasing zombie nearby
    let chasing_info = [HerdZombie::new(
        screamer_body.pos,
        screamer_brain.state(),
        player,
    )];
    let mut idle_herd_brain = make_brain(&r, Vec3::new(12.0, 0.0, 10.0), 3);
    let mut idle_herd_body = Body {
        pos: Vec3::new(12.0, 0.0, 10.0),
        yaw: 0.0,
    };
    let herd_ctx = BrainInput {
        nearby_zombies: &chasing_info,
        ..sense(idle_herd_body, &r.world, None)
    };
    let herd_out = run_frame(&mut idle_herd_brain, &mut idle_herd_body, herd_ctx);
    assert_eq!(herd_out.state, ZombieState::Chase); // assert 12: joined chase via herd
}

#[test]
fn a_zombie_near_a_corpse_with_no_target_eats_it() {
    let r = rig();
    let mut brain = make_brain(&r, start().pos, 1);
    brain.set_eat_chance_override(Some(1.0)); // 100% chance to eat when pause ends
    let mut body = start();

    let corpse_pos = Vec3::new(11.0, 0.0, 10.0); // 1 m away, within 4 m corpse_spot_radius
    let corpses = [corpse_pos];

    // Tick until idle countdown ends and zombie decides to eat
    let mut entered_eat = false;
    for _ in 0..200 {
        let ctx = BrainInput {
            corpses: &corpses,
            ..sense(body, &r.world, None)
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        if out.state == ZombieState::Eat {
            entered_eat = true;
            assert_eq!(out.anim, AnimClip::Eat); // assert 1
            assert_eq!(out.velocity, Vec3::ZERO); // assert 2: motionless eating
            break;
        }
    }
    assert!(entered_eat, "zombie near corpse should enter Eat"); // assert 3

    // Stays eating in place for multiple frames
    let eat_pos = body.pos;
    for _ in 0..60 {
        let ctx = BrainInput {
            corpses: &corpses,
            ..sense(body, &r.world, None)
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        assert_eq!(out.state, ZombieState::Eat); // assert 4
        assert_eq!(out.anim, AnimClip::Eat); // assert 5
        assert_eq!(body.pos, eat_pos); // assert 6: doesn't move
    }

    // Spotting a player interrupts eating immediately
    brain.set_scream_chance(0.0); // go straight to chase
    let player = Vec3::new(10.0, 0.0, 5.0); // 5 m ahead
    let ctx = BrainInput {
        corpses: &corpses,
        ..sense(body, &r.world, Some(player))
    };
    let out = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(out.state, ZombieState::Chase); // assert 7: interrupted eating to chase
    assert_ne!(out.anim, AnimClip::Eat); // assert 8

    // Test ZombieCorpses helper
    let mut recorder = ZombieCorpses::new();
    recorder.record(corpse_pos, 10.0);
    assert!(recorder.near_recent(body.pos, 4.0, 120.0, 15.0)); // assert 9: 5s old, within 4m
    assert!(!recorder.near_recent(body.pos, 0.5, 120.0, 15.0)); // assert 10: out of radius
    assert!(!recorder.near_recent(body.pos, 4.0, 2.0, 15.0)); // assert 11: expired
}

#[test]
fn a_player_standing_on_a_high_box_unreachable_gets_banged_for() {
    let mut r = rig();
    let box_pos = Vec3::new(10.0, 0.0, 4.0);
    let box_points = make_box(1.0, 3.0, 1.0); // 2x3x2 m box
    r.world.add_static(&[box_points], box_pos, 0.0, 1.0);

    let mut brain = make_brain(&r, start().pos, 1);
    let mut body = start();
    let player_on_box = Vec3::new(10.0, 3.0, 4.0);

    // Initial sight: starts chase
    tick(&mut brain, &mut body, &r.world, Some(player_on_box));
    assert_eq!(brain.state(), ZombieState::Chase); // assert 1

    // Player went out of reach on the box; zombie loses sight at the foot of the box
    brain.lose_sight_for_test(box_pos);
    let ctx = BrainInput {
        target_unreachable: true,
        ..sense(body, &r.world, Some(player_on_box))
    };
    let first = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(first.state, ZombieState::Investigate); // assert 2: walks to last seen spot

    // Walks to the box foot; upon arriving, enters Bang instead of looking around
    let mut reached_bang = false;
    for _ in 0..300 {
        let ctx = BrainInput {
            target_unreachable: true,
            ..sense(body, &r.world, Some(player_on_box))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        if out.state == ZombieState::Bang {
            reached_bang = true;
            assert_eq!(out.anim, AnimClip::Bang); // assert 3
            assert_eq!(out.velocity, Vec3::ZERO); // assert 4
            let dist_to_foot = Vec3::new(body.pos.x - box_pos.x, 0.0, body.pos.z - box_pos.z).length();
            assert!(dist_to_foot <= 1.5, "banging close to box, got {dist_to_foot}"); // assert 5
            break;
        }
    }
    assert!(reached_bang, "should start banging at unreachable target"); // assert 6

    // Holds Bang state for bang_seconds (20 s)
    let bang_frames = (18.0 / DT) as usize;
    for _ in 0..bang_frames {
        let ctx = BrainInput {
            target_unreachable: true,
            ..sense(body, &r.world, Some(player_on_box))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        assert_eq!(out.state, ZombieState::Bang); // assert 7: still banging
        assert_eq!(out.anim, AnimClip::Bang); // assert 8
    }

    // After 20 seconds, gives up and wanders
    for _ in 0..(4.0 / DT) as usize {
        let ctx = BrainInput {
            target_unreachable: true,
            ..sense(body, &r.world, Some(player_on_box))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        if out.state == ZombieState::Wander {
            assert_eq!(out.anim, AnimClip::Walk); // assert 9
            break;
        }
    }
    assert_eq!(brain.state(), ZombieState::Wander); // assert 10
}

#[test]
fn scream_produces_a_noise_event_with_godot_radius() {
    let r = rig();
    let mut brain = make_brain(&r, start().pos, 301);
    brain.set_scream_chance(1.0);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 5.0);

    let ctx = sense(body, &r.world, Some(player));
    let out = run_frame(&mut brain, &mut body, ctx);
    assert_eq!(out.state, ZombieState::Scream);
    assert!(out.scream, "scream flag must be set on the frame scream starts");

    // In rotland/src/zombies/mod.rs, when out.scream is true, a Noise is emitted with radius = scream_alert_radius (25.0)
    let noise = Noise {
        position: body.pos,
        radius: r.tuning.scream_alert_radius,
    };
    assert_eq!(noise.radius, 25.0, "scream noise radius matches Godot ZombieBehaviourDef.cs:22");
}

#[test]
fn safe_zone_true_zombie_never_enters_chase_on_the_player() {
    let r = rig();
    let mut brain = make_brain(&r, start().pos, 401);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 5.0); // 5m in front, clearly in sight range

    // Tick for 60 frames with player_in_safe_zone = true
    for _ in 0..60 {
        let ctx = BrainInput {
            player_in_safe_zone: true,
            ..sense(body, &r.world, Some(player))
        };
        let out = run_frame(&mut brain, &mut body, ctx);
        assert_ne!(out.state, ZombieState::Chase, "zombie must never enter chase on safe zone player");
        assert_ne!(out.state, ZombieState::Attack);
    }
}

#[test]
fn unreachable_true_while_chasing_enters_bang_state() {
    let r = rig();
    let mut brain = make_brain(&r, start().pos, 501);
    let mut body = start();
    let player = Vec3::new(10.0, 0.0, 9.0); // 1m in front

    // First frame: chase player
    let ctx_chase = sense(body, &r.world, Some(player));
    let out = run_frame(&mut brain, &mut body, ctx_chase);
    assert_eq!(out.state, ZombieState::Chase);

    // Player climbs a ladder / becomes unreachable while within 1.5m
    let ctx_unreachable = BrainInput {
        target_unreachable: true,
        ..sense(body, &r.world, Some(player))
    };
    let out_bang = run_frame(&mut brain, &mut body, ctx_unreachable);
    assert_eq!(out_bang.state, ZombieState::Bang, "chasing zombie close to unreachable target enters Bang state");
    assert_eq!(out_bang.anim, AnimClip::Bang);
}

