//! Tests of the tamed horse's hunger in play and of the walk gate while mounted (R52-07c).
//! Names contain `ride_play`.

use glam::Vec3;
use physics::PhysicsWorld;
use game::horses::ride::Gait;
use world::WorldGenerator;

use super::tests::sim_with_horse;
use crate::horse_view::{HorseFrame, PlayerHorseState, walk_tamed};

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads")
}

#[test]
fn ride_play_care_fed_falls_on_foot_and_faster_when_galloping_under_a_rider() {
    let mut sim = sim_with_horse(0.0, true);
    let fall = sim.care_cfg.fed_fall_per_sec;
    let drain = sim.care_cfg.gallop_fed_drain_per_sec;
    assert!(fall > 0.0 && drain > 0.0, "the care numbers come from data/horse_care.json");
    sim.care.fed = 50.0;
    sim.tick_care(10.0, false);
    let on_foot = 50.0 - sim.care.fed;
    assert!((on_foot - fall * 10.0).abs() < 1e-3, "on foot, fed falls by the idle rate: {on_foot}");

    sim.care.fed = 50.0;
    sim.ride.gait = Gait::Trot;
    sim.tick_care(10.0, true);
    let trot = 50.0 - sim.care.fed;
    assert!((trot - fall * 10.0).abs() < 1e-3, "trotting under the rider falls at the idle rate: {trot}");

    sim.care.fed = 50.0;
    sim.ride.gait = Gait::Gallop;
    sim.tick_care(10.0, true);
    let gallop = 50.0 - sim.care.fed;
    assert!((gallop - (fall + drain) * 10.0).abs() < 1e-3, "a gallop under the rider adds the drain: {gallop}");
}

#[test]
fn ride_play_care_fed_is_not_ticked_without_a_tamed_horse() {
    let mut sim = sim_with_horse(0.0, true);
    sim.tamed = None;
    sim.care.fed = 50.0;
    sim.tick_care(10.0, true);
    assert_eq!(sim.care.fed, 50.0, "no tamed horse, no hunger");
}

#[test]
fn ride_play_no_tamed_walk_step_while_mounted() {
    let wgen = world();
    let physics = PhysicsWorld::new();
    let ground = |_: f32, _: f32| 0.0;
    let mut sim = sim_with_horse(0.0, true);
    let frame = |ridden: bool| HorseFrame {
        dt: 0.1,
        player: Vec3::new(2.0, 0.0, 0.0),
        pc: PlayerHorseState::default(),
        camera_forward: Vec3::NEG_Z,
        on_surface: true,
        ridden,
        wgen: &wgen,
        ground: &ground,
        physics: &physics,
        mover: crate::horse_tame_play::follow::horse_mover(),
    };
    for _ in 0..30 {
        walk_tamed(&mut sim, &frame(true));
    }
    assert_eq!(sim.tamed_steps, 0, "mounted: the tamed walk step never runs");
    walk_tamed(&mut sim, &frame(false));
    assert_eq!(sim.tamed_steps, 1, "on foot: the step runs (the counter works)");
}
