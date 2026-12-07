use super::*;
use crate::vehicles::config::VehicleBodyConfig;

#[test]
fn body_config_matches_defaults() {
    let cfg = VehicleConfigData::from_repo().expect("data/vehicles.json must load");
    assert_eq!(cfg.body, VehicleBodyConfig::default());
    assert_eq!(cfg.body.anti_roll_stiffness, 9500.0);
    assert_eq!(cfg.body.front_grip, 1.0);
    assert_eq!(cfg.body.rear_grip, 1.05);
    assert_eq!(cfg.body.parked_hold_damping, 14.0);
    assert_eq!(cfg.body.low_speed_lateral_damping, 12.0);
    assert_eq!(cfg.body.slip_stiffness, 4.5);
    assert_eq!(cfg.body.slip_min_speed, 2.5);
    assert_eq!(cfg.body.lateral_no_flip_frac, 0.85);
    assert_eq!(cfg.body.brake_cap_frac, 0.65);
    assert_eq!(cfg.body.friction_circle_scale, 1.15);
    assert_eq!(cfg.body.aero_drag, 0.35);
    assert_eq!(cfg.body.angular_damping_grounded, 1.6);
    assert_eq!(cfg.body.angular_damping_airborne, 2.5);
    assert_eq!(cfg.body.inertia_width, 1.72);
    assert_eq!(cfg.body.inertia_height, 1.24);
    assert_eq!(cfg.body.inertia_depth, 3.92);

    // Partial data without `body` or new `runOver*` keys still loads with defaults.
    let partial = VehicleConfigData::from_json(r#"{ "mass": 1100 }"#).expect("partial json");
    assert_eq!(partial.body, VehicleBodyConfig::default());
    assert_eq!(partial.run_over_knockback_per_kmh, 0.16);
    assert_eq!(partial.run_over_knock_up_base, 1.5);
    assert_eq!(partial.run_over_knock_up_per_kmh, 0.025);
    assert_eq!(partial.run_over_knock_up_max, 3.5);
}
