//! Integration tests for R58-05 siege hooks: director switch, zombie `bang_at`, and companion guard anchor.

use glam::IVec2;
use glam::Vec3;
use physics::{CHUNK_SAMPLES, PhysicsWorld};

use game::director::{Director, DirectorConfig, DirectorEvent, DirectorInput};
use game::guild::companion::{
    CompanionAnim, CompanionConfig, CompanionDraw, CompanionSquad, CompanionWorld,
};
use game::guild::{GuildRecruit, RecruitOrder, RecruitRole};
use game::zombie::{
    BrainInput, BrainOutput, ZombieBehaviourDef, ZombieBrain, ZombieDef, ZombieDefs, ZombieState,
};

const DT_BRAIN: f32 = 1.0 / 60.0;
const WALKER: &str = "walker";

struct Rig {
    def: ZombieDef,
    tuning: ZombieBehaviourDef,
    world: PhysicsWorld,
}

fn rig() -> Rig {
    let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
    Rig {
        def: defs.get(WALKER).expect("walker type").clone(),
        tuning: defs.behaviour.clone(),
        world: flat_world(),
    }
}

fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    world.add_ground_chunk(IVec2::new(0, 0), &heights);
    world
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Body {
    pos: Vec3,
    yaw: f32,
}

fn make_brain(r: &Rig, pos: Vec3, seed: u64) -> ZombieBrain {
    let mut brain = ZombieBrain::new(&r.def, &r.tuning, pos, seed);
    brain.set_scream_chance(0.0);
    brain.set_eat_chance_override(Some(0.0));
    brain
}

fn sense<'a>(body: Body, world: &'a PhysicsWorld, target: Option<Vec3>) -> BrainInput<'a> {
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

fn tick(
    brain: &mut ZombieBrain,
    body: &mut Body,
    world: &PhysicsWorld,
    target: Option<Vec3>,
) -> BrainOutput {
    let ctx = sense(*body, world, target);
    let out = brain.update(&ctx, DT_BRAIN);
    body.pos += out.velocity * DT_BRAIN;
    body.yaw = out.yaw;
    out
}

fn load_cfg() -> CompanionConfig {
    CompanionConfig::from_repo().expect("data/companions.json should load")
}

fn make_recruit(id: &str, name: &str, role: RecruitRole, order: RecruitOrder) -> GuildRecruit {
    let mut r = GuildRecruit::new(id, name, role, 1, 15, 100, 30);
    r.set_order(order);
    r
}

fn free_move(from: Vec3, step: Vec3) -> Vec3 {
    from + step
}

fn draw_for(squad: &CompanionSquad, id: &str) -> CompanionDraw {
    squad
        .draws()
        .find(|d| d.id == id)
        .expect("companion should exist")
}

#[test]
fn siege_hooks_director_default_disables_night_horde() {
    let cfg = DirectorConfig::load_default().expect("data/director.json must load");
    assert!(!cfg.rules.night_horde_enabled);
    let mut director = Director::new(cfg);

    let mut input = DirectorInput::new(10.0);
    input.is_night = true;
    input.player_in_camp = true;

    for _ in 0..12 {
        let out = director.update(&input);
        assert!(
            !out.events
                .iter()
                .any(|e| matches!(e, DirectorEvent::CampAttack { .. })),
            "default config must not emit CampAttack"
        );
    }
}

#[test]
fn siege_hooks_director_missing_key_defaults_false() {
    let json_text = r#"{
        "states": {
            "calm": { "durationDay": 10.0, "durationNight": 5.0, "durationCity": 5.0, "spawnRateMultiplier": 0.5, "maxActiveMultiplier": 0.5, "specialChance": 0.0 },
            "building": { "durationDay": 10.0, "durationNight": 5.0, "durationCity": 5.0, "spawnRateMultiplier": 1.0, "maxActiveMultiplier": 1.0, "specialChance": 0.1 },
            "wave": { "durationDay": 10.0, "durationNight": 5.0, "durationCity": 5.0, "spawnRateMultiplier": 2.0, "maxActiveMultiplier": 2.0, "specialChance": 0.2 },
            "relax": { "durationDay": 10.0, "durationNight": 5.0, "durationCity": 5.0, "spawnRateMultiplier": 0.2, "maxActiveMultiplier": 0.2, "specialChance": 0.0 }
        },
        "rules": {
            "lowHealthThreshold": 0.3, "nightHordeDelay": 15.0, "nightHordeSize": 10,
            "waveSizeDay": 5, "waveSizeNight": 8, "waveSizeCity": 12, "waveSizeNoise": 6
        },
        "specialZombies": {
            "brute": { "structureDamage": 50.0 },
            "screamer": { "callRadius": 60.0 },
            "crawler": { "hitboxScale": 0.5 }
        },
        "horde": {
            "speed": 2.0, "spacing": 1.5, "maxDistance": 10.0, "mergeDistance": 5.0,
            "cohesionWeight": 1.0, "separationWeight": 1.0, "alignmentWeight": 1.0
        }
    }"#;
    let custom = DirectorConfig::from_json(json_text).expect("old custom json should load");
    assert!(!custom.rules.night_horde_enabled);
}

#[test]
fn siege_hooks_director_enabled_emits_one_night_horde() {
    let mut cfg = DirectorConfig::load_default().expect("data/director.json must load");
    cfg.rules.night_horde_enabled = true;
    let mut director = Director::new(cfg);

    let mut input = DirectorInput::new(10.0);
    input.is_night = true;
    input.player_in_camp = true;

    let mut attacks = 0;
    for _ in 0..12 {
        let out = director.update(&input);
        for e in out.events {
            if matches!(e, DirectorEvent::CampAttack { .. }) {
                attacks += 1;
            }
        }
    }
    assert_eq!(attacks, 1);
}

