use game::{
    Actions, MANTLE_CLIP, MantleConfig, MantleState, Player, SlideConfig, SlideState, find_mantle,
};
use glam::Vec3;
use physics::PhysicsWorld;

use crate::test_util::flat_world;

/// Adds an axis-aligned box wall with bottom at `base_center.y`.
fn add_box(world: &mut PhysicsWorld, base_center: Vec3, width: f32, height: f32, thickness: f32) {
    let (hx, hz) = (width * 0.5, thickness * 0.5);
    let mut points = Vec::new();
    for px in [-hx, hx] {
        for py in [0.0, height] {
            for pz in [-hz, hz] {
                points.push([px, py, pz]);
            }
        }
    }
    world.add_static(&[points], base_center, 0.0, 1.0);
}

#[test]
fn config_parses_and_equals_default() {
    let loaded = MantleConfig::from_repo().expect("data/mantle.json must load");
    assert_eq!(loaded, MantleConfig::default());
}

#[test]
fn high_ledge_gives_mantle_plan() {
    let mut world = flat_world();
    // 1.5 m tall, 2 m thick block: front face at z = 9.5, top back to z = 7.5.
    add_box(&mut world, Vec3::new(10.0, 0.0, 8.5), 4.0, 1.5, 2.0);
    let cfg = MantleConfig::default();
    let feet = Vec3::new(10.0, 0.0, 10.0);

    let plan = find_mantle(&world, feet, Vec3::NEG_Z, &cfg).expect("should mantle 1.5 m ledge");
    assert!((plan.ledge_y - 1.5).abs() < 1e-3, "ledge {}", plan.ledge_y);
    assert!((plan.land.y - 1.5).abs() < 1e-3, "land y {}", plan.land.y);
    assert!(
        plan.land.z < 9.5,
        "land {} must be on the block",
        plan.land.z
    );
    assert_eq!(plan.seconds, cfg.pull_up_seconds);
}

#[test]
fn unmantleable_obstacles_return_none() {
    let cfg = MantleConfig::default();
    let feet = Vec3::new(10.0, 0.0, 10.0);

    // No wall.
    let open = flat_world();
    assert!(find_mantle(&open, feet, Vec3::NEG_Z, &cfg).is_none());

    // 1.0 m: too low (vault range).
    let mut low = flat_world();
    add_box(&mut low, Vec3::new(10.0, 0.0, 9.35), 4.0, 1.0, 0.3);
    assert!(find_mantle(&low, feet, Vec3::NEG_Z, &cfg).is_none());

    // 3.0 m: too high.
    let mut tall = flat_world();
    add_box(&mut tall, Vec3::new(10.0, 0.0, 9.35), 4.0, 3.0, 0.3);
    assert!(find_mantle(&tall, feet, Vec3::NEG_Z, &cfg).is_none());

    // 1.5 m but only a thin fence: no room to stand on top.
    let mut thin = flat_world();
    add_box(&mut thin, Vec3::new(10.0, 0.0, 9.35), 4.0, 1.5, 0.2);
    assert!(find_mantle(&thin, feet, Vec3::NEG_Z, &cfg).is_none());
}

#[test]
fn ceiling_above_ledge_blocks_mantle() {
    let mut world = flat_world();
    add_box(&mut world, Vec3::new(10.0, 0.0, 8.5), 4.0, 1.5, 2.0);
    // Slab 1.0 m above the ledge top: no head room.
    add_box(&mut world, Vec3::new(10.0, 2.5, 8.5), 4.0, 0.3, 2.0);
    let cfg = MantleConfig::default();
    assert!(find_mantle(&world, Vec3::new(10.0, 0.0, 10.0), Vec3::NEG_Z, &cfg).is_none());
}

#[test]
fn try_start_requires_air_and_forward_input_then_lands_on_ledge() {
    let mut world = flat_world();
    add_box(&mut world, Vec3::new(10.0, 0.0, 8.5), 4.0, 1.5, 2.0);
    let cfg = MantleConfig::default();
    let mut state = MantleState::default();
    let mut p = Player::new(Vec3::new(10.0, 0.0, 10.0));

    // On the ground: refused.
    assert!(state.try_start(&mut p, &world, 1.0, &cfg).is_none());
    // In the air without forward input: refused.
    p.on_floor = false;
    assert!(state.try_start(&mut p, &world, 0.0, &cfg).is_none());

    // Jumping toward the ledge: starts with the reused climb clip.
    assert_eq!(
        state.try_start(&mut p, &world, 1.0, &cfg),
        Some(MANTLE_CLIP)
    );
    assert!(state.is_active());

    let dt = 1.0 / 60.0;
    let mut steps = 0;
    while state.step(&mut p, dt) {
        steps += 1;
        assert!(p.position.is_finite());
        assert!(steps < 200, "mantle did not finish");
    }
    assert!(!state.is_active());
    assert!(p.on_floor);
    assert!(
        (p.position.y - 1.5).abs() < 1e-3,
        "feet must rest on the ledge: {}",
        p.position.y
    );
}

#[test]
fn slide_starts_from_sprint_crouch_press_and_slows() {
    let cfg = SlideConfig::default();
    let mut slide = SlideState::default();
    let mut p = Player::new(Vec3::new(10.0, 0.0, 10.0));
    p.on_floor = true;
    p.velocity = Vec3::new(0.0, 0.0, -7.0);

    let mut actions = Actions {
        sprint: true,
        ..Default::default()
    };
    // No crouch: no slide.
    assert!(!slide.try_start(&p, &actions, &cfg));
    // Crouch pressed while sprinting fast: slide starts.
    actions.crouch = true;
    assert!(slide.try_start(&p, &actions, &cfg));
    assert!(slide.is_active());

    let first = slide.step(0.01, &cfg).expect("sliding");
    let later = slide.step(0.3, &cfg).expect("sliding");
    assert!(first > later, "slide must slow down: {first} -> {later}");

    // It ends after its seconds.
    assert!(slide.step(cfg.seconds, &cfg).is_none());
    assert!(!slide.is_active());

    // Cooldown blocks a new slide, even with a fresh press.
    actions.crouch = false;
    assert!(!slide.try_start(&p, &actions, &cfg));
    actions.crouch = true;
    assert!(!slide.try_start(&p, &actions, &cfg));
}
