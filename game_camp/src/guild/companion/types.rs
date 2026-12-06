//! Public data types shared by companion AI, the game loop and rendering.

use glam::Vec3;

/// Animation clip state for rendering a companion body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionAnim {
    Idle,
    Walk,
    Run,
    Attack,
    Downed,
}

/// Minimal zombie snapshot passed to [`CompanionSquad::tick`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompanionTarget {
    pub id: u32,
    pub position: Vec3,
}

/// World snapshot needed for one companion update step.
pub struct CompanionWorld<'a> {
    pub player: Vec3,
    pub player_forward: Vec3,
    pub camp: Vec3,
    pub zombies: &'a [CompanionTarget],
}

/// Extended world & tactical context for smart companion AI (S7) and context lines (S8).
#[derive(Clone, Copy, Debug)]
pub struct CompanionContext<'a> {
    pub smart_enabled: bool,
    pub player_health_frac: f32,
    pub is_night: bool,
    pub is_storm: bool,
    pub is_rain: bool,
    pub has_brute_near: bool,
    pub allow_ranged: bool,
    pub cover_candidates: &'a [Vec3],
}

impl Default for CompanionContext<'_> {
    fn default() -> Self {
        Self {
            smart_enabled: false,
            player_health_frac: 1.0,
            is_night: false,
            is_storm: false,
            is_rain: false,
            has_brute_near: false,
            allow_ranged: false,
            cover_candidates: &[],
        }
    }
}

impl<'a> CompanionContext<'a> {
    /// Smart mode with utility scoring, behavior tree, ranged fire, and context lines enabled.
    pub fn smart() -> Self {
        Self {
            smart_enabled: true,
            allow_ranged: true,
            ..Self::default()
        }
    }
}

/// Gameplay events produced by companions during [`CompanionSquad::tick`], `damage`, or `on_morning`.
#[derive(Clone, Debug, PartialEq)]
pub enum CompanionEvent {
    Hit {
        companion: String,
        zombie_id: u32,
        damage: f32,
    },
    Downed {
        companion: String,
    },
    Recovered {
        companion: String,
    },
    /// R59: a recruit revived a downed teammate (player or another recruit).
    Revived {
        companion: String,
    },
    /// R91: companion spoke a context-driven text line (S8).
    Spoke {
        companion: String,
        line: String,
    },
}

/// Read-only render snapshot for one hired teammate.
#[derive(Clone, Debug, PartialEq)]
pub struct CompanionDraw {
    pub id: String,
    pub name: String,
    pub position: Vec3,
    pub yaw: f32,
    pub anim: CompanionAnim,
    pub health_fraction: f32,
}
