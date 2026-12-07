//! Getting into the motor boat: a wreck is refused, a repaired boat is allowed.

use super::*;
use crate::boat_ride::{get_in_allowed, nearest_in_reach};

#[test]
fn motor_ride_wreck_cannot_be_entered_but_a_repaired_boat_can() {
    let wgen = gen_world();
    let lake = wgen.lake().unwrap();
    let bw = world_with(lake, MotorState::wreck());
    let motor = bw.motor_boat().unwrap();
    assert!(!get_in_allowed(motor, &MotorState::wreck()), "a wreck is refused");
    let boats = vec![motor.clone()];
    assert_eq!(nearest_in_reach(&boats, lake, motor.pos, bw.cfg(), &bw.motor), None);
    // A repaired boat is allowed with no fuel and with a broken engine too
    for state in [repaired(20.0, 80.0), repaired(0.0, 80.0), repaired(20.0, 0.0), repaired(0.0, 0.0)] {
        assert!(get_in_allowed(motor, &state), "{state:?} can be entered");
        assert_eq!(nearest_in_reach(&boats, lake, motor.pos, bw.cfg(), &state), Some(0), "{state:?}");
    }
}
