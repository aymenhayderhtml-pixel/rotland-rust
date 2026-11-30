//! Motor boat rules: config, motion, fuel, paddling, shore stops, noise, damage, repair and saves.

use game_player::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, MOTOR_BOAT_ID, MotorConfig, MotorState, StepEvent,
    apply_damage, bump_damage, motor_from_record, motor_noise, motor_record, motor_step,
    repair_cost, restore, restore_motor, to_json, to_json_with_motor, try_repair, zombie_damage,
};
use glam::{Vec2, Vec3};
use paths::repo_path;
use world::{LakeConfig, LakeLayout};

fn test_lake() -> LakeLayout {
    let cfg = LakeConfig::load_from_file(repo_path("data/lake.json")).expect("lake.json");
    LakeLayout::generate(
        12345,
        Vec2::new(100.0, -50.0),
        Some(Vec2::new(1600.0, -50.0)),
        &cfg,
        |_| 15.0,
    )
}

/// A shore point whose approach from the water is clear of every dock, and the inward direction
/// (toward the lake centre). The test must meet the shallows, not a dock.
fn shore_and_inward(lake: &LakeLayout) -> (Vec2, Vec2) {
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.0;
        let (shore, inward) = shore_and_inward_dir(lake, Vec2::new(a.cos(), a.sin()));
        let clear = lake.docks.iter().all(|d| {
            (0..=10).all(|k| {
                let q = d.start + (d.end - d.start) * (k as f32 / 10.0);
                (0..=80).all(|m| (shore + inward * m as f32).distance(q) > 30.0)
            })
        });
        if clear {
            return (shore, inward);
        }
    }
    panic!("no dock-free shore on this test lake");
}

fn shore_and_inward_dir(lake: &LakeLayout, u: Vec2) -> (Vec2, Vec2) {
    let mut lo = 0.0_f32;
    let mut hi = 1.0_f32;
    while lake.shore_distance(lake.center + u * hi) < 0.0 {
        hi *= 2.0;
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if lake.shore_distance(lake.center + u * mid) < 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lake.center + u * hi, -u)
}

/// The yaw whose forward direction is `dir` (AGENTS rule 7).
fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

fn boat_at(pos: Vec2, yaw: f32, speed: f32) -> Boat {
    Boat {
        id: MOTOR_BOAT_ID.to_string(),
        pos,
        yaw,
        speed,
    }
}

fn running() -> MotorState {
    MotorState {
        repaired: true,
        health: 100.0,
        fuel: 20.0,
        found: true,
    }
}

fn throttle(row: f32) -> BoatControls {
    BoatControls { row, turn: 0.0 }
}

/// Runs `secs` seconds of steps at dt 0.1 and returns the last step.
fn run(
    boat: &mut Boat,
    state: &mut MotorState,
    controls: BoatControls,
    secs: f32,
    lake: &LakeLayout,
    cfg: &MotorConfig,
) -> Option<StepEvent> {
    let mut last = None;
    for _ in 0..(secs / 0.1).round() as usize {
        let s = motor_step(boat, state, controls, 0.1, lake, cfg);
        if s.blocked.is_some() {
            last = s.blocked;
        }
    }
    last
}

#[test]
fn motor_config_matches_file_and_is_fast() {
    let cfg = MotorConfig::from_repo().expect("motor_boat.json");
    assert_eq!(cfg, MotorConfig::default());
    let rowing = BoatConfig::from_repo().expect("boats.json");
    assert!(cfg.top_speed_mps >= 2.5 * rowing.cruise_speed_mps);
    assert_eq!(cfg.hull, rowing);
}

#[test]
fn motor_full_throttle_reaches_top_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = running();
    run(&mut boat, &mut state, throttle(1.0), 5.0, &lake, &cfg);
    assert!((boat.speed - cfg.top_speed_mps).abs() < 1e-2, "speed {}", boat.speed);
}

#[test]
fn motor_reverse_caps_at_reverse_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = running();
    run(&mut boat, &mut state, throttle(-1.0), 5.0, &lake, &cfg);
    assert!((boat.speed + cfg.reverse_speed_mps).abs() < 1e-3, "speed {}", boat.speed);
}

