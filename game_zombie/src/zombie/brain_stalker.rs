//! Night stalker glue (R61-11): turns the pure `stalker_step` into the brain's walk, and keeps the
//! stalker quiet (it never screams). Normal zombies never reach this code.

use glam::{Vec2, Vec3};

use super::brain::{BrainInput, Step, ZombieBrain};
use super::stalker::{StalkerConfig, StalkerStep, is_stalker, stalker_step};
use super::state::ZombieState;

/// The kind a stalker is swapped for when it may not spawn now (a plain day zombie).
pub const REPICK_KIND: &str = "walker";

/// Returns `kind` when it may spawn (or is not a stalker); a stalker that may not spawn becomes
/// `REPICK_KIND`. The caller then spawns that kind instead (one swap, no loop).
pub fn pick_or_repick(kind: &str, allowed: bool) -> &str {
    if allowed || !is_stalker(kind) { kind } else { REPICK_KIND }
}

/// The walk velocity for one stalker step. `dir` is the flat direction to walk in (toward the player).
/// Speed 0 (frozen while seen) gives a zero velocity.
pub fn stalker_wish(step: StalkerStep, dir: Vec2) -> Vec3 {
    let flat = dir.normalize_or_zero() * step.speed;
    Vec3::new(flat.x, 0.0, flat.y)
}

impl ZombieBrain {
    /// Makes this brain a night stalker: no screams, and movement from `stalker_step`.
    pub fn set_stalker(&mut self, cfg: StalkerConfig) {
        self.stalker = Some(cfg);
        self.scream_chance = 0.0;
    }

    /// The player's flat facing this frame (unit vector on the ground). Used for the stalker's view cone.
    pub fn set_player_facing(&mut self, facing: Vec3) {
        self.player_facing = facing;
    }

    /// Stalker movement for this frame, or None when the normal brain should act: not a stalker, or
    /// close enough to bite (the normal chase and attack rules take over there).
    pub(super) fn stalker_think(&mut self, ctx: &BrainInput<'_>, target: Vec3, dt: f32) -> Option<Step> {
        let cfg = self.stalker.clone()?;
        let to_player = target - ctx.position;
        let flat = Vec2::new(to_player.x, to_player.z);
        let dist = flat.length();
        if dist <= self.numbers.attack_range {
            return None;
        }
        let facing = Vec2::new(self.player_facing.x, self.player_facing.z);
        let step = stalker_step(&cfg, flat, facing, dist);
        self.enter_stalker_state(step.rush);
        self.time_in_state += dt;
        let dir = ctx.flow_dir.map_or(flat, |d| Vec2::new(d.x, d.z));
        Some(Step { wish: stalker_wish(step, dir), hit: None })
    }

    /// Chase while rushing, Wander while creeping (so the walk and run clips play as for other zombies).
    fn enter_stalker_state(&mut self, rush: bool) {
        let want = if rush { ZombieState::Chase } else { ZombieState::Wander };
        if self.state != want {
            self.enter(want);
        }
    }
}
