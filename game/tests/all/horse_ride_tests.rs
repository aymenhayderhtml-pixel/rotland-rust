use game::horses::ride::{
    dismount_check, gait_from_keys, mount_check, slope_factor, speed_for, step_gait,
    water_factor, Gait, RideConfig, RideState,
};

fn cfg() -> RideConfig {
    RideConfig::from_repo().expect("data/horse_ride.json and data/horse.json load")
}

#[test]
fn ride_rules_gait_from_keys_cases() {
    assert_eq!(gait_from_keys(true, false, false), Gait::Trot);
    assert_eq!(gait_from_keys(true, true, false), Gait::Gallop);
    assert_eq!(gait_from_keys(true, false, true), Gait::Walk);
    assert_eq!(gait_from_keys(false, false, false), Gait::Idle);
    assert_eq!(gait_from_keys(true, true, true), Gait::Walk);
    assert_eq!(gait_from_keys(false, true, true), Gait::Idle);
}

#[test]
fn ride_rules_gait_clip_names() {
    assert_eq!(Gait::Idle.clip(), "idle");
    assert_eq!(Gait::Walk.clip(), "walk");
    assert_eq!(Gait::Trot.clip(), "trot");
    assert_eq!(Gait::Gallop.clip(), "gallop");
}

#[test]
fn ride_rules_full_gallop_from_100_lasts_10_seconds() {
    let c = cfg();
    let mut state = RideState::default();
    let dt = 0.01_f32;
    let mut elapsed = 0.0_f32;
    while step_gait(&mut state, Gait::Gallop, dt, &c) == Gait::Gallop && elapsed < 30.0 {
        elapsed += dt;
    }
    assert!(
        (elapsed - 10.0).abs() < 0.5,
        "gallop from 100 lasted {elapsed} s, expected 10 s"
    );
    assert!(state.stamina < 0.5, "stamina after gallop is {}", state.stamina);
}

#[test]
fn ride_rules_start_gallop_at_19_9_from_trot_gives_trot() {
    let c = cfg();
    let mut state = RideState {
        stamina: 19.9,
        gait: Gait::Trot,
    };
    assert_eq!(step_gait(&mut state, Gait::Gallop, 0.0, &c), Gait::Trot);
}

#[test]
fn ride_rules_start_gallop_at_20_gives_gallop() {
    let c = cfg();
    let mut state = RideState {
        stamina: 20.0,
        gait: Gait::Trot,
    };
    assert_eq!(step_gait(&mut state, Gait::Gallop, 0.0, &c), Gait::Gallop);
}

#[test]
fn ride_rules_ongoing_gallop_at_19_9_stays_gallop() {
    let c = cfg();
    let mut state = RideState {
        stamina: 19.9,
        gait: Gait::Gallop,
    };
    assert_eq!(step_gait(&mut state, Gait::Gallop, 0.0, &c), Gait::Gallop);
}

#[test]
fn ride_rules_after_empty_gallop_19_9_is_refused() {
    let c = cfg();
    let mut state = RideState {
        stamina: 0.0,
        gait: Gait::Gallop,
    };
    assert_eq!(step_gait(&mut state, Gait::Gallop, 0.0, &c), Gait::Trot);
    assert_eq!(state.gait, Gait::Trot);
    state.stamina = 19.9;
    assert_eq!(step_gait(&mut state, Gait::Gallop, 0.0, &c), Gait::Trot);
}

#[test]
fn ride_rules_walk_regains_full_stamina_in_16_7_seconds() {
    let c = cfg();
    let mut state = RideState {
        stamina: 0.0,
        gait: Gait::Idle,
    };
    let dt = 0.01_f32;
    let mut elapsed = 0.0_f32;
    while state.stamina < 100.0 && elapsed < 60.0 {
        step_gait(&mut state, Gait::Walk, dt, &c);
        elapsed += dt;
    }
    assert!(
        (elapsed - 100.0 / 6.0).abs() < 0.1,
        "walk regain took {elapsed} s"
    );
}

#[test]
fn ride_rules_trot_holds_stamina() {
    let c = cfg();
    let mut state = RideState {
        stamina: 50.0,
        gait: Gait::Idle,
    };
    for _ in 0..1000 {
        step_gait(&mut state, Gait::Trot, 0.01, &c);
    }
    assert!((state.stamina - 50.0).abs() < 1e-3);
}

#[test]
fn ride_rules_speed_for_uses_horse_speeds() {
    let c = cfg();
    assert_eq!(speed_for(Gait::Idle, &c), 0.0);
    assert!((speed_for(Gait::Walk, &c) - 1.6).abs() < 1e-6);
    assert!((speed_for(Gait::Trot, &c) - 4.0).abs() < 1e-6);
    assert!((speed_for(Gait::Gallop, &c) - 9.0).abs() < 1e-6);
}

#[test]
fn ride_rules_slope_factor_cases() {
    let c = cfg();
    assert_eq!(slope_factor(0.0, &c), Some(1.0));
    assert_eq!(slope_factor(22.5, &c), Some(0.5));
    assert!(slope_factor(35.0, &c).is_some());
    assert_eq!(slope_factor(35.1, &c), None);
    assert_eq!(slope_factor(-10.0, &c), Some(1.0));
}

#[test]
fn ride_rules_water_factor_cases() {
    let c = cfg();
    assert_eq!(water_factor(0.0, &c), Some(1.0));
    assert_eq!(water_factor(0.8, &c), Some(0.6), "the 0.80 m rivers are waded");
    assert_eq!(water_factor(0.9, &c), Some(0.6));
    assert_eq!(water_factor(0.91, &c), None);
}

#[test]
fn ride_rules_mount_check_thresholds() {
    let c = cfg();
    assert_eq!(mount_check(0.0, 1.0, false, &c), Err("The horse needs a saddle"));
    assert_eq!(mount_check(1.6, 1.0, true, &c), Ok(()));
    assert_eq!(mount_check(1.61, 1.0, true, &c), Err("Stop the horse first"));
    assert_eq!(mount_check(0.0, 2.5, true, &c), Ok(()));
    assert_eq!(mount_check(0.0, 2.51, true, &c), Err("Get closer to the horse"));
}

#[test]
fn ride_rules_dismount_check_threshold() {
    let c = cfg();
    assert_eq!(dismount_check(4.0, &c), Ok(()));
    assert_eq!(dismount_check(4.01, &c), Err("Slow down first"));
}

#[test]
fn ride_rules_from_repo_matches_json_file() {
    let text = std::fs::read_to_string(paths::repo_path("data/horse_ride.json")).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let c = cfg();
    assert_eq!(json["mountRangeM"].as_f64().unwrap() as f32, c.mount_range_m);
    assert_eq!(json["gallopStaminaMin"].as_f64().unwrap() as f32, c.gallop_stamina_min);
    assert_eq!(json["turnDegPerSec"].as_f64().unwrap() as f32, c.turn_deg_per_sec);
}

#[test]
fn ride_rules_from_json_reads_values_not_defaults() {
    let text = r#"{ "mountRangeM": 3.0, "gallopDrainPerSec": 7.0 }"#;
    let c = RideConfig::from_json(text).unwrap();
    assert_eq!(c.mount_range_m, 3.0);
    assert_eq!(c.gallop_drain_per_sec, 7.0);
    assert_eq!(c.gallop_stamina_min, 20.0);
}