#[test]
fn motor_coast_with_no_fuel_stops_and_never_goes_negative() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, cfg.top_speed_mps);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.0,
        found: true,
    };
    for _ in 0..600 {
        motor_step(&mut boat, &mut state, throttle(0.0), 0.1, &lake, &cfg);
        assert!(boat.speed >= 0.0, "speed went negative: {}", boat.speed);
        assert!(boat.pos.is_finite());
    }
    assert_eq!(boat.speed, 0.0);
}

#[test]
fn motor_turn_is_slower_at_top_speed() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let turn = BoatControls { row: 0.0, turn: 1.0 };
    let mut still = boat_at(lake.center, 0.0, 0.0);
    let mut fast = boat_at(lake.center, 0.0, cfg.top_speed_mps);
    let mut s1 = running();
    let mut s2 = running();
    motor_step(&mut still, &mut s1, turn, 0.1, &lake, &cfg);
    motor_step(&mut fast, &mut s2, BoatControls { row: 1.0, turn: 1.0 }, 0.1, &lake, &cfg);
    let still_turn = still.yaw.to_degrees();
    let fast_turn = fast.yaw.to_degrees();
    assert!((still_turn - cfg.turn_rate_slow_deg_per_sec * 0.1).abs() < 1e-3);
    assert!(fast_turn.abs() < still_turn.abs());
    assert!((fast_turn - cfg.turn_rate_fast_deg_per_sec * 0.1).abs() < 1e-2);
}

#[test]
fn motor_fuel_add_clamps_at_tank_size() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 15.0,
        found: true,
    };
    let added = state.add_fuel(10.0, &cfg);
    assert!((added - 5.0).abs() < 1e-6);
    assert!((state.fuel - cfg.tank_litres).abs() < 1e-6);
    assert_eq!(state.add_fuel(3.0, &cfg), 0.0);
}

#[test]
fn motor_full_throttle_burns_fuel_and_engine_stops_at_zero() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.5,
        found: true,
    };
    let mut out_count = 0;
    let mut engine_stopped = false;
    for _ in 0..300 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        if s.out_of_fuel {
            out_count += 1;
        }
        if !s.engine_on {
            engine_stopped = true;
        }
    }
    assert!(engine_stopped, "engine should stop with no fuel");
    assert_eq!(out_count, 1, "out_of_fuel is reported once");
    assert_eq!(state.fuel, 0.0);
    assert!(!state.engine_running());
}

#[test]
fn motor_paddle_with_broken_engine_is_slow_and_uses_no_fuel() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 0.0,
        fuel: 5.0,
        found: true,
    };
    let mut engine_seen = false;
    for _ in 0..100 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        engine_seen |= s.engine_on;
    }
    assert!(!engine_seen);
    assert!((boat.speed - cfg.paddle_speed_mps).abs() < 1e-2, "speed {}", boat.speed);
    assert_eq!(state.fuel, 5.0);
}

#[test]
fn motor_paddle_with_no_fuel_goes_back_off_a_shore() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    // Start in deep water: the paddle drives in until the shallows stop it.
    let start = shore + inward * 25.0;
    let mut boat = boat_at(start, yaw_facing(-inward), 0.0);
    let mut state = MotorState {
        repaired: true,
        health: 100.0,
        fuel: 0.0,
        found: true,
    };
    let stuck = run(&mut boat, &mut state, throttle(1.0), 60.0, &lake, &cfg);
    assert_eq!(stuck, Some(StepEvent::BlockedShore));
    let before = (boat.pos - shore).dot(inward);
    run(&mut boat, &mut state, throttle(-1.0), 5.0, &lake, &cfg);
    let after = (boat.pos - shore).dot(inward);
    assert!(after > before + 1.0, "backing off failed: {before} -> {after}");
}

#[test]
fn motor_wreck_never_moves_and_uses_no_fuel() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let mut boat = boat_at(lake.center, 0.0, 0.0);
    let mut state = MotorState {
        repaired: false,
        health: 0.0,
        fuel: 5.0,
        found: false,
    };
    let s = motor_step(&mut boat, &mut state, throttle(1.0), 1.0, &lake, &cfg);
    assert_eq!(s.moved_m, 0.0);
    assert_eq!(boat.pos, lake.center);
    assert_eq!(state.fuel, 5.0);
    assert!(state.is_wrecked());
}

