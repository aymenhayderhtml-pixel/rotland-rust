//! dogs home tests.

use crate::dogs_tests_common::*;

#[test]
fn dog_home_sets_mode_and_dead_ignores() {
    let mut dogs = Dogs::new(DogConfigData::default());
    dogs.spawn_dog(Vec3::ZERO, 80.0, DogMode::Follow, "Rex", 1, DogGrowth::NO_START);

    // Follow dog ignores snap_home_ground_y().
    dogs.snap_home_ground_y(5.5);
    assert_eq!(dogs.dog().unwrap().position().y, 0.0);

    dogs.go_home();
    assert_eq!(dogs.dog().unwrap().mode(), DogMode::Home);
    dogs.snap_home_ground_y(7.5);
    assert_eq!(dogs.dog().unwrap().position().y, 7.5);

    // Dead dog ignores go_home() and snap_home_ground_y().
    let mut dead_dogs = Dogs::new(DogConfigData::default());
    dead_dogs.spawn_dog(Vec3::new(0.0, 2.0, 0.0), 80.0, DogMode::Follow, "Ghost", 1, DogGrowth::NO_START);
    dead_dogs.dog_mut().unwrap().health_mut().take_damage(DamageInfo::new(200.0));
    assert!(dead_dogs.dog().unwrap().is_dead());
    dead_dogs.go_home();
    assert_eq!(dead_dogs.dog().unwrap().mode(), DogMode::Follow);
    dead_dogs.snap_home_ground_y(12.0);
    assert_eq!(dead_dogs.dog().unwrap().position().y, 2.0);
}

#[test]
fn dog_home_walks_to_camp_and_arrives_as_stay() {
    let world = flat_world_range(3);
    let cfg = DogConfigData::default();
    let mut dogs = Dogs::new(cfg.clone());
    let camp = Vec3::ZERO;
    dogs.spawn_dog(Vec3::new(25.0, 0.0, 0.0), 80.0, DogMode::Follow, "Rex", 1, DogGrowth::NO_START);

    dogs.go_home();
    assert_eq!(dogs.dog().unwrap().mode(), DogMode::Home);

    let mut ctx = DogUpdateContext::new(Vec3::new(40.0, 0.0, 0.0));
    ctx.camp_position = Some(camp);

    dogs.update(0.2, &ctx, &world);
    let after_step = dogs.dog().unwrap();
    assert!(after_step.position().x < 25.0, "Home dog must move toward camp");
    assert_eq!(after_step.mode(), DogMode::Home);

    for _ in 0..120 {
        dogs.update(0.1, &ctx, &world);
        if dogs.dog().unwrap().mode() == DogMode::Stay {
            break;
        }
    }

    let arrived = dogs.dog().unwrap();
    assert_eq!(arrived.mode(), DogMode::Stay);
    assert!(arrived.position().distance(camp) <= cfg.home_arrive_distance + 0.1);
}
