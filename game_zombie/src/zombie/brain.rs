//! The zombie's brain (port of ZombieAI.cs, ZombieMotion.cs, ZombieWounds.cs, ZombieCrawl.cs).
//! Pure: it decides where to walk, when to bite and how a hit changes things. It never moves the body.
//! The caller moves the body by `BrainOutput::velocity`, turns it to `yaw` and applies the damage of
//! `attack_hit`.

use std::sync::{Arc, Mutex};

use glam::Vec3;
use physics::PhysicsWorld;

use super::attack::{AttackHit, ZombieAttack};
use super::brain_motion::MotionNumbers;
use super::defs::{ZombieBehaviourDef, ZombieDef};
use super::herd::{HerdZombie, ZombieHorde};
use super::rng::Rng;
use super::senses::{Noise, Senses};
use super::state::ZombieState;
use super::stalker::StalkerConfig;
use super::steering::ZombieSteering;
use game_core::damage::DamageInfo;

pub(super) const MOVING_SPEED: f32 = 0.1;

/// What the caller knows this frame. The brain reads it and returns a `BrainOutput`.
pub struct BrainInput<'a> {
    /// Feet on the ground.
    pub position: Vec3,
    /// Body yaw in radians, as Godot's Rotation.Y (0 faces -Z).
    pub yaw: f32,
    /// Not read by the brain: gravity belongs to the body. Passed so callers send what the brief asks.
    pub on_floor: bool,
    /// The target's feet, or None when there is no living target.
    pub target: Option<Vec3>,
    /// Sounds made this frame. Each one is checked against this zombie's hearing.
    pub heard: &'a [Noise],
    /// Flat unit direction toward the target from the flow field, or None when it has none.
    pub flow_dir: Option<Vec3>,
    /// A hit that landed this frame. The caller has already applied its damage.
    pub took_damage: Option<DamageInfo>,
    /// Health is zero. Death is final for this brain.
    pub is_dead: bool,
    /// Walls block sight and feeler rays through this world.
    pub world: &'a PhysicsWorld,
    /// Other active zombies nearby, so an idle or wandering zombie can join a chase.
    pub nearby_zombies: &'a [HerdZombie],
    /// Recent corpse positions nearby that an idle zombie might stop to eat.
    pub corpses: &'a [Vec3],
    /// Whether the target is on a roof, ladder or high box out of reach.
    pub target_unreachable: bool,
    /// Explicit leg hit flag (or inferred from hit_point / damage info).
    pub leg_hit: bool,
    /// Whether the player is inside the safe zone (Godot ZombiePlayerLink.cs / SealsOff).
    pub player_in_safe_zone: bool,
    /// Water depth in metres at a world point (0 on land), or None. Zombies refuse steps into water
    /// deeper than `ZombieWade.max_depth_m`. None keeps the old behaviour (no water limit).
    pub water_depth: Option<&'a dyn Fn(Vec3) -> f32>,
}

impl<'a> BrainInput<'a> {
    pub fn new(position: Vec3, yaw: f32, world: &'a PhysicsWorld) -> Self {
        Self {
            position,
            yaw,
            on_floor: true,
            target: None,
            heard: &[],
            flow_dir: None,
            took_damage: None,
            is_dead: false,
            world,
            nearby_zombies: &[],
            corpses: &[],
            target_unreachable: false,
            leg_hit: false,
            player_in_safe_zone: false,
            water_depth: None,
        }
    }
}

/// Which body clip should play. The caller maps it to the animation name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimClip {
    Idle,
    Walk,
    Run,
    Attack,
    /// Played on a flinch and during a stagger (the stagger clip in Godot).
    Hit,
    Die,
    /// Spotted the player and screaming to alert others.
    Scream,
    /// Kneeling or leaning at a corpse eating.
    Eat,
    /// Banging at the foot of a ladder or wall.
    Bang,
    /// Crawling on hands and dragging legs.
    Crawl,
}