#[test]
fn motor_shore_stops_the_boat_with_a_bump() {
    let lake = test_lake();
    let cfg = MotorConfig::default();
    let (shore, inward) = shore_and_inward(&lake);
    let mut boat = boat_at(shore + inward * 60.0, yaw_facing(-inward), 0.0);
    let mut state = running();
    let mut first_bump = None;
    let mut blocked_seen = false;
    for _ in 0..600 {
        let s = motor_step(&mut boat, &mut state, throttle(1.0), 0.1, &lake, &cfg);
        assert!(boat.pos.is_finite() && boat.speed.is_finite());
        if s.blocked == Some(StepEvent::BlockedShore) {
            blocked_seen = true;
            if first_bump.is_none() {
                first_bump = Some(s.bump_speed);
            }
        }
        assert!(lake.depth_at(boat.pos) >= cfg.hull.min_water_depth_m - 1e-3);
    }
    assert!(blocked_seen);
    assert!(first_bump.unwrap_or(0.0) >= cfg.bump_speed_mps);
}

#[test]
fn motor_noise_only_when_engine_runs() {
    let cfg = MotorConfig::default();
    let pos = Vec3::new(1.0, 0.0, 2.0);
    assert!(motor_noise(&running(), 1.0, pos, &cfg).is_some());
    let wreck = MotorState::wreck();
    let no_fuel = MotorState { fuel: 0.0, ..running() };
    let broken = MotorState { health: 0.0, ..running() };
    assert!(motor_noise(&wreck, 1.0, pos, &cfg).is_none());
    assert!(motor_noise(&no_fuel, 1.0, pos, &cfg).is_none());
    assert!(motor_noise(&broken, 1.0, pos, &cfg).is_none());
}

#[test]
fn motor_noise_radius_grows_with_throttle() {
    let cfg = MotorConfig::default();
    let pos = Vec3::ZERO;
    let (p0, idle) = motor_noise(&running(), 0.0, pos, &cfg).expect("engine on");
    let (_, full) = motor_noise(&running(), 1.0, pos, &cfg).expect("engine on");
    assert_eq!(p0, pos);
    assert!((idle - cfg.noise_radius_idle_m).abs() < 1e-5);
    assert!((full - cfg.noise_radius_full_m).abs() < 1e-5);
    assert!(idle < full);
}

#[test]
fn motor_damage_zombies_scale_with_time() {
    let cfg = MotorConfig::default();
    let one = zombie_damage(0.5, &cfg);
    let two = zombie_damage(1.0, &cfg);
    assert!((one - cfg.zombie_damage_per_sec * 0.5).abs() < 1e-5);
    assert!((two - 2.0 * one).abs() < 1e-5);
}

#[test]
fn motor_damage_bump_needs_hard_speed() {
    let cfg = MotorConfig::default();
    assert_eq!(bump_damage(cfg.bump_speed_mps - 0.1, &cfg), 0.0);
    assert_eq!(bump_damage(cfg.bump_speed_mps, &cfg), cfg.bump_damage);
}

#[test]
fn motor_damage_never_below_zero_and_keeps_repaired() {
    let mut state = running();
    apply_damage(&mut state, 500.0);
    assert_eq!(state.health, 0.0);
    assert!(state.repaired);
    assert!(state.engine_broken());
}

#[test]
fn motor_repair_wreck_needs_all_start_items() {
    let cfg = MotorConfig::default();
    let mut state = MotorState::wreck();
    let need = repair_cost(&state, &cfg);
    assert_eq!(need.len(), cfg.repair_start.len());
    let none = |_: &str| 0;
    assert!(try_repair(&mut state, &none, &cfg).is_none());
    assert_eq!(state, MotorState::wreck());
    let missing_battery = |item: &str| if item == "battery" { 0 } else { 10 };
    assert!(try_repair(&mut state, &missing_battery, &cfg).is_none());
    assert_eq!(state, MotorState::wreck());
    let all = |_: &str| 10;
    let used = try_repair(&mut state, &all, &cfg).expect("repair");
    assert_eq!(used.len(), cfg.repair_start.len());
    assert!(state.repaired);
    assert_eq!(state.health, cfg.start_repair_health);
}

