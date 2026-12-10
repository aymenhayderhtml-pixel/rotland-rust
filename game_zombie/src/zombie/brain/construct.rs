//! Building a brain and its simple accessors.

use glam::Vec3;

use super::super::attack::ZombieAttack;
use super::super::brain_motion::MotionNumbers;
use super::super::defs::{ZombieBehaviourDef, ZombieDef};
use super::super::rng::Rng;
use super::super::senses::Senses;
use super::super::state::ZombieState;
use super::super::steering::ZombieSteering;
use super::{Numbers, ZombieBrain};

/// A fixed bearing in [0, 2*PI) from a seed (a splitmix step, so nearby seeds differ).
fn seed_angle(seed: u64) -> f32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f32 / (1u64 << 53) as f32 * std::f32::consts::TAU
}

impl ZombieBrain {
    pub fn new(def: &ZombieDef, tuning: &ZombieBehaviourDef, home: Vec3, seed: u64) -> Self {
        let is_screamer = def.models.iter().any(|m| m.contains("screamer"));
        let is_crawler = def.models.iter().any(|m| m.contains("crawler"));
        let motion = MotionNumbers::from_tuning(tuning);
        let scale = motion.speed_scale(seed);
        let numbers = Numbers {
            wander_speed: def.wander_speed * scale,
            chase_speed: def.chase_speed * scale,
            attack_range: def.attack_range,
            hearing_multiplier: def.hearing_multiplier,
            strong_hit_damage: tuning.strong_hit_damage,
            stagger_seconds: tuning.stagger_fallback_seconds,
            look_around_seconds: tuning.look_around_seconds,
            crawler_speed: tuning.crawler_speed,
            leg_hit_height: tuning.leg_hit_height,
            leg_hits_to_crawl: tuning.leg_hits_to_crawl,
            scream_seconds: tuning.scream_seconds,
            eat_min_seconds: tuning.eat_min_seconds,
            eat_max_seconds: tuning.eat_max_seconds,
            eat_random_chance: tuning.eat_random_chance,
            eat_near_corpse_chance: tuning.eat_near_corpse_chance,
            corpse_spot_radius: tuning.corpse_spot_radius,
            herd_radius: tuning.herd_radius,
            hunt_chance: tuning.hunt_chance_on_idle,
            ring_radius: def.attack_range * tuning.attack_ring_fraction,
            ring_zone: tuning.attack_ring_zone_metres,
            herd_check_seconds: tuning.herd_check_seconds,
            bang_seconds: tuning.bang_seconds,
        };
        let steering = ZombieSteering::new(
            seed.wrapping_add(1),
            tuning.stuck_seconds,
            tuning.stuck_distance,
            tuning.escape_seconds,
            tuning.escape_tries_before_teleport,
            tuning.teleport_metres,
            tuning.blocked_memory as usize,
            tuning.blocked_radius,
        );
        let mut brain = Self {
            state: ZombieState::Idle,
            numbers,
            home,
            senses: Senses::new(def),
            attack: ZombieAttack::new(def),
            steering,
            rng: Rng::new(seed),
            time_in_state: 0.0,
            timer: 0.0,
            looking_around: false,
            goal: home,
            look_point: None,
            walk_velocity: Vec3::ZERO,
            stagger_timer: 0.0,
            crawler: is_crawler,
            leg_hits: 0,
            scream_chance: tuning.scream_chance,
            hideout_override: None,
            bang_on_arrive: false,
            herd_timer: 0.0,
            horde: None,
            just_screamed: false,
            eat_chance_override: None,
            is_screamer,
            has_screamed: false,
            horde_steer: None,
            hunt_goal: None,
            ring_angle: seed_angle(seed),
            lure: None,
            stalker: None,
            player_facing: Vec3::ZERO,
            motion,
            far_kinematic: false,
            ignores_safe_zone: false,
            base_wander_speed: numbers.wander_speed,
            base_chase_speed: numbers.chase_speed,
        };
        brain.enter_idle();
        brain
    }

    pub fn state(&self) -> ZombieState {
        self.state
    }

    pub fn home(&self) -> Vec3 {
        self.home
    }

    /// Last seen target spot known to this zombie's senses.
    pub fn last_seen(&self) -> Vec3 {
        self.senses.last_seen()
    }

    /// Staggers the zombie for at least `seconds` (a shove): no moving or attacking until it ends.
    pub fn stagger_for(&mut self, seconds: f32) {
        self.stagger_timer = self.stagger_timer.max(seconds);
    }

    /// Overrides the wander speed (used by slow avenue herds).
    pub fn set_wander_speed(&mut self, speed: f32) {
        self.numbers.wander_speed = speed;
    }
}
