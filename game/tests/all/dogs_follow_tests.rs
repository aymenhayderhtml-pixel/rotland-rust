//! dogs follow tests.

use crate::dogs_tests_common::*;

#[test]
fn test_following_dog_walks_toward_player() {
    let world = flat_world_range(3);
    let mut dogs = Dogs::new(DogConfigData::default());

    let dog_id = dogs.spawn_dog(
        Vec3::ZERO,
        80.0,
        DogMode::Follow,
        "Rex",
        1,
        DogGrowth::NO_START,
    );

    // Player at (0, 0, 10) facing forward -Z (0, 0, -1). Behind player is (0, 0, 13).
    let player_pos = Vec3::new(0.0, 0.0, 10.0);
    let player_forward = Vec3::NEG_Z;
    let ctx = DogUpdateContext::new(player_pos)
        .with_forward(player_forward);

    let frame = dogs.update(0.5, &ctx, &world);

    let dog = dogs.dog().expect("dog must be alive");
    assert_eq!(dog.id(), dog_id);
    assert!(dog.position().z > 0.0, "Dog should walk forward towards target behind player");
    assert_eq!(frame.draws.len(), 1);
    assert_eq!(frame.draws[0].clip, "run");
}

#[test]
fn test_dog_bites_zombie_in_range() {
    let world = flat_world_range(3);
    let mut dogs = Dogs::new(DogConfigData::default());

    let dog_id = dogs.spawn_dog(
        Vec3::ZERO,
        80.0,
        DogMode::Follow,
        "Rex",
        1,
        DogGrowth::NO_START,
    );

    // Zombie at (0, 0, 1.0) which is within bite_range (1.2m)
    let zombies = [(42u64, Vec3::new(0.0, 0.0, 1.0), false)];
    let ctx = DogUpdateContext::new(Vec3::new(0.0, 0.0, 2.0))
        .with_zombies(&zombies);

    let frame = dogs.update(0.1, &ctx, &world);

    assert_eq!(frame.bites.len(), 1, "Dog should bite zombie in range");
    let bite = &frame.bites[0];
    assert_eq!(bite.target_id, 42);
    assert_eq!(bite.damage.amount, 15.0);
    assert_eq!(bite.damage.damage_type, "dog_bite");
    assert_eq!(bite.damage.source, Some(dog_id));

    let dog = dogs.dog().expect("dog must exist");
    assert_eq!(dog.bite_count(), 1);
}