#[test]
fn motor_repair_item_adds_health_and_caps() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 30.0,
        fuel: 0.0,
        found: true,
    };
    let scrap_only = |item: &str| if item == "scrap_metal" { 1 } else { 0 };
    let used = try_repair(&mut state, &scrap_only, &cfg).expect("scrap");
    assert_eq!(used, vec![("scrap_metal".to_string(), 1)]);
    assert_eq!(state.health, 30.0 + 25.0);
    let parts_only = |item: &str| if item == "car_parts" { 1 } else { 0 };
    let used = try_repair(&mut state, &parts_only, &cfg).expect("parts");
    assert_eq!(used, vec![("car_parts".to_string(), 1)]);
    assert_eq!(state.health, cfg.max_health);
}

#[test]
fn motor_repair_scrap_is_used_before_car_parts() {
    let cfg = MotorConfig::default();
    let mut state = MotorState {
        repaired: true,
        health: 10.0,
        fuel: 0.0,
        found: true,
    };
    let both = |_: &str| 3;
    let used = try_repair(&mut state, &both, &cfg).expect("repair");
    assert_eq!(used, vec![("scrap_metal".to_string(), 1)]);
}

#[test]
fn motor_repair_full_health_uses_no_items() {
    let cfg = MotorConfig::default();
    let mut state = running();
    let all = |_: &str| 9;
    assert!(try_repair(&mut state, &all, &cfg).is_none());
    assert_eq!(state, running());
    assert!(repair_cost(&state, &cfg).is_empty());
}

#[test]
fn motor_save_round_trip_keeps_state() {
    let cfg = MotorConfig::default();
    let lake = test_lake();
    let state = MotorState {
        repaired: true,
        health: 42.0,
        fuel: 7.5,
        found: true,
    };
    let boat = boat_at(Vec2::new(10.0, -3.0), 0.5, 0.0);
    let value = to_json_with_motor(std::slice::from_ref(&boat), &state);
    assert_eq!(restore_motor(Some(&value)), Some(state.clone()));
    let back = restore(Some(&value), &lake, &cfg.hull);
    assert_eq!(back.len(), 1);
    assert_eq!(back[0].id, MOTOR_BOAT_ID);
    assert_eq!(back[0].pos, boat.pos);
    assert_eq!(BoatKind::of(&back[0].id), BoatKind::Motor);
    assert_eq!(motor_from_record(&motor_record(&state, &boat)), state);
}

#[test]
fn motor_save_rowing_record_keeps_four_fields() {
    let rowing = Boat {
        id: "river".to_string(),
        pos: Vec2::new(1.0, 2.0),
        yaw: 0.25,
        speed: 0.0,
    };
    let value = to_json(std::slice::from_ref(&rowing));
    let record = &value["boats"][0];
    let keys: Vec<&str> = record.as_object().expect("object").keys().map(|k| k.as_str()).collect();
    assert_eq!(keys.len(), 4, "keys {keys:?}");
    assert_eq!(restore_motor(Some(&value)), None);
    assert_eq!(BoatKind::of("river"), BoatKind::Rowing);
}

#[test]
fn motor_save_old_rowing_record_loads_as_rowing() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [{"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0}]});
    assert_eq!(restore_motor(Some(&value)), None);
    let boats = restore(Some(&value), &lake, &cfg);
    assert_eq!(boats.len(), 1);
    assert_eq!(BoatKind::of(&boats[0].id), BoatKind::Rowing);
}

#[test]
fn motor_save_garbage_motor_values_keep_rowing_boats() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [
        {"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0},
        {"id": "motor", "x": 3.0, "z": 4.0, "yaw": 0.0,
         "repaired": "yes", "fuel": "lots", "health": [1], "found": 3}
    ]});
    let boats = restore(Some(&value), &lake, &cfg);
    assert_eq!(boats.len(), 2);
    assert_eq!(restore_motor(Some(&value)), Some(MotorState::wreck()));
}

#[test]
fn motor_save_no_motor_record_gives_no_motor_state() {
    let lake = test_lake();
    let cfg = BoatConfig::default();
    let value = serde_json::json!({"boats": [{"id": "river", "x": 1.0, "z": 2.0, "yaw": 0.0}]});
    assert!(restore_motor(Some(&value)).is_none());
    assert_eq!(restore(Some(&value), &lake, &cfg).len(), 1);
}
