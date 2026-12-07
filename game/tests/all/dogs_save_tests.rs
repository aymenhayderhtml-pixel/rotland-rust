//! dogs save tests.

use crate::dogs_tests_common::*;

#[test]
fn test_save_round_trip() {
    let mut dogs = Dogs::new(DogConfigData::default());
    let _id = dogs.spawn_dog(
        Vec3::new(10.0, 0.0, -5.0),
        55.0,
        DogMode::Stay,
        "Buddy",
        3,
        12.5,
    );

    dogs.dead_count = 2;
    dogs.tamed.insert("cabin_1".to_string());
    dogs.tamed.insert("house_2".to_string());
    dogs.dog_mut().unwrap().pack_mut().add("raw_meat", 2);

    let saved = dogs.to_save();

    // Verify saved structure
    assert_eq!(saved.get("dead_count").and_then(|v| v.as_i64()), Some(2));
    assert_eq!(saved["dog"]["name"], "Buddy");
    assert_eq!(saved["dog"]["mode"], "Stay");
    assert_eq!(saved["dog"]["health"], 55.0);
    assert_eq!(saved["dog"]["bought_day"], 3);
    assert_eq!(saved["dog"]["growth_start"], 12.5);

    // Restore into fresh manager
    let mut loaded = Dogs::new(DogConfigData::default());
    loaded.from_save(&saved);

    assert_eq!(loaded.dead_count(), 2);
    assert!(loaded.is_tamed("cabin_1"));
    assert!(loaded.is_tamed("house_2"));

    let dog = loaded.dog().expect("dog restored from save");
    assert_eq!(dog.name(), "Buddy");
    assert_eq!(dog.mode(), DogMode::Stay);
    assert_eq!(dog.health().current(), 55.0);
    assert_eq!(dog.position(), Vec3::new(10.0, 0.0, -5.0));
    assert_eq!(dog.bought_day, 3);
    assert_eq!(dog.growth_start, 12.5);
    assert!(dog.pack().has("raw_meat", 2));
}

#[test]
fn dog_home_old_save_loads_cleanly() {
    // 1. Old save missing "dog" key.
    let mut no_dog = Dogs::new(DogConfigData::default());
    no_dog.from_save(&serde_json::json!({
        "dead_count": 1,
        "tamed": ["cabin_1"]
    }));
    assert!(!no_dog.has_dog());
    assert_eq!(no_dog.dead_count(), 1);
    assert!(no_dog.is_tamed("cabin_1"));

    // 2. Old save with "mode": "Follow" and no new fields.
    let mut follow_dogs = Dogs::new(DogConfigData::default());
    follow_dogs.from_save(&serde_json::json!({
        "dog": {
            "name": "Rex",
            "health": 70.0,
            "mode": "Follow",
            "x": 3.0,
            "y": 0.0,
            "z": -4.0
        }
    }));
    let follow_dog = follow_dogs.dog().expect("Follow old save must load");
    assert_eq!(follow_dog.mode(), DogMode::Follow);
    assert_eq!(follow_dog.bought_day, 1);
    assert_eq!(follow_dog.growth_start, DogGrowth::NO_START);

    // 3. Old save with "mode": "Stay" and no new fields.
    let mut stay_dogs = Dogs::new(DogConfigData::default());
    stay_dogs.from_save(&serde_json::json!({
        "dog": {
            "name": "Spot",
            "health": 60.0,
            "mode": "Stay",
            "x": 1.0,
            "y": 0.0,
            "z": 2.0
        }
    }));
    let stay_dog = stay_dogs.dog().expect("Stay old save must load");
    assert_eq!(stay_dog.mode(), DogMode::Stay);

    // 4. "mode": "Home" round-trip.
    let mut home_dogs = Dogs::new(DogConfigData::default());
    home_dogs.spawn_dog(Vec3::new(12.0, 1.5, -8.0), 65.0, DogMode::Home, "Scout", 4, 24.0);
    let saved = home_dogs.to_save();
    assert_eq!(saved["dog"]["mode"], "Home");

    let mut reloaded = Dogs::new(DogConfigData::default());
    reloaded.from_save(&saved);
    let reloaded_dog = reloaded.dog().expect("Home dog must reload");
    assert_eq!(reloaded_dog.mode(), DogMode::Home);
    assert_eq!(reloaded_dog.name(), "Scout");
    assert_eq!(reloaded_dog.position(), Vec3::new(12.0, 1.5, -8.0));
}
