//! Motor boat rules: config, motion, fuel, paddling, shore stops, noise, damage, repair and saves.

pub use game_player::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, MOTOR_BOAT_ID, MotorConfig, MotorState, StepEvent,
    apply_damage, bump_damage, motor_from_record, motor_noise, motor_record, motor_step,
    repair_cost, restore, restore_motor, to_json, to_json_with_motor, try_repair, zombie_damage,
};

pub use glam::{Vec2, Vec3};

pub use paths::repo_path;

pub use world::{LakeConfig, LakeLayout};

pub fn test_lake() -> LakeLayout {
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
pub fn shore_and_inward(lake: &LakeLayout) -> (Vec2, Vec2) {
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

pub fn shore_and_inward_dir(lake: &LakeLayout, u: Vec2) -> (Vec2, Vec2) {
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
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

pub fn boat_at(pos: Vec2, yaw: f32, speed: f32) -> Boat {
    Boat {
        id: MOTOR_BOAT_ID.to_string(),
        pos,
        yaw,
        speed,
    }
}

pub fn running() -> MotorState {
    MotorState {
        repaired: true,
        health: 100.0,
        fuel: 20.0,
        found: true,
    }
}

pub fn throttle(row: f32) -> BoatControls {
    BoatControls { row, turn: 0.0 }
}

/// Runs `secs` seconds of steps at dt 0.1 and returns the last step.
pub fn run(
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
