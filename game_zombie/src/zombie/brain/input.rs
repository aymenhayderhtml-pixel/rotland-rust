//! Brain inputs and outputs: what the caller knows and what the body should do.

use glam::Vec3;
use physics::PhysicsWorld;

use super::super::attack::AttackHit;
use super::super::herd::HerdZombie;
use super::super::senses::Noise;
use super::super::state::ZombieState;
use game_core::damage::DamageInfo;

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
