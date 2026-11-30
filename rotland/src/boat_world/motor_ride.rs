//! One frame of the motor boat being driven (R50-06b1): the motor rules, zombies that reach the hull,
//! hard bumps, and the engine noise on its interval. The caller gives the controls and the zombies.
//! Runs only while the player is seated (`boat_world::motor_rider`), so nobody aboard = no change.

use game::boats::{
    Boat, BoatControls, MotorConfig, MotorState, MotorStep, apply_damage, bump_damage,
    distance_to_hull, float_y, motor_noise, motor_step, zombie_damage,
};
use game::zombie::water_rule::{ZombieWade, can_strike_from_water};
use glam::{Vec2, Vec3};
use world::LakeLayout;

/// Time since the last engine noise. It only moves while the engine runs (see `motor_frame`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NoiseTimer {
    elapsed: f32,
}

impl NoiseTimer {
    /// Adds `dt`. True once per `interval` seconds (the spare time carries over).
    pub fn tick(&mut self, dt: f32, interval: f32) -> bool {
        self.elapsed += dt.max(0.0);
        if interval > 0.0 && self.elapsed >= interval {
            self.elapsed -= interval;
            true
        } else {
            false
        }
    }

    /// Forgets the time: the next engine noise waits a full interval again.
    pub fn reset(&mut self) {
        self.elapsed = 0.0;
    }
}

/// What one frame of driving gets: the controls, the frame time and the zombies (world xz).
pub struct MotorInput<'a> {
    pub controls: BoatControls,
    pub dt: f32,
    pub zombies: &'a [Vec2],
}

/// What one frame of driving did, for the game loop.
#[derive(Clone, Debug, PartialEq)]
pub struct MotorFrame {
    pub step: MotorStep,
    /// Engine noise `(position, radius)` this frame, only on the noise interval.
    pub noise: Option<(Vec3, f32)>,
    /// Health taken from zombies that reach the hull this frame.
    pub zombie_hits: f32,
    /// Health taken from a hard bump this frame.
    pub bump: f32,
    /// True once, on the frame the last fuel was used.
    pub out_of_fuel_notice: bool,
}

/// How many of the zombies can hit the hull now: they must be able to reach it (the R49 wade rule:
/// standing depth and the grab reach), not just be near it.
fn zombies_reaching(boat: &Boat, zombies: &[Vec2], lake: &LakeLayout, cfg: &MotorConfig) -> usize {
    let w = cfg.hull.zombie_wade;
    let wade = ZombieWade {
        max_depth_m: w.max_depth_m,
        grab_reach_m: w.grab_reach_m,
    };
    zombies
        .iter()
        .filter(|&&z| {
            can_strike_from_water(lake.depth_at(z), distance_to_hull(boat, z, &cfg.hull), &wade)
        })
        .count()
}

/// The engine noise for this frame: None when the engine is off, or between two noise events.
fn engine_noise(
    boat: &Boat,
    state: &MotorState,
    timer: &mut NoiseTimer,
    input: &MotorInput,
    lake: &LakeLayout,
    cfg: &MotorConfig,
) -> Option<(Vec3, f32)> {
    let pos = Vec3::new(boat.pos.x, float_y(lake), boat.pos.y);
    match motor_noise(state, input.controls.row, pos, cfg) {
        Some(noise) if timer.tick(input.dt, cfg.noise_interval_sec) => Some(noise),
        Some(_) => None,
        None => {
            timer.reset();
            None
        }
    }
}

/// Drives the motor boat one frame: the motor rules once, then the bump and zombie damage, then the
/// engine noise. Damage never removes the boat or the rider (health stops at 0).
pub fn motor_frame(
    boat: &mut Boat,
    state: &mut MotorState,
    timer: &mut NoiseTimer,
    input: MotorInput,
    lake: &LakeLayout,
    cfg: &MotorConfig,
) -> MotorFrame {
    let step = motor_step(boat, state, input.controls, input.dt, lake, cfg);
    let bump = bump_damage(step.bump_speed, cfg);
    apply_damage(state, bump);
    let reaching = zombies_reaching(boat, input.zombies, lake, cfg);
    let zombie_hits = zombie_damage(input.dt, cfg) * reaching as f32;
    apply_damage(state, zombie_hits);
    let noise = engine_noise(boat, state, timer, &input, lake, cfg);
    MotorFrame {
        out_of_fuel_notice: step.out_of_fuel,
        step,
        noise,
        zombie_hits,
        bump,
    }
}