#[test]
fn siege_hooks_bang_at_sets_investigate_and_reaches_bang() {
    let r = rig();
    let mut body = Body {
        pos: Vec3::new(10.0, 0.0, 10.0),
        yaw: 0.0,
    };
    let mut brain = make_brain(&r, body.pos, 1);
    let spot = Vec3::new(10.0, 0.0, 2.0);

    brain.bang_at(spot);
    assert_eq!(brain.state(), ZombieState::Investigate);
    assert_eq!(brain.goal(), spot);

    let mut reached_bang = false;
    for _ in 0..600 {
        let out = tick(&mut brain, &mut body, &r.world, None);
        if out.state == ZombieState::Bang {
            reached_bang = true;
            break;
        }
    }
    assert!(reached_bang, "zombie should arrive at spot and enter Bang");
}

#[test]
fn siege_hooks_bang_at_ignores_visible_player_en_route() {
    let r = rig();
    let mut body = Body {
        pos: Vec3::new(10.0, 0.0, 10.0),
        yaw: 0.0,
    };
    let mut brain = make_brain(&r, body.pos, 2);
    let spot = Vec3::new(10.0, 0.0, 0.0);
    let visible_player = Some(Vec3::new(10.0, 0.0, 5.0));

    brain.bang_at(spot);

    let mut reached_bang = false;
    for _ in 0..600 {
        let out = tick(&mut brain, &mut body, &r.world, visible_player);
        assert_ne!(
            out.state,
            ZombieState::Chase,
            "bang_at should ignore visible player while walking to spot"
        );
        if out.state == ZombieState::Bang {
            reached_bang = true;
            break;
        }
    }
    assert!(
        reached_bang,
        "zombie should still reach Bang when player is visible en route"
    );
}

#[test]
fn siege_hooks_bang_at_dead_brain_stays_dead() {
    let r = rig();
    let body = Body {
        pos: Vec3::new(10.0, 0.0, 10.0),
        yaw: 0.0,
    };
    let mut brain = make_brain(&r, body.pos, 3);
    let mut dead_ctx = sense(body, &r.world, None);
    dead_ctx.is_dead = true;
    let out = brain.update(&dead_ctx, DT_BRAIN);
    assert_eq!(out.state, ZombieState::Dead);

    brain.bang_at(Vec3::new(10.0, 0.0, 0.0));
    assert_eq!(brain.state(), ZombieState::Dead);
}

#[test]
fn siege_hooks_guard_anchor_default_and_setter() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    assert_eq!(squad.guard_anchor(), None);

    let anchor = Vec3::new(0.0, 0.0, -17.0);
    squad.set_guard_anchor(Some(anchor));
    assert_eq!(squad.guard_anchor(), Some(anchor));

    squad.set_guard_anchor(None);
    assert_eq!(squad.guard_anchor(), None);
}

#[test]
fn siege_hooks_guard_holds_anchor_and_returns_when_cleared() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("g1", "Elena", RecruitRole::Guard, RecruitOrder::Guard)];
    let camp = Vec3::ZERO;
    squad.sync(&hired, camp);

    let anchor = Vec3::new(0.0, 0.0, -17.0);
    squad.set_guard_anchor(Some(anchor));

    let world = CompanionWorld {
        player: Vec3::new(5.0, 0.0, 5.0),
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp,
        zombies: &[],
    };
    let mut events = Vec::new();
    let dt = 0.05;
    for _ in 0..200 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let at_post = draw_for(&squad, "g1");
    let dist_to_anchor = at_post.position.distance(anchor);
    assert!(
        dist_to_anchor <= 2.0,
        "expected Guard near anchor {anchor:?} (slot offset 1.6), got {:?} (dist {dist_to_anchor})",
        at_post.position
    );
    assert_eq!(at_post.anim, CompanionAnim::Idle);

    squad.set_guard_anchor(None);
    for _ in 0..400 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let back_at_camp = draw_for(&squad, "g1");
    let dist_from_camp = back_at_camp.position.distance(camp);
    assert!(
        dist_from_camp <= cfg.guard_radius + 1e-3,
        "expected Guard back within guard_radius ({}) after clearing anchor, got {dist_from_camp}",
        cfg.guard_radius
    );
}

#[test]
fn siege_hooks_follow_and_stay_ignore_guard_anchor() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [
        make_recruit("f1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow),
        make_recruit("s1", "Sam", RecruitRole::Fighter, RecruitOrder::Stay),
    ];
    let camp = Vec3::ZERO;
    squad.sync(&hired, camp);

    let anchor = Vec3::new(0.0, 0.0, -17.0);
    squad.set_guard_anchor(Some(anchor));

    let world = CompanionWorld {
        player: Vec3::new(0.0, 0.0, -5.0),
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp,
        zombies: &[],
    };
    let mut events = Vec::new();
    let dt = 0.05;
    for _ in 0..200 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let follower = draw_for(&squad, "f1");
    let expected_follow = Vec3::new(cfg.follow_distance, 0.0, -5.0 + cfg.follow_distance * 0.3);
    assert!(
        follower.position.distance(expected_follow) < 0.35,
        "Follow recruit should ignore guard anchor and stay near {expected_follow:?}, got {:?}",
        follower.position
    );

    let stayer = draw_for(&squad, "s1");
    assert!(
        stayer.position.distance(camp) <= 2.0,
        "Stay recruit should ignore guard anchor and stay near camp, got {:?}",
        stayer.position
    );
    assert!(
        stayer.position.distance(anchor) > 10.0,
        "Stay recruit should not move to guard anchor"
    );
}
