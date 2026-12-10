//! The zombie's brain (port of ZombieAI.cs, ZombieMotion.cs, ZombieWounds.cs, ZombieCrawl.cs).
//! Pure: it decides where to walk, when to bite and how a hit changes things. It never moves the body.
//! The caller moves the body by `BrainOutput::velocity`, turns it to `yaw` and applies the damage of
//! `attack_hit`.

use std::sync::{Arc, Mutex};

use glam::Vec3;

use super::attack::{AttackHit, ZombieAttack};
use super::brain_motion::MotionNumbers;
use super::herd::ZombieHorde;
use super::rng::Rng;
use super::senses::Senses;
use super::state::ZombieState;
use super::stalker::StalkerConfig;
use super::steering::ZombieSteering;

mod construct;
mod input;
mod update;

pub use input::{AnimClip, BrainInput, BrainOutput};

#[derive(Clone, Copy, Debug)]
pub(super) struct Numbers {
    pub(super) wander_speed: f32,
    pub(super) chase_speed: f32,
    pub(super) attack_range: f32,
    pub(super) hearing_multiplier: f32,
    pub(super) strong_hit_damage: f32,
    pub(super) stagger_seconds: f32,
    pub(super) look_around_seconds: f32,
    pub(super) crawler_speed: f32,
    pub(super) leg_hit_height: f32,
    pub(super) leg_hits_to_crawl: u32,
    pub(super) scream_seconds: f32,
    pub(super) eat_min_seconds: f32,
    pub(super) eat_max_seconds: f32,
    pub(super) eat_random_chance: f32,
    pub(super) eat_near_corpse_chance: f32,
    pub(super) corpse_spot_radius: f32,
    pub(super) herd_radius: f32,
    /// R79: chance an idle zombie follows the scent or noise (when it has one) instead of wandering.
    pub(super) hunt_chance: f32,
    /// R79: ring spot for chasers near a crowd: ring radius (m) and the zone (m) where it applies.
    pub(super) ring_radius: f32,
    pub(super) ring_zone: f32,
    pub(super) herd_check_seconds: f32,
    pub(super) bang_seconds: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Step {
    pub(super) wish: Vec3,
    pub(super) hit: Option<AttackHit>,
}

/// One zombie's brain. Build with `new`, then call `update` once per frame.
#[derive(Clone, Debug)]
pub struct ZombieBrain {
    pub(super) state: ZombieState,
    pub(super) numbers: Numbers,
    pub(super) home: Vec3,
    pub(super) senses: Senses,
    pub(super) attack: ZombieAttack,
    pub(super) steering: ZombieSteering,
    pub(super) rng: Rng,
    pub(super) time_in_state: f32,
    pub(super) timer: f32,
    pub(super) looking_around: bool,
    pub(super) goal: Vec3,
    pub(super) look_point: Option<Vec3>,
    pub(super) walk_velocity: Vec3,
    pub(super) stagger_timer: f32,
    pub(super) crawler: bool,
    pub(super) leg_hits: u32,
    pub(super) scream_chance: f32,
    pub(super) hideout_override: Option<bool>,
    pub(super) bang_on_arrive: bool,
    pub(super) herd_timer: f32,
    pub(super) horde: Option<Arc<Mutex<ZombieHorde>>>,
    pub(super) just_screamed: bool,
    pub(super) eat_chance_override: Option<f32>,
    pub(super) is_screamer: bool,
    pub(super) has_screamed: bool,
    pub(super) horde_steer: Option<Vec3>,
    /// R53: a point (the owned horse) this zombie walks to instead of the player. None = the player.
    pub(super) lure: Option<Vec3>,
    /// R61-11: the night stalker's tuning (None for every other zombie).
    pub(super) stalker: Option<StalkerConfig>,
    /// R61-11: the player's flat facing this frame; a stalker freezes while it looks at the stalker.
    pub(super) player_facing: Vec3,
    /// R78: crowd push, speed and turn limits, seeded speed scale.
    pub(super) motion: MotionNumbers,
    /// R79: where scent and noise lead this zombie this frame (set by the caller), None when nothing.
    pub(super) hunt_goal: Option<Vec3>,
    /// R79: this zombie's own bearing round the target (radians), fixed by its seed.
    pub(super) ring_angle: f32,
    /// R81: when true, skip Rapier feeler raycasts and ORCA crowd push while far.
    pub(super) far_kinematic: bool,
    /// R83: true for zombies that climbed over the camp wall so they can chase inside camp.
    pub(super) ignores_safe_zone: bool,
    /// V10 W6 Z6: the wander and chase speeds before the night chase scale (see `set_night_chase`).
    pub(super) base_wander_speed: f32,
    pub(super) base_chase_speed: f32,
}

impl ZombieBrain {
    pub(super) fn effective_safe_zone(&self, ctx: &BrainInput<'_>) -> bool {
        ctx.player_in_safe_zone && !self.ignores_safe_zone
    }

    pub(super) fn is_staggered(&self) -> bool {
        self.stagger_timer > 0.0
    }
}
