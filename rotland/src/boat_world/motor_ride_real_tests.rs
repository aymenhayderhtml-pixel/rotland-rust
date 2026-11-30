//! Tests through the real code paths (R50-06b2): a real car's engine noise through `Cars::update` and
//! the shared `push_noise`; a dead zombie through the real zombie filter; the seated player over deep
//! water through the same water function the game's step uses; the real seat from `seat_for_flag`.

use game::boats::{Boat, BoatConfig, MOTOR_BOAT_ID, MotorConfig, MotorState, float_y};
use game::swimming::SwimmingConfig;
use game::zombie::{Noise, hears};
use game::{Player, Riding};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::LakeZone;

use super::motor_ride::{MotorInput, NoiseTimer, motor_frame};
use super::motor_rider::{living_zombie_xz, seat_and_yaw, seat_for_flag};
use super::motor_spots::island_beach_spot;
use super::noise_push::push_noise;
use super::seated_water::water_for_player;
use super::BoatWorld;

fn repaired(fuel: f32, health: f32) -> MotorState {
    MotorState { repaired: true, health, fuel, found: true }
}

#[test]
fn motor_ride_real_car_engine_noise_is_heard_inside_its_radius_only() {
    // A real car, engine running (driven, with fuel), stepped through `Cars::update`
    let mut cars = game::Cars::from_repo().expect("vehicles.json");
    let idle = cars.config().noise_radius_idle;
    cars.spawn_car("noise_test_car", "red", Vec3::ZERO, 0.0, 40.0, 300.0);
    cars.driven_car_id = Some("noise_test_car".into());
    if let Some(car) = cars.get_mut("noise_test_car") {
        car.set_driven(true);
    }
    let physics = PhysicsWorld::new();
    let input = game::CarInput::default();
    let frame = cars.update(0.5, &input, &physics);
    assert!(!frame.noise_events.is_empty(), "a running car makes engine noise");
    let mut out: Vec<Noise> = Vec::new();
    push_noise(&mut out, &frame.noise_events);
    let (pos, radius) = frame.noise_events[0];
    assert!((radius - idle).abs() < 1e-3, "idle car noise radius {radius} is the config's {idle}");
    let noise = &out[0];
    assert!(hears(pos + Vec3::new(radius - 1.0, 0.0, 0.0), noise, 1.0), "heard inside the radius");
    assert!(!hears(pos + Vec3::new(radius + 1.0, 0.0, 0.0), noise, 1.0), "not heard outside");
}

#[test]
fn motor_ride_real_car_with_no_fuel_makes_no_engine_noise() {
    let mut cars = game::Cars::from_repo().expect("vehicles.json");
    cars.spawn_car("empty_car", "red", Vec3::ZERO, 0.0, 0.0, 300.0);
    cars.driven_car_id = Some("empty_car".into());
    if let Some(car) = cars.get_mut("empty_car") {
        car.set_driven(true);
    }
    let physics = PhysicsWorld::new();
    let frame = cars.update(0.5, &game::CarInput::default(), &physics);
    assert!(frame.noise_events.is_empty(), "engine off, no noise");
}

#[test]
fn motor_ride_dead_zombie_next_to_the_hull_does_no_damage() {
    let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("data");
    let lake = wgen.lake().expect("lake");
    let cfg = MotorConfig::default();
    let (land, yaw) = island_beach_spot(lake).expect("island beach");
    let mut boat = Boat { id: MOTOR_BOAT_ID.to_string(), pos: land, yaw, speed: 0.0 };
    // One metre past the bow: the same spot the live-zombie damage test uses
    let spot = land + boat.forward() * (cfg.hull.hull_half_length_m + 1.0);
    let dead_only = living_zombie_xz([(Vec3::new(spot.x, 0.0, spot.y), true)].into_iter());
    assert!(dead_only.is_empty(), "the filter drops the dead zombie");
    let mut state = repaired(cfg.tank_litres, cfg.max_health);
    let mut timer = NoiseTimer::default();
    let frame = motor_frame(
        &mut boat,
        &mut state,
        &mut timer,
        MotorInput { controls: Default::default(), dt: 1.0 / 30.0, zombies: &dead_only },
        lake,
        &cfg,
    );
    assert_eq!(frame.zombie_hits, 0.0, "a dead zombie does no damage");
    assert_eq!(state.health, cfg.max_health, "health untouched");
    // The same spot with a living zombie does hurt (the filter is the only difference)
    let alive = living_zombie_xz([(Vec3::new(spot.x, 0.0, spot.y), false)].into_iter());
    let mut state = repaired(cfg.tank_litres, cfg.max_health);
    let frame = motor_frame(
        &mut boat,
        &mut state,
        &mut timer,
        MotorInput { controls: Default::default(), dt: 1.0 / 30.0, zombies: &alive },
        lake,
        &cfg,
    );
    assert!(frame.zombie_hits > 0.0, "a living zombie on the land next to the hull hurts it");
}

#[test]
fn motor_ride_seated_in_the_motor_boat_over_deep_water_is_dry() {
    let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("data");
    let lake = wgen.lake().expect("lake");
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    // The real test flag path: the repaired motor boat afloat, the player seated in it
    seat_for_flag(lake, &mut bw, &mut riding, &mut player, true);
    assert_eq!(riding.boat_id(), Some(MOTOR_BOAT_ID));
    // The float spot is in shallow water; move the same boat out over the deep middle of the lake
    bw.place_motor_boat(lake.center, 0.0);
    let boat = bw.motor_boat().cloned().expect("motor boat");
    let (seat, _) = seat_and_yaw(&boat, &bw, float_y(lake));
    player.position = seat;
    let at = Vec2::new(player.position.x, player.position.z);
    let zone = lake.zone_at(at);
    assert_eq!(zone, LakeZone::Deep, "the seat is over deep water (zone {zone:?})");
    let swim = SwimmingConfig::default();
    let dt = 1.0 / 30.0;
    let seated = water_for_player(zone, true, player.position, lake.water_level, 0.0, false, &swim, dt);
    assert_eq!(seated.drowning_damage, 0.0, "no drowning while seated");
    assert_eq!(seated.stamina_drain, 0.0, "no stamina loss while seated");
    assert_eq!(seated.float_y, None, "no swimming while seated");
    // Control: the same water with nobody seated drowns a player with no stamina
    let loose = water_for_player(zone, false, player.position, lake.water_level, 0.0, false, &swim, dt);
    assert!(loose.drowning_damage > 0.0, "unseated in this water the player would drown");
}
