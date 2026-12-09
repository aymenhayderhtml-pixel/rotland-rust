//! One raider's live state and the small enums the AI and the models read.

use glam::Vec3;

/// Raiders start their ids here so they never collide with zombies (from 100),
/// animals (`1 << 32`) or horses (`1 << 33`).
pub const FIRST_RAIDER_ID: u64 = 1 << 34;

/// What a raider is doing. `Dead` is final; the body stays for a while.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiderState {
    /// Walking around the checkpoint or camp spot.
    Patrol,
    /// Something was seen or heard; brief pause before the fight.
    Alert,
    /// Shooting at the player or a zombie.
    Combat,
    /// Running to a point where the threat cannot see them.
    Cover,
    /// Killed: the body is waiting to be removed.
    Dead,
}

/// Who a raider is fighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiderTarget {
    Player,
    Zombie(u64),
}

/// Animation state of a raider, mapped to a clip by the model code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiderAnim {
    Idle,
    Walk,
    Run,
    Aim,
    Fire,
    Die,
}

/// One armed raider.
#[derive(Clone, Debug)]
pub struct Raider {
    pub id: u64,
    /// The group (checkpoint or roaming band) it spawned with.
    pub group: u64,
    /// Where the group stands: the patrol centre.
    pub home: Vec3,
    pub patrol_point: Vec3,
    pub position: Vec3,
    pub yaw: f32,
    pub health: f32,
    pub max_health: f32,
    pub state: RaiderState,
    pub target: Option<RaiderTarget>,
    /// General per-state timer (alert delay, patrol pause).
    pub state_timer: f32,
    pub fire_timer: f32,
    pub bite_timer: f32,
    /// How long the current target has been out of reach.
    pub lost_timer: f32,
    pub cover_point: Option<Vec3>,
    pub cover_timer: f32,
    pub death_timer: f32,
    pub anim: RaiderAnim,
}

impl Raider {
    /// A fresh raider of a group at `at`, at full health.
    pub fn new(id: u64, group: u64, at: Vec3, max_health: f32) -> Self {
        Self {
            id,
            group,
            home: at,
            patrol_point: at,
            position: at,
            yaw: 0.0,
            health: max_health,
            max_health,
            state: RaiderState::Patrol,
            target: None,
            state_timer: 0.0,
            fire_timer: 0.0,
            bite_timer: 0.0,
            lost_timer: 0.0,
            cover_point: None,
            cover_timer: 0.0,
            death_timer: 0.0,
            anim: RaiderAnim::Idle,
        }
    }

    /// Health as 0.0..=1.0 (0 when max is 0).
    pub fn health_fraction(&self) -> f32 {
        if self.max_health > 0.0 {
            (self.health / self.max_health).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// True once killed (the body may still be there).
    pub fn is_dead(&self) -> bool {
        self.state == RaiderState::Dead
    }
}
