//! R59-02: pure pen rules (pen box, pen heal, dog in kennel is not bitten or targeted,
//! zombie bite number from data, horse stable heal).

use std::f32::consts::FRAC_PI_2;

use game::dogs::{DogConfigData, DogGrowth, DogMode, DogUpdateContext, Dogs};
use game::horses::danger::{DangerConfig, HorseHealth};
use game_world::pens::{PenBox, pen_heal};
use glam::{IVec2, Vec2, Vec3};
use physics::{CHUNK_SAMPLES, PhysicsWorld};

fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    for cz in -3..=3 {
        for cx in -3..=3 {
            world.add_ground_chunk(IVec2::new(cx, cz), &heights);
        }
    }
    world
}

fn dog_manager(cfg: DogConfigData) -> Dogs {
    let mut dogs = Dogs::new(cfg);
    dogs.spawn_dog(Vec3::ZERO, 80.0, DogMode::Follow, "Rex", 1, DogGrowth::NO_START);
    dogs
}

/// One update with a zombie 1.0 m away (inside bite range 1.2 m).
fn one_tick_with_zombie(dogs: &mut Dogs) -> usize {
    let world = flat_world();
    let zombies = [(42u64, Vec3::new(0.0, 0.0, 1.0), false)];
    let ctx = DogUpdateContext::new(Vec3::new(0.0, 0.0, 2.0)).with_zombies(&zombies);
    dogs.update(0.1, &ctx, &world).bites.len()
}

#[test]
fn pen_rules_box_contains_centre_and_edges() {
    let pen = PenBox::new(Vec2::new(10.0, 5.0), Vec2::new(2.0, 1.0), 0.0);
    assert!(pen.contains(Vec3::new(10.0, 0.0, 5.0)), "centre is inside");
    assert!(pen.contains(Vec3::new(12.0, 0.0, 6.0)), "corner is inside");
    assert!(pen.contains(Vec3::new(8.0, 3.0, 4.0)), "height is ignored");
    assert!(!pen.contains(Vec3::new(12.01, 0.0, 5.0)), "0.01 m past the x edge is outside");
    assert!(!pen.contains(Vec3::new(10.0, 0.0, 6.01)), "0.01 m past the z edge is outside");
}

#[test]
fn pen_rules_box_respects_yaw() {
    // 4 m by 2 m box turned by PI/2. Same rule as SettlementSite::local:
    // the pen's own x axis points along world -z, so the long side runs along world z.
    let pen = PenBox::new(Vec2::ZERO, Vec2::new(2.0, 1.0), FRAC_PI_2);
    assert!(pen.contains(Vec3::new(0.0, 0.0, 1.5)), "1.5 m along world z is inside");
    assert!(!pen.contains(Vec3::new(1.5, 0.0, 0.0)), "1.5 m along world x is outside");
}

#[test]
fn pen_rules_heal_caps_at_max_and_ignores_dead() {
    assert_eq!(pen_heal(78.0, 80.0, 4.0, 1.0), 80.0, "capped at max");
    assert_eq!(pen_heal(30.0, 80.0, 4.0, 2.0), 38.0, "adds rate times dt");
    assert_eq!(pen_heal(0.0, 80.0, 4.0, 1.0), 0.0, "dead stays at 0");
    assert_eq!(pen_heal(-5.0, 80.0, 4.0, 1.0), -5.0, "dead stays dead");
    assert_eq!(pen_heal(50.0, 80.0, 4.0, f32::NAN), 50.0, "NaN dt gives hp back");
    assert_eq!(pen_heal(50.0, 80.0, 4.0, -1.0), 50.0, "negative dt gives hp back");
}

