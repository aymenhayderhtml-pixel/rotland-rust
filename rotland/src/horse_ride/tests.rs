//! Riding tests (R52-07a). Names contain `ride_play`, so `tools/gate.sh --test ride_play` runs them.

use engine::Input;
use game::Riding;
use game::horse_herds::HerdStepConfig;
use game::horses::ride::{Gait, RideConfig};
use game::horses::{HorseCoat, HorseConfig, HorseMode, TamedHorse};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::LakeZone;

use super::camera::chase_for;
use super::controls::read;
use super::motion::{flat_forward, flat_right, walk};
use super::mount::{RidePhase, request_dismount, request_mount};
use super::is_busy;
use super::run::{RideRun, RideStats, RunPhase, verdict};
use crate::horse_view::HorseSim;

/// A sim with one tamed horse at the origin, facing -Z, moving at `speed`.
fn sim_with_horse(speed: f32, saddled: bool) -> HorseSim {
    let mut sim = HorseSim::new(HorseConfig::default(), HerdStepConfig::default());
    sim.tamed = Some(TamedHorse {
        id: 7,
        wild_uid: Some(7),
        coat: HorseCoat::all()[0],
        name: "Test".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::ZERO,
        yaw: 0.0,
        clip: "idle".to_string(),
        speed,
    });
    sim.care.saddled = saddled;
    sim
}

#[test]
fn ride_play_mount_refusals_and_the_allowed_case() {
    let mut sim = sim_with_horse(0.0, false);
    assert_eq!(request_mount(&mut sim, 1.0), Err("The horse needs a saddle"));
    assert_eq!(sim.ride_phase, RidePhase::Off, "a refused mount starts nothing");
    sim.care.saddled = true;
    assert_eq!(request_mount(&mut sim, 3.0), Err("Get closer to the horse"), "2.5 m is the reach");
    sim.tamed.as_mut().expect("horse").speed = 2.0;
    assert_eq!(request_mount(&mut sim, 1.0), Err("Stop the horse first"), "1.6 m/s is the most");
    sim.tamed.as_mut().expect("horse").speed = 0.0;
    assert_eq!(request_mount(&mut sim, 1.0), Ok(()));
    assert_eq!(sim.ride_phase, RidePhase::Mounting(0.0));
}

#[test]
fn ride_play_dismount_refused_at_gallop_allowed_at_trot() {
    let mut sim = sim_with_horse(9.0, true);
    assert!(request_dismount(&mut sim).is_err(), "no getting off at a gallop");
    assert_eq!(sim.ride_phase, RidePhase::Off);
    sim.tamed.as_mut().expect("horse").speed = 4.0;
    assert_eq!(request_dismount(&mut sim), Ok(()), "4.0 m/s (trot) is allowed");
    assert_eq!(sim.ride_phase, RidePhase::Dismounting(0.0));
}

#[test]
fn ride_play_controls_map_the_real_keys() {
    let keys = game::InputBindings::default();
    let mut input = Input::default();
    input.script_hold(keys.move_forward, true);
    input.script_hold(keys.sprint, true);
    let c = read(&input, &keys);
    assert_eq!(c.wanted_gait(), Gait::Gallop, "W + Shift gallops");

    input.script_release_all();
    input.script_hold(keys.move_forward, true);
    input.script_hold(keys.crouch, true);
    assert_eq!(read(&input, &keys).wanted_gait(), Gait::Walk, "W + C walks");

    input.script_release_all();
    input.script_hold(keys.move_forward, true);
    assert_eq!(read(&input, &keys).wanted_gait(), Gait::Trot, "W trots");

    input.script_release_all();
    input.script_hold(keys.move_left, true);
    assert_eq!(read(&input, &keys).turn, -1.0, "A turns left");
    input.script_hold(keys.move_right, true);
    assert_eq!(read(&input, &keys).turn, 0.0, "A and D together cancel");
    input.script_release_all();
    input.script_hold(keys.move_right, true);
    assert_eq!(read(&input, &keys).turn, 1.0, "D turns right");
    assert_eq!(read(&input, &keys).wanted_gait(), Gait::Idle, "no W is idle");
}