/// What the body should do this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BrainOutput {
    /// Horizontal walk velocity in m/s, already eased toward the wish.
    pub velocity: Vec3,
    /// Yaw to turn the body to this frame, in radians.
    pub yaw: f32,
    pub state: ZombieState,
    /// A bite that landed this frame. The caller applies `damage` to the target.
    pub attack_hit: Option<AttackHit>,
    pub anim: AnimClip,
    /// True while a strong hit has stopped the zombie.
    pub staggered: bool,
    /// True on the single frame a scream starts, alerting others and playing sound.
    pub scream: bool,
    /// Last resort displacement when completely stuck.
    pub teleport: Option<Vec3>,
}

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
}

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

    pub fn update(&mut self, ctx: &BrainInput<'_>, dt: f32) -> BrainOutput {
        self.just_screamed = false;
        if ctx.is_dead || self.state == ZombieState::Dead {
            self.enter_dead();
            return BrainOutput {
                velocity: Vec3::ZERO,
                yaw: ctx.yaw,
                state: ZombieState::Dead,
                attack_hit: None,
                anim: AnimClip::Die,
                staggered: false,
                scream: false,
                teleport: None,
            };
        }

        let effective_target = if self.effective_safe_zone(ctx) {
            None
        } else {
            ctx.target
        };

        self.stagger_timer = (self.stagger_timer - dt).max(0.0);
        let flinched = match &ctx.took_damage {
            Some(info) => self.on_hit(info, effective_target, ctx.position.y, ctx.leg_hit),
            None => false,
        };
        if let Some(spot) = self.last_audible(ctx) {
            self.hear_noise(spot);
        }
        self.senses
            .update(dt, ctx.position, forward(ctx.yaw), effective_target, ctx.world);

        let step = if self.is_staggered() {
            Step::default()
        } else if let Some(target) = effective_target
            && let Some(stalk) = self.stalker_think(ctx, target, dt)
        {
            stalk
        } else {
            self.think(ctx, dt)
        };

        self.walk_velocity = self.next_walk_velocity(ctx, &step, dt);
        let yaw = self.next_yaw(ctx, dt);
        let teleport = self.steering.take_teleport();
        BrainOutput {
            velocity: self.walk_velocity,
            yaw,
            state: self.state,
            attack_hit: step.hit,
            anim: self.anim_clip(flinched, step.wish),
            staggered: self.is_staggered(),
            scream: self.just_screamed,
            teleport,
        }
    }

    pub(super) fn effective_safe_zone(&self, ctx: &BrainInput<'_>) -> bool {
        ctx.player_in_safe_zone && !self.ignores_safe_zone
    }

    pub(super) fn is_staggered(&self) -> bool {
        self.stagger_timer > 0.0
    }

    fn think(&mut self, ctx: &BrainInput<'_>, dt: f32) -> Step {
        self.time_in_state += dt;
        let effective_target = if self.effective_safe_zone(ctx) {
            None
        } else {
            ctx.target
        };
        if effective_target.is_none() && matches!(self.state, ZombieState::Chase | ZombieState::Attack) {
            self.enter_wander(ctx.position);
            return Step::default();
        }
        if let Some(spot) = self.lure {
            return self.think_lured(ctx, spot, dt);
        }
        match self.state {
            ZombieState::Idle => self.think_idle(ctx, dt),
            ZombieState::Wander => self.think_wander(ctx, dt),
            ZombieState::Investigate => self.think_investigate(ctx, dt),
            ZombieState::Chase => self.think_chase(ctx, dt),
            ZombieState::Attack => self.think_attack(ctx, dt),
            ZombieState::Scream => self.think_scream(ctx, dt),
            ZombieState::Eat => self.think_eat(ctx, dt),
            ZombieState::Bang => self.think_bang(ctx, dt),
            ZombieState::Dead => Step::default(),
        }
    }

    fn anim_clip(&self, flinched: bool, wish: Vec3) -> AnimClip {
        if self.state == ZombieState::Dead {
            return AnimClip::Die;
        }
        if self.is_staggered() || flinched {
            return AnimClip::Hit;
        }
        if self.state == ZombieState::Attack {
            return AnimClip::Attack;
        }
        if self.crawler {
            return AnimClip::Crawl;
        }
        let moving = self.walk_velocity.length() > MOVING_SPEED || wish.length() > MOVING_SPEED;
        match self.state {
            ZombieState::Dead => AnimClip::Die,
            ZombieState::Attack => AnimClip::Attack,
            ZombieState::Scream => AnimClip::Scream,
            ZombieState::Eat => AnimClip::Eat,
            ZombieState::Bang => AnimClip::Bang,
            ZombieState::Chase if moving => AnimClip::Run,
            ZombieState::Wander | ZombieState::Investigate if moving => AnimClip::Walk,
            _ => AnimClip::Idle,
        }
    }
}

fn forward(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

