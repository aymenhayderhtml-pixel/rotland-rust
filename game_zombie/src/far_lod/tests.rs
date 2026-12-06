use glam::{IVec2, Vec3};
use physics::PhysicsWorld;

use super::*;
use crate::FlowField;

#[test]
fn loads_default_far_zombie_config() {
    let cfg = FarZombieConfig::load_default().expect("data/far_zombies.json must load");
    assert!(cfg.enter_distance_m > cfg.exit_distance_m);
    assert!(cfg.tier2_distance_m >= cfg.enter_distance_m);
    assert!(cfg.tier3_distance_m >= cfg.tier2_distance_m);
    assert!(cfg.tier1_stride >= 1);
    assert!(cfg.tier2_stride >= cfg.tier1_stride);
    assert!(cfg.tier3_stride >= cfg.tier2_stride);
}

#[test]
fn far_near_switching_has_hysteresis_without_popping() {
    let cfg = FarZombieConfig::default();
    let mid = (cfg.enter_distance_m + cfg.exit_distance_m) * 0.5;

    // Starts near; stays near inside hysteresis band until > enter_distance_m.
    let mut far = false;
    far = update_far_flag(far, Some(mid), &cfg);
    assert!(!far, "must stay near inside hysteresis band");
    far = update_far_flag(far, Some(cfg.enter_distance_m), &cfg);
    assert!(!far, "exact enter boundary stays near");
    far = update_far_flag(far, Some(cfg.enter_distance_m + 0.1), &cfg);
    assert!(far, "past enter_distance_m switches to far");

    // Oscillating inside [exit, enter] stays far (no popping).
    for d in [cfg.enter_distance_m - 0.1, mid, cfg.exit_distance_m] {
        far = update_far_flag(far, Some(d), &cfg);
        assert!(far, "must stay far at {d} m");
    }

    // Crosses below exit_distance_m -> near.
    far = update_far_flag(far, Some(cfg.exit_distance_m - 0.1), &cfg);
    assert!(!far, "below exit_distance_m switches to near");

    // No player -> near.
    assert!(!update_far_flag(true, None, &cfg));
}

#[test]
fn throttle_schedule_scales_with_distance_and_multiplies_dt() {
    let cfg = FarZombieConfig::default();
    assert_eq!(throttle_stride(10.0, false, &cfg), 1);
    assert_eq!(throttle_stride(40.0, true, &cfg), cfg.tier1_stride);
    assert_eq!(throttle_stride(70.0, true, &cfg), cfg.tier2_stride);
    assert_eq!(throttle_stride(100.0, true, &cfg), cfg.tier3_stride);

    // Tier 3 (stride = 4) over 12 fixed-dt ticks: steps 3 times (frames 3, 7, 11), each with 4 * dt!
    let dt = 0.03;
    let mut is_far = true;
    let mut acc = 0.0;
    let mut stepped_dts = Vec::new();
    for frame in 0..12u64 {
        match advance_schedule(&mut is_far, &mut acc, Some(100.0), dt, frame, 5, false, &cfg) {
            FarStepDecision::Skip => {}
            FarStepDecision::Step { dt: sdt, is_far: f } => {
                assert!(f);
                stepped_dts.push(sdt);
            }
        }
    }
    assert_eq!(stepped_dts.len(), 3);
    for sdt in &stepped_dts {
        assert!((sdt - dt * 4.0).abs() < 1e-6);
    }
    let total: f32 = stepped_dts.iter().sum();
    assert!((total - dt * 12.0).abs() < 1e-5);
}

#[test]
fn switching_far_to_near_flushes_accumulated_dt_and_keeps_position_continuous() {
    let cfg = FarZombieConfig::default();
    let dt = 0.03;
    let mut is_far = true;
    let mut acc = 0.0;

    // Frame 0 (zombie_id 1, stride 3): skipped, acc = 0.03.
    let d0 = advance_schedule(&mut is_far, &mut acc, Some(70.0), dt, 0, 1, false, &cfg);
    assert_eq!(d0, FarStepDecision::Skip);
    assert!((acc - dt).abs() < 1e-6);

    // Frame 1: zombie walks inside exit_distance_m -> flushes acc + dt = 2 * dt immediately.
    let d1 = advance_schedule(
        &mut is_far,
        &mut acc,
        Some(cfg.exit_distance_m - 1.0),
        dt,
        1,
        1,
        false,
        &cfg,
    );
    assert_eq!(
        d1,
        FarStepDecision::Step {
            dt: dt * 2.0,
            is_far: false
        }
    );
    assert_eq!(acc, 0.0);

    // Kinematic position matches continuous path without jumping when switching back to near.
    let mut pos = Vec3::new(40.0, 0.0, 0.0);
    let vel = Vec3::new(-2.5, 0.0, 0.0);
    let out = kinematic_step(pos, vel, dt * 3.0, &cfg, &mut |_| false, &|_, _| Some(0.0));
    pos = out.position;
    let expected_x = 40.0 - 2.5 * dt * 3.0;
    assert!((pos.x - expected_x).abs() < 1e-5);
    assert_eq!(pos.y, 0.0);
}

