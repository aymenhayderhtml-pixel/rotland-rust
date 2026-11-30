//! The whole motor-boat goal in one test (R50-07). Every step calls the same functions the game
//! calls: `update_found` (frame_boats), `motor_interact` (car_interact, E/T/F), `nearest_in_reach`
//! and `riding_after_enter` (car_interact get-in), `frame_rider` (frame_actors), `to_extra` (save).
//! The keys are passed in as `MotorKeys` and `RiderInput`, which is what those callers build from the
//! keys. The window, the input layer and the full frame loop are not run.

use game::boats::{BoatConfig, MOTOR_BOAT_ID, distance_to_hull, repair_cost};
use game::items::Inventory;
use game::zombie::Noise;
use game::zombie::water_rule::{ZombieWade, can_strike_from_water};
use game::{Player, Riding};
use glam::{Vec2, Vec3};
use world::{LakeLayout, WorldGenerator};

use super::BoatWorld;
use super::motor_repair_ui::{MotorKeys, motor_interact};
use super::motor_rider::MotorEnv;
use super::motor_spots::island_float_spot;
use crate::boat_ride::{RiderEvent, RiderInput, frame_rider, nearest_in_reach, riding_after_enter};

const DT: f32 = 1.0 / 30.0;

fn names(id: &str) -> String {
    id.replace('_', " ")
}

fn no_ground(_: f32, _: f32) -> f32 {
    0.0
}

fn rider(interact: bool, move_y: f32) -> RiderInput {
    RiderInput { dt: DT, move_x: 0.0, move_y, busy: false, two_handed: false, interact }
}

/// The point 2 m off the motor boat's right side: where the player stands to use it.
fn beside(bw: &BoatWorld) -> Vec2 {
    let boat = bw.motor_boat().expect("motor boat");
    let fwd = boat.forward();
    boat.pos + Vec2::new(-fwd.y, fwd.x) * 2.0
}

/// E near the boat with the get-in rules of car_interact: the player gets in and the seat is set.
fn get_in(bw: &BoatWorld, lake: &LakeLayout, riding: &mut Riding, player: &mut Player, xz: Vec2) {
    let i = nearest_in_reach(&bw.boats, lake, xz, bw.cfg(), &bw.motor)
        .expect("the player is in reach of the motor boat");
    let boat = bw.boats[i].clone();
    assert_eq!(boat.id, MOTOR_BOAT_ID);
    *riding = riding_after_enter(riding, &boat.id).expect("not riding anything else");
    let (seat, yaw) = crate::boat_world::motor_rider::seat_and_yaw(&boat, bw, bw.float_for(&boat, lake));
    player.position = seat;
    player.yaw = yaw;
    player.velocity = Vec3::ZERO;
}

/// A dry or shallow point near the boat from which a zombie can strike it (the wade rule).
fn zombie_spot(bw: &BoatWorld, lake: &LakeLayout) -> Option<Vec2> {
    let boat = bw.motor_boat()?;
    let hull = &bw.motor_cfg().hull;
    let w = hull.zombie_wade;
    let wade = ZombieWade { max_depth_m: w.max_depth_m, grab_reach_m: w.grab_reach_m };
    (1..=150)
        .flat_map(|r| (0..24).map(move |a| (r, a)))
        .map(|(r, a)| boat.pos + Vec2::from_angle(a as f32 * std::f32::consts::TAU / 24.0) * (r as f32 * 0.1))
        .find(|p| can_strike_from_water(lake.depth_at(*p), distance_to_hull(boat, *p, hull), &wade))
}

