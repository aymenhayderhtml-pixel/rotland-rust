//! Motor boat motion: engine speed with inertia, coasting, paddling, turning, fuel use and the
//! shore and dock stops. The rowing boat rules in `motion.rs` are not changed.

use glam::Vec2;
use world::LakeLayout;

use super::config::BoatConfig;
use super::motion::{Boat, BoatControls, StepEvent, hull_hits_dock};
use super::motor_config::MotorConfig;
use super::motor_state::MotorState;

/// What one motor step did, for the game loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotorStep {
    pub moved_m: f32,
    /// `BlockedShore` or `BlockedDock` when the hull was stopped this step.
    pub blocked: Option<StepEvent>,
    /// True when the engine ran during this step.
    pub engine_on: bool,
    /// True once, on the step the last fuel was used up.
    pub out_of_fuel: bool,
    /// Speed just before a block (0 when there was no block).
    pub bump_speed: f32,
}

/// Moves `value` toward `target` by at most `step`.
fn move_toward(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else {
        value + step * (target - value).signum()
    }
}

/// Speed change rate: accelerate when speeding up in either direction, brake otherwise.
fn rate_toward(speed: f32, target: f32, cfg: &MotorConfig) -> f32 {
    if target.abs() > speed.abs() {
        cfg.accel_mps2
    } else {
        cfg.brake_mps2
    }
}

/// Speed with the engine running: full throttle goes to top speed, reverse to the reverse cap.
fn engine_speed(speed: f32, row: f32, dt: f32, cfg: &MotorConfig) -> f32 {
    let target = if row >= 0.0 {
        cfg.top_speed_mps * row
    } else {
        cfg.reverse_speed_mps * row
    };
    move_toward(speed, target, rate_toward(speed, target, cfg) * dt)
}

/// Speed with no engine: coast down to paddle speed first, then paddle forward or back.
fn paddle_speed(speed: f32, row: f32, dt: f32, cfg: &MotorConfig) -> f32 {
    if speed.abs() > cfg.paddle_speed_mps {
        move_toward(speed, 0.0, cfg.coast_decel_mps2 * dt)
    } else {
        let target = cfg.paddle_speed_mps * row;
        move_toward(speed, target, rate_toward(speed, target, cfg) * dt)
    }
}

/// A point the hull may not move onto: too shallow water, or a dock.
fn blocked(lake: &LakeLayout, p: Vec2, hull: &BoatConfig) -> Option<StepEvent> {
    if hull_hits_dock(lake, p, hull) {
        Some(StepEvent::BlockedDock)
    } else if lake.depth_at(p) < hull.min_water_depth_m {
        Some(StepEvent::BlockedShore)
    } else {
        None
    }
}

/// Moves the hull along its heading, each axis on its own (as the rowing boat does). Returns the
/// distance moved, the block if any, and the speed just before a block.
fn slide(boat: &mut Boat, lake: &LakeLayout, hull: &BoatConfig, dt: f32) -> (f32, Option<StepEvent>, f32) {
    let start = boat.pos;
    let speed = boat.speed;
    let delta = boat.forward() * speed * dt;
    let mut event = StepEvent::Moved;

    let try_x = Vec2::new(boat.pos.x + delta.x, boat.pos.y);
    match blocked(lake, try_x, hull) {
        Some(e) => event = e,
        None => boat.pos.x = try_x.x,
    }
    let try_z = Vec2::new(boat.pos.x, boat.pos.y + delta.y);
    match blocked(lake, try_z, hull) {
        Some(e) => {
            if event == StepEvent::Moved || e == StepEvent::BlockedDock {
                event = e;
            }
        }
        None => boat.pos.y = try_z.y,
    }

    let moved = (boat.pos - start).length();
    if event == StepEvent::Moved {
        (moved, None, 0.0)
    } else {
        boat.speed = 0.0;
        (moved, Some(event), speed.abs())
    }
}

/// Advances the motor boat by `dt` seconds. A wreck never moves. A repaired boat with fuel and
/// health runs its engine. Otherwise it coasts and paddles with no fuel use.
pub fn motor_step(
    boat: &mut Boat,
    state: &mut MotorState,
    controls: BoatControls,
    dt: f32,
    lake: &LakeLayout,
    cfg: &MotorConfig,
) -> MotorStep {
    if state.is_wrecked() {
        boat.speed = 0.0;
        return MotorStep {
            moved_m: 0.0,
            blocked: None,
            engine_on: false,
            out_of_fuel: false,
            bump_speed: 0.0,
        };
    }

    let row = controls.row.clamp(-1.0, 1.0);
    let engine_on = state.engine_running();
    boat.speed = if engine_on {
        engine_speed(boat.speed, row, dt, cfg)
    } else {
        paddle_speed(boat.speed, row, dt, cfg)
    };

    // Wider turns at speed: the turn rate falls from the slow to the fast value as speed rises.
    let ratio = (boat.speed.abs() / cfg.top_speed_mps).min(1.0);
    let turn_deg = cfg.turn_rate_slow_deg_per_sec
        + (cfg.turn_rate_fast_deg_per_sec - cfg.turn_rate_slow_deg_per_sec) * ratio;
    boat.yaw += controls.turn.clamp(-1.0, 1.0) * turn_deg.to_radians() * dt;

    let speed_fraction = ratio;
    let (moved_m, blocked_event, bump_speed) = slide(boat, lake, &cfg.hull, dt);

    let mut out_of_fuel = false;
    if engine_on {
        let burn = cfg.idle_litres_per_sec * dt + cfg.litres_per_metre * moved_m * speed_fraction;
        state.burn(burn);
        out_of_fuel = !state.has_fuel();
    }

    MotorStep {
        moved_m,
        blocked: blocked_event,
        engine_on,
        out_of_fuel,
        bump_speed,
    }
}
