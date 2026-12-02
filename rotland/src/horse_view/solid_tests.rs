//! A wild horse runs at a real tree collider from `assets/models.pack` and never enters it (R52-05).
//! It may stop against the trunk or walk round it, but must not pass through.

use game::horse_herds::HerdStepConfig;
use game::horses::HorseConfig;
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use world::HerdSpot;

use super::sim::{HorseSim, PlayerHorseState};

/// Capsule radius is 0.6 m: a horse centre closer than this to the trunk box would be inside it.
/// The margin is a little under 0.6 so a horse resting exactly at the capsule gap is not a failure.
const MARGIN_M: f32 = 0.55;

#[test]
fn solid_horse_real_tree_collider_is_never_entered() {
    let pack = pack::ModelPack::load(paths::repo_path("assets/models.pack")).expect("load models.pack");
    let model = pack.find("tree_pine_01").expect("tree_pine_01 is in models.pack");
    let shapes: Vec<Vec<[f32; 3]>> = model.colliders.iter().map(|c| c.points.clone()).collect();
    assert!(!shapes.is_empty(), "tree_pine_01 has no colliders in models.pack");

    let tree = Vec3::new(10.0, 0.0, 0.0);
    let mut physics = PhysicsWorld::new();
    physics.add_static(&shapes, tree, 0.0, 1.0);
    // Footprint of the collider in world space (the trunk), grown by the margin.
    let pts = shapes.iter().flatten();
    let (min_x, max_x) = pts.clone().map(|p| p[0]).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let (min_z, max_z) = pts.map(|p| p[2]).fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
    let (lo_x, hi_x) = (tree.x + min_x - MARGIN_M, tree.x + max_x + MARGIN_M);
    let (lo_z, hi_z) = (tree.z + min_z - MARGIN_M, tree.z + max_z + MARGIN_M);

    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    let spot = HerdSpot { herd_uid: 9, center: Vec3::ZERO, member_offsets: vec![(9001, Vec3::ZERO, 0)] };
    let player = Vec3::new(0.0, 0.0, -30.0);
    sim.refresh(&[spot], player);
    sim.herds.spook_herd(9, Vec3::new(-20.0, 0.0, 0.0));
    let body = CharacterMover::new(0.6, 1.6);

    let mut furthest = f32::MIN;
    for frame in 0..80 {
        sim.step_in_world(0.05, player, PlayerHorseState::default(), &|_, _| 0.0, &|_, _| false, &physics, &body);
        let p = sim.herds.horses().next().expect("one horse").position;
        furthest = furthest.max(p.x);
        let inside = p.x > lo_x && p.x < hi_x && p.z > lo_z && p.z < hi_z;
        assert!(!inside, "frame {frame}: the horse entered the tree at {p:?}");
    }
    println!("solid_horse pack tree: furthest x {furthest:.3} m, tree at x {:.3} m", tree.x);
    assert!(furthest > 4.0, "the horse did not run at the tree (furthest x {furthest:.3} m)");
}