#[test]
fn pen_rules_dog_bite_number_from_data() {
    let loaded = DogConfigData::from_repo().expect("data/dog.json loads");
    assert_eq!(loaded.zombie_bite_damage, 10.0, "zombieBiteDamage in data/dog.json");
    assert_eq!(loaded.pen_heal_per_second, 4.0, "penHealPerSecond in data/dog.json");

    // Default config: a zombie in bite range takes 10 from the dog's health.
    let mut dogs = dog_manager(DogConfigData::default());
    one_tick_with_zombie(&mut dogs);
    assert_eq!(dogs.dog().expect("dog").health().current(), 70.0);

    // A changed config number is used for the bite.
    let cfg = DogConfigData { zombie_bite_damage: 4.0, ..DogConfigData::default() };
    let mut dogs = dog_manager(cfg);
    one_tick_with_zombie(&mut dogs);
    assert_eq!(dogs.dog().expect("dog").health().current(), 76.0);
}

#[test]
fn pen_rules_dog_in_kennel_is_not_bitten() {
    // In the kennel: the zombie cannot bite the dog, but the dog still bites the zombie.
    let mut dogs = dog_manager(DogConfigData::default());
    dogs.set_in_kennel(true);
    let bites = one_tick_with_zombie(&mut dogs);
    assert_eq!(dogs.dog().expect("dog").health().current(), 80.0, "no zombie bite in kennel");
    assert_eq!(bites, 1, "the dog still bites a close zombie");

    // Out of the kennel the same zombie bites.
    let mut dogs = dog_manager(DogConfigData::default());
    dogs.set_in_kennel(false);
    one_tick_with_zombie(&mut dogs);
    assert_eq!(dogs.dog().expect("dog").health().current(), 70.0, "zombie bites outside kennel");
}

#[test]
fn pen_rules_dog_in_kennel_not_a_target() {
    let mut dogs = dog_manager(DogConfigData::default());
    assert_eq!(dogs.targets().len(), 1, "dog is a target outside kennel");
    dogs.set_in_kennel(true);
    assert_eq!(dogs.targets().len(), 0, "dog in kennel is not a target");
    dogs.set_in_kennel(false);
    assert_eq!(dogs.targets().len(), 1, "dog is a target again after leaving kennel");
}

#[test]
fn pen_rules_dog_old_save_loads_with_defaults() {
    // A dog config written before R59-02 (no zombieBiteDamage, no penHealPerSecond) still loads.
    let text = std::fs::read_to_string(paths::repo_path("data/dog.json")).expect("dog.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("dog.json parses");
    let obj = value.as_object_mut().expect("object");
    obj.remove("zombieBiteDamage");
    obj.remove("penHealPerSecond");
    let old = DogConfigData::from_json(&value.to_string()).expect("old config loads");
    assert_eq!(old.zombie_bite_damage, 10.0);
    assert_eq!(old.pen_heal_per_second, 4.0);

    // The kennel flag is not saved: a new dog starts outside the kennel.
    let dogs = dog_manager(DogConfigData::default());
    assert_eq!(dogs.targets().len(), 1);
}

#[test]
fn pen_rules_horse_stable_heal_tick() {
    let cfg = DangerConfig::default();
    assert_eq!(cfg.stable_heal_per_second, 3.0);

    let mut horse = HorseHealth::from_saved(40.0, false, 0.0, &cfg);
    horse.stable_heal_tick(&cfg, 2.0);
    assert_eq!(horse.hp, 46.0, "40 + 3 per second for 2 s");

    let mut dead = HorseHealth::from_saved(0.0, true, 0.0, &cfg);
    dead.stable_heal_tick(&cfg, 10.0);
    assert!(dead.is_dead(), "dead horse stays dead");
    assert_eq!(dead.hp, 0.0, "dead horse is not healed");

    let mut fed = HorseHealth::from_saved(40.0, false, 0.0, &cfg);
    fed.heal_feed(&cfg);
    assert_eq!(fed.hp, 40.0 + cfg.feed_heal_hp, "heal_feed unchanged");
}

#[test]
fn pen_rules_horse_danger_config_default_without_key() {
    let text = std::fs::read_to_string(paths::repo_path("data/horse_danger.json")).expect("file");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("parses");
    value.as_object_mut().expect("object").remove("stableHealPerSecond");
    let cfg = DangerConfig::from_json(&value.to_string()).expect("old config loads");
    assert_eq!(cfg.stable_heal_per_second, 3.0);
}
