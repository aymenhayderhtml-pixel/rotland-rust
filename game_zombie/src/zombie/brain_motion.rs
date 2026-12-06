//! R78 motion for one zombie: the crowd push, then the speed and turn limits (`smooth.rs`).
//! Staggered and bite-frame zombies are not pushed, so their hits still land.

use glam::Vec3;

use super::brain::{BrainInput, Step, ZombieBrain};
use super::defs::ZombieBehaviourDef;
use super::smooth::{steer_velocity, turn_toward};
use super::variation;
use crate::crowd::{spread_velocity, CrowdConfig, Neighbour};

/// Motion tuning for one brain, from `data/zombies.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct MotionNumbers {
    pub(super) max_accel: f32,
    pub(super) max_brake: f32,
    pub(super) max_turn: f32,
    pub(super) crowd: CrowdConfig,
    pub(super) speed_min: f32,
    pub(super) speed_max: f32,
    pub(super) hold_fraction: f32,
    pub(super) pull_per_metre: f32,
}

impl MotionNumbers {
    pub(super) fn from_tuning(t: &ZombieBehaviourDef) -> Self {
        Self {
            max_accel: t.max_accel,
            max_brake: t.max_brake,
            max_turn: t.max_turn_rate,
            crowd: CrowdConfig {
                radius: t.crowd_radius,
                time_horizon: t.crowd_time_horizon,
                neighbour_range: t.crowd_neighbour_range,
                max_neighbours: t.crowd_max_neighbours,
                max_push: t.crowd_max_push,
                min_spacing: t.crowd_min_spacing,
            },
            speed_min: t.speed_variation_min,
            speed_max: t.speed_variation_max,
            hold_fraction: t.attack_hold_fraction,
            pull_per_metre: t.attack_pull_per_metre,
        }
    }

    /// The seeded speed multiplier for one zombie.
    pub(super) fn speed_scale(&self, seed: u64) -> f32 {
        variation::speed_scale(seed, self.speed_min, self.speed_max)
    }
}

impl ZombieBrain {
    /// The walk velocity after the crowd push and the accel limit.
    pub(super) fn next_walk_velocity(&self, ctx: &BrainInput<'_>, step: &Step, dt: f32) -> Vec3 {
        let mut wish = step.wish;
        if self.crowd_push_allowed(ctx, step) {
            let me = glam::Vec2::new(ctx.position.x, ctx.position.z);
            let others: Vec<Neighbour> = ctx
                .nearby_zombies
                .iter()
                .map(|z| Neighbour {
                    pos: to_d2(glam::Vec2::new(z.position.x, z.position.z)),
                    vel: to_d2(glam::Vec2::new(z.velocity.x, z.velocity.z)),
                })
                .collect();
            let pref = glam::Vec2::new(wish.x, wish.z);
            let pushed = spread_velocity(to_d2(me), to_d2(pref), &others, &self.motion.crowd, dt);
            wish = Vec3::new(pushed.x, 0.0, pushed.y);
        }
        steer_velocity(
            self.walk_velocity,
            wish,
            self.motion.max_accel,
            self.motion.max_brake,
            self.motion.max_turn,
            dt,
        )
    }

    /// The yaw after the turn-rate limit.
    pub(super) fn next_yaw(&self, ctx: &BrainInput<'_>, dt: f32) -> f32 {
        let look = match self.look_point {
            Some(p) => p - ctx.position,
            None => self.walk_velocity,
        };
        let flat = Vec3::new(look.x, 0.0, look.z);
        if flat.length_squared() < 1e-4 {
            return ctx.yaw;
        }
        let target = (-flat.x).atan2(-flat.z);
        turn_toward(ctx.yaw, target, self.motion.max_turn, dt)
    }

    /// Attackers are pushed too (that is where a crowd stacks round the player). Not on a bite frame and
    /// not while staggered, so a landing hit is never moved out of its reach that same frame.
    fn crowd_push_allowed(&self, ctx: &BrainInput<'_>, step: &Step) -> bool {
        !self.far_kinematic && !ctx.nearby_zombies.is_empty() && step.hit.is_none() && !self.is_staggered()
    }
}

fn to_d2(v: glam::Vec2) -> dodgy_2d::Vec2 {
    dodgy_2d::Vec2::new(v.x, v.y)
}

