//! Night stalker wiring (R61-11): the walk glue, the no-scream rule and the spawn-kind swap.
//! Pure, no window. Numbers come from data/stalker.json and data/zombies.json.

use game::zombie::{
    BrainInput, StalkerConfig, ZombieBehaviourDef, ZombieBrain, ZombieDefs, ZombieState,
    is_stalker, may_spawn, pick_or_repick, stalker_step, stalker_wish,
};
use glam::{IVec2, Vec2, Vec3};
use physics::{CHUNK_SAMPLES, PhysicsWorld};

const DT: f32 = 1.0 / 60.0;

fn cfg() -> StalkerConfig {
    let text = std::fs::read_to_string(paths::repo_path("data/stalker.json")).unwrap();
    StalkerConfig::from_json(&text).expect("data/stalker.json loads")
}

fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    world.add_ground_chunk(IVec2::new(0, 0), &heights);
    world
}

#[test]
fn stalker_wiring_rush_gives_chase_speed() {
    let c = cfg();
    // The player stands 5 m east of the stalker (within rush range), facing anywhere.
    let to_player = Vec2::new(5.0, 0.0);
    let step = stalker_step(&c, to_player, Vec2::new(-1.0, 0.0), 5.0);
    assert!(step.rush, "close range always rushes");
    assert_eq!(step.speed, c.rush_speed);
    let wish = stalker_wish(step, Vec2::X);
    assert!((wish.length() - c.rush_speed).abs() < 1e-4, "rush walks at the rush speed");
    assert_eq!(wish.y, 0.0, "the walk stays flat");
}

#[test]
fn stalker_wiring_frozen_when_seen_far() {
    let c = cfg();
    // 20 m away (beyond rush range); the player faces the stalker, so the view cone covers it.
    let to_player = Vec2::new(-20.0, 0.0); // stalker -> player points west
    let facing_stalker = Vec2::new(1.0, 0.0); // player looks east, at the stalker
    let step = stalker_step(&c, to_player, facing_stalker, 20.0);
    assert!(!step.rush);
    assert_eq!(step.speed, 0.0, "frozen while seen");
    assert_eq!(stalker_wish(step, Vec2::X), Vec3::ZERO, "stands still");
}

#[test]
fn stalker_wiring_creeping_uses_sneak_speed() {
    let c = cfg();
    // 20 m away, the player looks the other way: the stalker creeps at sneak speed toward the player.
    let to_player = Vec2::new(-20.0, 0.0);
    let facing_away = Vec2::new(-1.0, 0.0);
    let step = stalker_step(&c, to_player, facing_away, 20.0);
    assert!(!step.rush);
    assert_eq!(step.speed, c.sneak_speed);
    let wish = stalker_wish(step, Vec2::new(-1.0, 0.0));
    assert!((wish.length() - c.sneak_speed).abs() < 1e-4, "creeps at the sneak speed");
    assert!(wish.x < 0.0, "walks toward the player");
}

#[test]
fn stalker_wiring_no_scream_for_stalker() {
    let defs = ZombieDefs::load_default().expect("data/zombies.json loads");
    let def = defs.get("stalker").expect("stalker type").clone();
    let tuning: ZombieBehaviourDef = defs.behaviour.clone();
    let world = flat_world();
    let start = Vec3::new(10.0, 0.0, 10.0);
    let mut brain = ZombieBrain::new(&def, &tuning, start, 11);
    // Even with a forced scream chance, the stalker must never scream.
    brain.set_scream_chance(1.0);
    brain.set_stalker(cfg());
    // The player stands 6 m away and then 1.2 m away (close enough to bite) for a while.
    for distance in [6.0_f32, 1.2] {
        for _ in 0..300 {
            let target = start + Vec3::new(distance, 0.0, 0.0);
            let ctx = BrainInput {
                position: start,
                yaw: 0.0,
                on_floor: true,
                target: Some(target),
                heard: &[],
                flow_dir: None,
                took_damage: None,
                is_dead: false,
                world: &world,
                nearby_zombies: &[],
                corpses: &[],
                target_unreachable: false,
                leg_hit: false,
                player_in_safe_zone: false,
                water_depth: None,
            };
            let out = brain.update(&ctx, DT);
            assert!(!out.scream, "a stalker never screams");
            assert_ne!(out.state, ZombieState::Scream);
        }
    }
}

#[test]
fn stalker_wiring_spawn_refused_by_day_and_cap() {
    let c = cfg();
    assert!(!may_spawn(0, c.max_alive, false), "no stalker by day");
    assert!(!may_spawn(c.max_alive, c.max_alive, true), "the cap stops a second one");
    assert!(may_spawn(0, c.max_alive, true), "one at night under the cap");
    assert!(is_stalker("stalker"));
    assert_eq!(pick_or_repick("stalker", false), "walker", "a refused stalker is swapped");
    assert_eq!(pick_or_repick("stalker", true), "stalker", "an allowed stalker stays");
    assert_eq!(pick_or_repick("runner", false), "runner", "other kinds are never swapped");
}
