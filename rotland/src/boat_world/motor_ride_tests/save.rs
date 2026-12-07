//! Saving while seated and the `--boat=motor` flag.

use glam::{Vec2, Vec3};
use game::{Player, Riding};

use super::*;
use super::super::motor_rider::seat_for_flag;

#[test]
fn motor_ride_save_while_seated_and_load_again_keeps_fuel_health_and_position() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    // Seated in the boat, then driven a little: fuel, health and position all differ from a new boat
    seat_for_flag(lake, &mut bw, &mut riding, &mut player, false);
    let idx = motor_idx(&bw);
    bw.boats[idx].pos = Vec2::new(40.0, -1700.0);
    bw.motor.health = 55.0;
    bw.motor.fuel = 7.5;
    let value = crate::boat_save::to_extra(&bw);
    let back = BoatWorld::new(lake, Some(&value), BoatConfig::default());
    assert_eq!(back.motor, MotorState { repaired: true, health: 55.0, fuel: 7.5, found: true });
    let m = back.motor_boat().unwrap();
    assert_eq!(m.pos, Vec2::new(40.0, -1700.0));
}

#[test]
fn motor_ride_flag_motor_is_seated_and_afloat_with_a_full_tank() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let mut bw = BoatWorld::new(lake, None, BoatConfig::default());
    let mut riding = Riding::None;
    let mut player = Player::new(Vec3::ZERO);
    seat_for_flag(lake, &mut bw, &mut riding, &mut player, true);
    assert_eq!(riding.boat_id(), Some(MOTOR_BOAT_ID));
    assert!(bw.motor.repaired && bw.motor.found);
    assert_eq!(bw.motor.fuel, bw.motor_cfg().tank_litres);
    let water = game::boats::float_y(lake);
    assert!((player.position.y - (water + bw.motor_cfg().seat_offset_m[1])).abs() < 1e-5);
}