#[test]
fn motor_save_whole_goal_wreck_to_save_and_back() {
    let wgen = WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("seed 42 world");
    let lake = wgen.lake().expect("seed 42 lake");
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mcfg = bw.motor_cfg().clone();
    let wreck_pos = bw.motor_boat().expect("the island wreck").pos;
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    let mut inv = Inventory::new();

    // 1. New game: a wreck on the island beach, no marker, not on the big map
    assert!(bw.motor.is_wrecked());
    assert_eq!(bw.motor_marker(), None);
    assert_eq!(bw.map_marks().len(), 3);
    assert_eq!(bw.instances(lake).last().expect("motor draw").model, "motor_boat_wrecked");

    // 2. Walk in from 60 m, half a metre a step: found on the first frame within foundRadiusM
    let found_at = (0..=120)
        .map(|k| 60.0 - k as f32 * 0.5)
        .find(|&d| bw.update_found(wreck_pos + Vec2::new(d, 0.0)))
        .expect("walking in finds the boat");
    assert!(found_at <= mcfg.found_radius_m + 1e-3 && found_at > mcfg.found_radius_m - 0.5, "found at {found_at} m");

    // 3. The marker and the map show it once found
    assert_eq!(bw.motor_marker(), Some(wreck_pos));
    assert_eq!(bw.map_marks().len(), 4);

    // 4. E beside the wreck with no items: nothing changes
    let stand = beside(&bw);
    let keys_e = MotorKeys { interact: true, ..MotorKeys::default() };
    let out = motor_interact(&mut bw, &mut inv, &names, lake, stand, keys_e);
    assert!(out.distance <= bw.cfg().get_in_range_m, "the player stands in reach");
    assert!(!out.bag_changed && !bw.motor.repaired);
    assert!(out.prompt.unwrap_or_default().starts_with("[E] Repair motor boat"));

    // 5. The exact items: repaired, each used once (the 3 spare scrap metal stay), afloat at the float spot
    for (item, n) in repair_cost(&bw.motor, &mcfg) {
        inv.add(&item, n);
    }
    inv.add("scrap_metal", 3);
    let out = motor_interact(&mut bw, &mut inv, &names, lake, stand, keys_e);
    assert!(out.bag_changed && bw.motor.repaired);
    assert_eq!(inv.count("scrap_metal"), 3, "only the 4 scrap metal were used");
    assert_eq!(inv.count("car_parts"), 0);
    assert_eq!(inv.count("battery"), 0);
    assert!((bw.motor.health - mcfg.start_repair_health).abs() < 1e-4, "health {}", bw.motor.health);
    let (float, _) = island_float_spot(lake, &mcfg.hull).expect("a float spot by the island");
    assert_eq!(bw.motor_boat().expect("motor boat").pos, float, "the repaired boat floats at the spot");
    assert!(lake.depth_at(float) >= mcfg.hull.min_water_depth_m, "the spot is in the water");

    // 6. Get in with no fuel, then paddle: it moves, no fuel is used, no engine noise
    assert_eq!(bw.motor.fuel, 0.0, "a new boat has no fuel");
    let stand = beside(&bw);
    get_in(&bw, lake, &mut riding, &mut player, stand);
    let start = bw.motor_boat().expect("motor boat").pos;
    let mut noise: Vec<Noise> = Vec::new();
    for _ in 0..60 {
        let env = MotorEnv { zombies: &[], noise_out: &mut noise };
        let ev = frame_rider(&rider(false, -1.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
        assert_eq!(ev, RiderEvent::Rowed, "still seated while paddling");
    }
    let paddled = bw.motor_boat().expect("motor boat").pos.distance(start);
    assert!(paddled > 1.0 && paddled < 2.0, "paddled {paddled} m in 2 s");
    assert_eq!(bw.motor.fuel, 0.0);
    assert!(noise.is_empty(), "paddling makes no engine noise");

    // 7. Get out
    let env = MotorEnv { zombies: &[], noise_out: &mut noise };
    let ev = frame_rider(&rider(true, 0.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
    assert_eq!(ev, RiderEvent::GotOut);
    assert!(riding.is_none());

    // 8. Refuel with one fuel can, standing beside the boat (F key)
    inv.add("fuel_can", 1);
    let keys_f = MotorKeys { fuel: true, ..MotorKeys::default() };
    let stand = beside(&bw);
    let out = motor_interact(&mut bw, &mut inv, &names, lake, stand, keys_f);
    assert!(out.bag_changed);
    assert!((bw.motor.fuel - mcfg.fuel_can_litres).abs() < 1e-4, "fuel {}", bw.motor.fuel);
    assert_eq!(inv.count("fuel_can"), 0, "the one can is used");

    // 9. Get in, drive forward for 1.5 s (short, so the boat stays in the shallows by the island):
    // fuel goes down, the engine makes noise
    get_in(&bw, lake, &mut riding, &mut player, beside(&bw));
    let before_drive = bw.motor_boat().expect("motor boat").pos;
    let mut drive_noise: Vec<Noise> = Vec::new();
    for _ in 0..45 {
        let env = MotorEnv { zombies: &[], noise_out: &mut drive_noise };
        frame_rider(&rider(false, -1.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
    }
    assert!(bw.motor_boat().expect("motor boat").pos.distance(before_drive) > 1.0, "the boat moved under W");
    assert!(bw.motor.fuel < mcfg.fuel_can_litres, "fuel was burned: {}", bw.motor.fuel);
    assert!(!drive_noise.is_empty(), "the running engine is heard");
    assert!(drive_noise.iter().all(|n| n.radius >= mcfg.noise_radius_idle_m - 1e-3), "noise radius is at least idle");

    // 10. A zombie on the shore reaches the hull and breaks the engine (health 0). The 1.5 s drive
    // moved the boat off the shallows, so it is set back on its float spot first (`place_motor_boat`,
    // what the repair does); the zombie then stands in the shallows beside it.
    let (float, float_yaw) = island_float_spot(lake, &mcfg.hull).expect("a float spot by the island");
    bw.place_motor_boat(float, float_yaw);
    let zombie = zombie_spot(&bw, lake).expect("a shallow spot where a zombie can reach the hull");
    let mut hits = 0;
    while bw.motor.health > 0.0 && hits < 3000 {
        let env = MotorEnv { zombies: &[zombie], noise_out: &mut drive_noise };
        frame_rider(&rider(false, 0.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
        hits += 1;
    }
    assert!(bw.motor.health <= 0.0, "the zombie broke the engine");
    assert!(bw.motor.engine_broken() && bw.motor.repaired, "broken, but still repaired");

    // 11. Paddle with the engine broken: it moves, and uses no fuel
    let fuel_broken = bw.motor.fuel;
    let start = bw.motor_boat().expect("motor boat").pos;
    for _ in 0..60 {
        let env = MotorEnv { zombies: &[], noise_out: &mut drive_noise };
        frame_rider(&rider(false, -1.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
    }
    assert!(bw.motor_boat().expect("motor boat").pos.distance(start) > 0.5, "paddling works with a broken engine");
    assert_eq!(bw.motor.fuel, fuel_broken, "no fuel used while broken");

    // 12. Get out, then repair the damaged boat with one scrap metal (T key)
    let env = MotorEnv { zombies: &[], noise_out: &mut drive_noise };
    let ev = frame_rider(&rider(true, 0.0), Some(lake), &no_ground, Some(&mut bw), &mut riding, &mut player, env);
    assert_eq!(ev, RiderEvent::GotOut);
    inv.add("scrap_metal", 1);
    let keys_t = MotorKeys { repair: true, ..MotorKeys::default() };
    let stand = beside(&bw);
    let out = motor_interact(&mut bw, &mut inv, &names, lake, stand, keys_t);
    assert!(out.bag_changed && bw.motor.repaired);
    let first = mcfg.repair_items.first().expect("a repair item");
    assert!((bw.motor.health - first.health).abs() < 1e-4, "repaired by {} to {}", first.item, bw.motor.health);
    assert_eq!(inv.count("scrap_metal"), 3, "one scrap metal used, the 3 spare stay");

    // 13. Save, load: the same boats, the same motor state, the same marker and drawing
    let value = crate::boat_save::to_extra(&bw);
    let back = BoatWorld::new(lake, Some(&value), BoatConfig::default());
    assert_eq!(back.motor, bw.motor, "motor state survives the save");
    assert_eq!(back.boats.len(), bw.boats.len());
    for (a, b) in bw.boats.iter().zip(&back.boats) {
        assert_eq!(a.id, b.id);
        assert!(a.pos.distance(b.pos) < 1e-4, "{} moved in the save", a.id);
        assert!((a.yaw - b.yaw).abs() < 1e-4);
    }
    assert_eq!(back.motor_marker(), bw.motor_marker());
    assert_eq!(back.map_marks().len(), bw.map_marks().len());
    let models = |w: &BoatWorld| w.instances(lake).iter().map(|d| d.model).collect::<Vec<_>>();
    assert_eq!(models(&back), models(&bw));
}
