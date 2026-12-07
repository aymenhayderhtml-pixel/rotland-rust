use game::items::Inventory;
use game::vehicles::{
    car_roll, describe_gauge, spawn_rules, CarInput, CarSpawnRules, Cars, VehicleConfigData,
    CAR_SYSTEM_ID,
};
use glam::Vec3;

use crate::vehicles_tests::flat_world;

#[test]
fn test_enter_and_exit_spots() {
    let config = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    let world = flat_world();
    let mut cars = Cars::new(config);

    cars.spawn_car("enter_test", "blue", Vec3::ZERO, 0.0, 40.0, 300.0);

    // Player stands 1.5m to the left of the car facing +X (towards car)
    let player_pos = Vec3::new(-1.5, 0.0, 0.0);
    let player_facing = Vec3::new(1.0, 0.0, 0.0);

    let entered = cars.try_enter(player_pos, player_facing);
    assert_eq!(entered.as_deref(), Some("enter_test"));
    assert_eq!(cars.driven_car_id.as_deref(), Some("enter_test"));

    let car = cars.get("enter_test").unwrap();
    assert!(car.is_driven(), "car must be marked driven");

    // Exit the car
    let exit_spot = cars.exit("enter_test", &world);
    assert!(cars.driven_car_id.is_none());
    assert!(!cars.get("enter_test").unwrap().is_driven());

    // Exit spot should be outside the car (distance > 1.2m)
    let dist = exit_spot.distance(Vec3::ZERO);
    assert!(
        dist > 1.2,
        "exit spot {:.2} m should be outside the car (> 1.2 m)",
        dist
    );
}

#[test]
fn test_save_round_trip() {
    let config = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    let mut cars = Cars::new(config);

    let car = cars.spawn_car(
        "car_camp",
        "blue",
        Vec3::new(12.5, 0.5, -25.0),
        0.5,
        22.5,
        280.0,
    );
    // Add items to trunk
    assert_eq!(car.trunk.add("bandage", 2), 0);
    assert_eq!(car.trunk.add("scrap_metal", 3), 0);

    let saved_json = cars.to_save();

    // Verify system id and keys
    assert_eq!(CAR_SYSTEM_ID, "cars");
    let cars_array = saved_json.get("cars").expect("cars array present").as_array().expect("array");
    assert_eq!(cars_array.len(), 1);

    let rec = &cars_array[0];
    assert_eq!(rec.get("id").unwrap().as_str().unwrap(), "car_camp");
    assert_eq!(rec.get("colour").unwrap().as_str().unwrap(), "blue");
    assert_eq!(rec.get("fuel").unwrap().as_f64().unwrap(), 22.5);
    assert_eq!(rec.get("health").unwrap().as_f64().unwrap(), 280.0);
    assert!(rec.get("trunk").is_some());

    // Load into fresh Cars manager
    let config2 = VehicleConfigData::from_repo().unwrap();
    let mut cars2 = Cars::new(config2);
    cars2.from_save(&saved_json);

    // Respawn chunk containing (12.5, -25.0)
    let coord = spawn_rules::chunk_of(Vec3::new(12.5, 0.0, -25.0), 64.0);
    cars2.respawn_chunk(coord);

    let loaded = cars2.get("car_camp").expect("car_camp loaded");
    assert_eq!(loaded.colour, "blue");
    assert_eq!(loaded.tank.litres(), 22.5);
    assert_eq!(loaded.condition.current(), 280.0);
    assert_eq!(loaded.trunk.count("bandage"), 2);
    assert_eq!(loaded.trunk.count("scrap_metal"), 3);
}

#[test]
fn test_refuel_from_can_item() {
    let config = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    let mut cars = Cars::new(config);

    cars.spawn_car("fuel_test", "red", Vec3::ZERO, 0.0, 10.0, 300.0);

    let mut bag = Inventory::new();
    bag.clear();
    assert_eq!(bag.add("fuel_can", 1), 0);

    // Refuel car
    let success = cars.refuel("fuel_test", &mut bag);
    assert!(success, "refuel should succeed with fuel_can in bag");

    let car = cars.get("fuel_test").unwrap();
    assert_eq!(
        car.tank.litres(),
        20.0,
        "fuel should increase by 10 L (from 10 L to 20 L)"
    );
    assert_eq!(bag.count("fuel_can"), 0, "fuel_can item was consumed");

    // Cannot refuel when full
    car_refuel_full_test(&mut cars, &mut bag);
}

fn car_refuel_full_test(cars: &mut Cars, bag: &mut Inventory) {
    let car = cars.get_mut("fuel_test").unwrap();
    car.tank.set(40.0);
    assert_eq!(bag.add("fuel_can", 1), 0);
    let success2 = cars.refuel("fuel_test", bag);
    assert!(!success2, "refuel must fail when tank is full");
    assert_eq!(bag.count("fuel_can"), 1, "fuel_can item was not consumed");
}

#[test]
fn test_gauge_describe_formatting() {
    let text = describe_gauge(45.0, 20.0, 0.5, 300.0, 300.0, false, false);
    assert_eq!(text, "45 km/h\nFuel [#####-----] 20.0 L\nCar 300/300");

    let wrecked_text = describe_gauge(0.0, 0.0, 0.0, 0.0, 300.0, true, true);
    assert_eq!(wrecked_text, "0 km/h\nFuel [----------] 0.0 L\nCar 0/300  WRECKED");

    let no_fuel_text = describe_gauge(0.0, 0.0, 0.0, 200.0, 300.0, false, true);
    assert_eq!(no_fuel_text, "0 km/h\nFuel [----------] 0.0 L\nCar 200/300  NO FUEL");
}