#[test]
fn ride_play_d_turns_the_horse_to_its_right() {
    let right = flat_right(0.0);
    assert!((right - Vec3::X).length() < 1e-5, "facing -Z, the right hand is +X");
    assert!((flat_forward(0.0) + Vec3::Z).length() < 1e-5, "yaw 0 faces -Z");
    // A right turn lowers the yaw: the forward then points towards the right
    let turned = flat_forward(-0.2);
    assert!(turned.dot(right) > 0.0, "after D the nose points right");
}

#[test]
fn ride_play_horse_stopped_by_a_pack_tree_collider() {
    let pack = pack::ModelPack::load(paths::repo_path("assets/models.pack")).expect("load models.pack");
    let model = pack.find("tree_pine_01").expect("tree_pine_01 is in models.pack");
    let shapes: Vec<Vec<[f32; 3]>> = model.colliders.iter().map(|c| c.points.clone()).collect();
    assert!(!shapes.is_empty(), "tree_pine_01 has no colliders in models.pack");
    let tree = Vec3::new(10.0, 0.0, 0.0);
    let mut physics = PhysicsWorld::new();
    physics.add_static(&shapes, tree, 0.0, 1.0);
    let pts = shapes.iter().flatten();
    let (min_x, max_x) = pts.clone().map(|p| p[0]).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let (min_z, max_z) = pts.map(|p| p[2]).fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
    // The trunk is a box about 0.4 m wide. The horse's capsule is 0.6 m, so its centre stays at least
    // half a trunk plus 0.6 m from the trunk's centre (0.1 m of contact tolerance): it may slide round it.
    let centre = Vec2::new(tree.x + (min_x + max_x) * 0.5, tree.z + (min_z + max_z) * 0.5);
    let half_trunk = ((max_x - min_x).max(max_z - min_z)) * 0.5;
    let min_gap = half_trunk + 0.6 - 0.1;
    let gallop = Vec3::X * 9.0;
    let mut pos = Vec3::ZERO;
    let mut furthest = f32::MIN;
    for frame in 0..120 {
        pos = walk(&physics, pos, gallop, 1.0 / 60.0, &|_| false);
        furthest = furthest.max(pos.x);
        let gap = Vec2::new(pos.x, pos.z).distance(centre);
        assert!(gap >= min_gap, "frame {frame}: the ridden horse is inside the tree (gap {gap:.3} m) at {pos:?}");
    }
    assert!(furthest > 4.0, "the horse did not gallop at the tree (furthest x {furthest:.3} m)");
}

#[test]
fn ride_play_water_blocks_only_the_horse_wading_limit() {
    // A wade limit of 0.6 m: shallow water is allowed, deeper is blocked (the rules in game_world)
    use game::horses::ride::water_factor;
    let cfg = RideConfig::default();
    assert_eq!(water_factor(0.3, &cfg), Some(cfg.shallow_speed_factor), "shallow water slows the horse");
    assert_eq!(water_factor(1.0, &cfg), None, "deep water stops the horse");
}

#[test]
fn ride_play_camera_eye_is_behind_and_above_the_saddle() {
    let cfg = RideConfig::default();
    let pos = Vec3::new(5.0, 2.0, -3.0);
    let yaw = 0.7;
    let (eye, target) = chase_for(pos, yaw, &cfg);
    let fwd = flat_forward(yaw);
    let flat_back = Vec2::new(eye.x - pos.x, eye.z - pos.z);
    assert!((flat_back.length() - cfg.chase_back_m).abs() < 1e-4, "4.5 m back");
    assert!((eye - pos).dot(fwd) < 0.0, "the eye is behind the horse");
    assert!(eye.y - pos.y > cfg.seat_height_m, "the eye is above the saddle");
    assert!((eye.y - pos.y - cfg.chase_up_m).abs() < 1e-4, "2.4 m up");
    assert!((target - eye).dot(fwd) > 0.0, "the camera looks forward at the horse");
}

