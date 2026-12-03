//! R53-06: a lured zombie walks to the horse, not the player, and never bites. Pure, no window.
//! Same rig as zombie_brain_tests (walker numbers from data/zombies.json, a flat world).

use game::zombie::{BrainInput, ZombieBrain, ZombieDefs};
use glam::{IVec2, Vec3};
use physics::{CHUNK_SAMPLES, PhysicsWorld};

const DT: f32 = 1.0 / 60.0;

fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    world.add_ground_chunk(IVec2::new(0, 0), &heights);
    world
}

fn walker_brain(start: Vec3) -> ZombieBrain {
    let defs = ZombieDefs::load_default().expect("data/zombies.json must load");
    let def = defs.get("walker").expect("walker type").clone();
    let mut brain = ZombieBrain::new(&def, &defs.behaviour, start, 7);
    brain.set_scream_chance(0.0);
    brain.set_eat_chance_override(Some(0.0));
    brain
}

/// Runs `frames` frames with the player at `player` (or none), moving the body by the brain's
/// velocity. Returns the final position and whether any frame produced a bite.
fn run(brain: &mut ZombieBrain, world: &PhysicsWorld, start: Vec3, player: Option<Vec3>, frames: usize) -> (Vec3, bool) {
    let mut pos = start;
    let mut yaw = 0.0f32;
    let mut bit = false;
    for _ in 0..frames {
        let input = BrainInput {
            position: pos,
            yaw,
            on_floor: true,
            target: player,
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
        };
        let out = brain.update(&input, DT);
        bit |= out.attack_hit.is_some();
        pos += out.velocity * DT;
        yaw = out.yaw;
    }
    (pos, bit)
}

#[test]
fn horse_zombie_hits_lured_zombie_walks_to_horse() {
    let world = flat_world();
    let start = Vec3::new(10.0, 0.0, 10.0);
    let horse = Vec3::new(-30.0, 0.0, 10.0);
    let player = Vec3::new(10.0, 0.0, 60.0);
    let mut brain = walker_brain(start);
    brain.set_lure(Some(horse));
    let (end, bit) = run(&mut brain, &world, start, Some(player), 600);
    let before = (start - horse).length();
    let after = (end - horse).length();
    assert!(after < before - 10.0, "distance to horse {before} -> {after}: the zombie did not walk to it");
    assert!(!bit, "a lured zombie must not bite the player");
}

#[test]
fn horse_zombie_hits_lured_zombie_never_bites_adjacent_player() {
    let world = flat_world();
    let start = Vec3::new(10.0, 0.0, 10.0);
    let player = Vec3::new(10.0, 0.0, 11.0);

    // Control: without a lure the zombie bites the player standing next to it.
    let mut free = walker_brain(start);
    let (_, free_bit) = run(&mut free, &world, start, Some(player), 300);
    assert!(free_bit, "control: an unlured zombie next to the player should bite");

    let mut lured = walker_brain(start);
    lured.set_lure(Some(Vec3::new(-30.0, 0.0, 10.0)));
    let (_, lured_bit) = run(&mut lured, &world, start, Some(player), 300);
    assert!(!lured_bit, "a lured zombie bit the player");
}