#[test]
fn test_spawn_rules_deterministic_and_poi_parking() {
    let seed = 12345;
    let hash = CarSpawnRules::stable_hash("car_camp");
    assert_eq!(hash, CarSpawnRules::stable_hash("car_camp"));

    let r1 = car_roll(seed, "poi_gas_station_1", spawn_rules::SPAWN_SALT);
    let r2 = car_roll(seed, "poi_gas_station_1", spawn_rules::SPAWN_SALT);
    assert_eq!(r1, r2);
    assert!((0.0..1.0).contains(&r1));

    let parking = spawn_rules::poi_parking_xz(Vec3::new(10.0, 0.0, 20.0), 0.0, 5.0);
    // local_x = 5.0 + 3.5 = 8.5; with yaw = 0: x = 10.0 + 8.5 = 18.5, z = 20.0 - 0 = 20.0
    assert_eq!(parking.x, 18.5);
    assert_eq!(parking.y, 20.0);
}

#[test]
fn test_repair_from_scrap_metal_restores_wrecked_car() {
    let config = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    let mut cars = Cars::new(config);
    let car = cars.spawn_car("repair_test", "red", Vec3::new(0.0, 0.6, 0.0), 0.0, 40.0, 300.0);
    car.condition.damage(300.0);
    assert!(car.condition.is_wrecked());

    // A wrecked car cannot be entered
    let enter = cars.try_enter(Vec3::new(-1.5, 0.0, 0.0), Vec3::X);
    assert_eq!(enter, None, "wrecked car must not be enterable");

    let mut bag = Inventory::new();
    bag.clear();
    assert_eq!(bag.add("scrap_metal", 1), 0);

    let success = cars.repair("repair_test", &mut bag);
    assert!(success, "repairing a wrecked car with scrap metal must succeed");

    let car = cars.get("repair_test").unwrap();
    assert_eq!(car.condition.current(), 50.0);
    assert!(!car.condition.is_wrecked());
    assert_eq!(bag.count("scrap_metal"), 0, "the scrap metal was consumed");

    // A now-drivable car can be entered again
    let entered = cars.try_enter(Vec3::new(-1.5, 0.0, 0.0), Vec3::X);
    assert_eq!(entered.as_deref(), Some("repair_test"));
    // Get back out so the repair-to-full case is tested on a parked car
    cars.exit("repair_test", &flat_world());

    // Repairing a car at full health fails and does not consume scrap metal
    cars.get_mut("repair_test").unwrap().condition.set(300.0);
    assert_eq!(bag.add("scrap_metal", 1), 0);
    let success2 = cars.repair("repair_test", &mut bag);
    assert!(!success2, "repair must fail at full health");
    assert_eq!(bag.count("scrap_metal"), 1, "scrap metal must not be consumed at full health");
}

#[test]
fn test_door_swings_open_when_getting_in_and_trunk_swings_open() {
    let config = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    let world = flat_world();
    let mut cars = Cars::new(config);
    cars.spawn_car("door_test", "red", Vec3::ZERO, 0.0, 40.0, 300.0);

    let idle = CarInput::default();
    for _ in 0..60 {
        cars.update(1.0 / 60.0, &idle, &world);
    }
    assert!(
        cars.get("door_test").unwrap().door_open < 0.01,
        "the door starts shut"
    );

    // Getting in swings the door open
    assert!(cars.try_enter(Vec3::new(-1.5, 0.0, 0.0), Vec3::X).is_some());
    for _ in 0..30 {
        cars.update(1.0 / 60.0, &idle, &world);
    }
    assert!(
        cars.get("door_test").unwrap().door_open > 0.5,
        "the driver door should swing open when getting in"
    );

    // ...then shuts again while the car sits still
    for _ in 0..150 {
        cars.update(1.0 / 60.0, &idle, &world);
    }
    assert!(
        cars.get("door_test").unwrap().door_open < 0.05,
        "the driver door should shut again after the driver is in"
    );

    // The tailgate follows the trunk screen (parked cars only)
    cars.get_mut("door_test").unwrap().set_driven(false);
    let car = cars.get_mut("door_test").unwrap();
    car.trunk_target_open = true;
    for _ in 0..60 {
        cars.update(1.0 / 60.0, &idle, &world);
    }
    assert!(
        cars.get("door_test").unwrap().trunk_open > 0.9,
        "the tailgate should swing open for the trunk"
    );

    cars.get_mut("door_test").unwrap().trunk_target_open = false;
    for _ in 0..90 {
        cars.update(1.0 / 60.0, &idle, &world);
    }
    assert!(
        cars.get("door_test").unwrap().trunk_open < 0.05,
        "the tailgate should swing shut again"
    );

    // A driven car never leaves the tailgate hanging open
    cars.get_mut("door_test").unwrap().set_driven(true);
    let car = cars.get_mut("door_test").unwrap();
    car.trunk_target_open = true;
    cars.update(1.0 / 60.0, &idle, &world);
    assert!(
        !cars.get("door_test").unwrap().trunk_target_open,
        "the tailgate is forced shut while driving"
    );
}