#[test]
fn terrain_snapping_follows_slope_and_ignores_upper_floors() {
    let cfg = FarZombieConfig::default();
    let slope = |x: f32, _z: f32| Some(x * 0.1);
    let out = kinematic_step(
        Vec3::new(10.0, 1.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        0.5,
        &cfg,
        &mut |_| false,
        &slope,
    );
    assert!((out.position.x - 11.0).abs() < 1e-5);
    assert!((out.position.y - 1.1).abs() < 1e-5);

    // Upper floor (y = 12.0 while terrain is 0.0 -> delta > max_terrain_snap_delta_m): keeps floor Y.
    let floor_out = kinematic_step(
        Vec3::new(10.0, 12.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        0.5,
        &cfg,
        &mut |_| false,
        &|_, _| Some(0.0),
    );
    assert!((floor_out.position.y - 12.0).abs() < 1e-5);
}

#[test]
fn zombie_never_ends_inside_wall_in_small_test_world() {
    let cfg = FarZombieConfig::default();
    // Solid wall across x in [10.0, 11.0), z in [-5.0, 5.0).
    let wall = |p: Vec3| p.x >= 10.0 && p.x < 11.0 && p.z >= -5.0 && p.z < 5.0;

    let mut pos = Vec3::new(7.0, 0.0, 0.0);
    // Walk diagonally toward (14, 4) across the wall for 80 steps, including a large dt substep.
    for step_idx in 0..80 {
        let dt = if step_idx == 10 { 0.8 } else { 0.1 };
        let out = kinematic_step(
            pos,
            Vec3::new(2.6, 0.0, 1.3),
            dt,
            &cfg,
            &mut |p| wall(p),
            &|_, _| Some(0.0),
        );
        pos = out.position;
        assert!(!wall(pos), "zombie ended inside wall at {pos:?}");
        assert!(
            !wall(pos + Vec3::X * cfg.body_radius_m),
            "zombie body clipped wall face at {pos:?}"
        );
    }
    // Should slide past z >= 5.0 around the end of the wall.
    assert!(pos.z >= 5.0, "zombie should slide around wall end, got {pos:?}");
}

#[test]
fn real_physics_world_and_flowfield_block_far_zombie_from_wall() {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0_f32; physics::CHUNK_SAMPLES * physics::CHUNK_SAMPLES];
    world.add_ground_chunk_deferred(IVec2::ZERO, &heights);
    // Wall box at (10, 0, 10), spanning x=[9.5, 10.5], z=[6.0, 14.0], height 3 m.
    let wall_box = vec![
        [-0.5, 0.0, -4.0],
        [0.5, 0.0, -4.0],
        [0.5, 0.0, 4.0],
        [-0.5, 0.0, 4.0],
        [-0.5, 3.0, -4.0],
        [0.5, 3.0, -4.0],
        [0.5, 3.0, 4.0],
        [-0.5, 3.0, 4.0],
    ];
    world.add_static_deferred(&[wall_box], Vec3::new(10.0, 0.0, 10.0), 0.0, 1.0);
    world.update_broad_phase();

    let mut flow = FlowField::new(1.0, 16);
    flow.scan_only(&world, Vec3::new(10.0, 0.0, 10.0));

    let cfg = FarZombieConfig::default();
    let mut pos = Vec3::new(7.0, 0.0, 10.0);
    for _ in 0..40 {
        let out = kinematic_step(
            pos,
            Vec3::new(2.5, 0.0, 0.0),
            0.1,
            &cfg,
            &mut |p| flow.is_cell_blocked(&world, p),
            &|_, _| Some(0.0),
        );
        pos = out.position;
        assert!(
            !(pos.x >= 9.5 && pos.x <= 10.5 && pos.z >= 6.0 && pos.z <= 14.0),
            "zombie entered PhysicsWorld wall at {pos:?}"
        );
    }
}

#[test]
fn far_schedule_and_motion_are_deterministic_under_fixed_dt() {
    let cfg = FarZombieConfig::default();
    let run = || {
        let mut is_far = false;
        let mut acc = 0.0;
        let mut pos = Vec3::new(50.0, 0.0, 0.0);
        let dt = 0.0333333;
        for frame in 0..90u64 {
            let dist = pos.length();
            if let FarStepDecision::Step { dt: sdt, is_far: far } =
                advance_schedule(&mut is_far, &mut acc, Some(dist), dt, frame, 107, false, &cfg)
            {
                let vel = if far { Vec3::new(-2.0, 0.0, 0.5) } else { Vec3::new(-1.5, 0.0, 0.0) };
                pos = kinematic_step(pos, vel, sdt, &cfg, &mut |_| false, &|x, z| Some((x + z) * 0.02))
                    .position;
            }
        }
        (is_far, acc, pos)
    };
    assert_eq!(run(), run());
}