#[test]
fn ride_play_weapons_locked_while_on_or_climbing_on_the_horse() {
    assert!(is_busy(&Riding::Horse("7".to_string()), RidePhase::Off), "on the horse: busy");
    assert!(is_busy(&Riding::None, RidePhase::Mounting(0.5)), "climbing on: busy");
    assert!(is_busy(&Riding::None, RidePhase::Dismounting(0.5)), "getting off: busy");
    assert!(!is_busy(&Riding::None, RidePhase::Off), "on foot: free");
    assert!(!is_busy(&Riding::Boat("dock_0".to_string()), RidePhase::Off), "a boat is not the horse");
}

#[test]
fn ride_play_seated_on_a_horse_over_deep_water_is_dry() {
    use game::riding_water::swim_zone_for_seated;
    assert_eq!(swim_zone_for_seated(LakeZone::Deep, true), LakeZone::Land, "seated on the horse: dry");
    assert_eq!(swim_zone_for_seated(LakeZone::Deep, false), LakeZone::Deep, "on foot in deep water: deep");
    assert_eq!(Riding::Horse("7".to_string()).horse_id(), Some("7"));
    assert_eq!(Riding::Boat("b".to_string()).horse_id(), None);
}

#[test]
fn ride_play_landing_is_left_of_the_horse() {
    let cfg = RideConfig::default();
    let yaw = 0.4;
    let left = -flat_right(yaw);
    let land = Vec2::new(0.0, 0.0) + Vec2::new(left.x, left.z) * cfg.rider_side_offset_m;
    let dot_right = land.dot(Vec2::new(flat_right(yaw).x, flat_right(yaw).z));
    assert!(dot_right < 0.0, "the rider lands on the horse's left");
    assert!((land.length() - cfg.rider_side_offset_m).abs() < 1e-4, "1.0 m out");
}

#[test]
fn ride_play_run_verdict_one_pass_and_one_fail_line() {
    let clean = RideStats { teleports: 0, building_frames: 0, water_frames: 0, min_stamina: 12.0, dismounted: true, reached: true };
    let mut run = RideRun::new(Vec2::ZERO);
    run.stats = clean.clone();
    run.elapsed = 120.0;
    run.phase = RunPhase::Done;
    let lines = run.report();
    assert_eq!(lines[1], "horse ride: PASS");
    assert!(lines[0].ends_with(" PASS"), "stats line ends with PASS: {}", lines[0]);

    run.stats = RideStats { teleports: 1, ..clean };
    let lines = run.report();
    assert_eq!(lines[1], "horse ride: FAIL: the horse teleported 1 time(s)");
    assert!(lines[0].ends_with(" FAIL"), "stats line ends with FAIL: {}", lines[0]);
    assert!(verdict(&run.stats, 120.0, Some("stuck")).is_err(), "a failed run never passes");
}

#[test]
fn ride_play_run_mounts_then_trots_towards_the_town() {
    let cfg = game::horses::ride::RideConfig::default();
    let sim = sim_with_horse(0.0, true);
    // 400 m out: the gallop starts only inside 150 m, so the first leg trots
    let mut run = RideRun::new(Vec2::new(400.0, 0.0));
    let no_wet = |_: Vec3| (false, false);
    let plan = run.step(0.1, &sim, false, &cfg, &no_wet);
    assert!(plan.press_e, "the first frame presses E to mount");
    assert_eq!(run.phase, RunPhase::Mount);
    run.step(0.1, &sim, true, &cfg, &no_wet);
    assert_eq!(run.phase, RunPhase::Trot, "mounted: the run trots");
    let plan = run.step(0.1, &sim, true, &cfg, &no_wet);
    assert!(plan.forward && !plan.sprint, "W held, no Shift");
    assert!(plan.turn_right && !plan.turn_left, "the town is to the horse's right (+X), so D");
}
