//! Raft and skiff motion on the water: throttle, turning and the shore stop.

use glam::Vec2;

use super::config::RaftTuning;

/// Which floating vehicle this is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaftKind {
    Cargo,
    Skiff,
}

impl RaftKind {
    /// The model file name stem (`assets/models/vehicles/<stem>.glb`).
    pub fn model_stem(self) -> &'static str {
        match self {
            RaftKind::Cargo => "cargo_raft",
            RaftKind::Skiff => "skiff",
        }
    }

    /// The short name used in raft ids (`raft_cargo_0`, `raft_skiff_0`).
    pub fn id_prefix(self) -> &'static str {
        match self {
            RaftKind::Cargo => "cargo",
            RaftKind::Skiff => "skiff",
        }
    }

    /// The tuning block for this kind in `RaftsConfig`.
    pub fn tuning(self, cfg: &super::config::RaftsConfig) -> &RaftTuning {
        match self {
            RaftKind::Cargo => &cfg.cargo,
            RaftKind::Skiff => &cfg.skiff,
        }
    }
}

/// One raft or skiff. `pos` is on the XZ plane.
#[derive(Clone, Debug, PartialEq)]
pub struct Raft {
    pub id: String,
    pub kind: RaftKind,
    pub pos: Vec2,
    pub yaw: f32,
    pub speed: f32,
}

impl Raft {
    /// Forward direction on XZ (AGENTS rule 5: forward = (-sin yaw, -cos yaw)).
    pub fn forward(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
}

/// Player input, each -1..1. `throttle` +1 goes forward, -1 reverses. `turn` +1 turns left.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RaftControls {
    pub throttle: f32,
    pub turn: f32,
}

/// What one step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaftStep {
    Moved,
    BlockedShore,
}

/// Moves `value` toward `target` by at most `step`.
fn move_toward(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else {
        value + step * (target - value).signum()
    }
}

/// Advances the raft by `dt` seconds. A step that would leave the water (`is_water` false) stops the
/// raft dead and keeps it where it was, so a raft never drives onto land.
pub fn step(
    raft: &mut Raft,
    controls: RaftControls,
    dt: f32,
    cfg: &RaftTuning,
    is_water: &dyn Fn(Vec2) -> bool,
) -> RaftStep {
    let throttle = controls.throttle.clamp(-1.0, 1.0);
    let turn = controls.turn.clamp(-1.0, 1.0);
    let target = if throttle >= 0.0 {
        throttle * cfg.top_speed_mps
    } else {
        throttle * cfg.reverse_speed_mps
    };
    let rate = if target.abs() < raft.speed.abs() { cfg.brake_mps2 } else { cfg.accel_mps2 };
    raft.speed = move_toward(raft.speed, target, rate * dt);
    raft.yaw += turn * cfg.turn_rate_deg_per_sec.to_radians() * dt;

    let next = raft.pos + raft.forward() * raft.speed * dt;
    if is_water(next) {
        raft.pos = next;
        RaftStep::Moved
    } else {
        raft.speed = 0.0;
        RaftStep::BlockedShore
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raft(kind: RaftKind) -> Raft {
        Raft { id: "r".into(), kind, pos: Vec2::ZERO, yaw: 0.0, speed: 0.0 }
    }

    #[test]
    fn skiff_reaches_top_speed_faster_than_cargo() {
        let cfg = super::super::config::RaftsConfig::from_json(include_str!("../../../data/rafts.json"))
            .expect("parses");
        let water = |_: Vec2| true;
        let mut cargo = raft(RaftKind::Cargo);
        let mut skiff = raft(RaftKind::Skiff);
        for _ in 0..30 {
            step(&mut cargo, RaftControls { throttle: 1.0, turn: 0.0 }, 0.1, &cfg.cargo, &water);
            step(&mut skiff, RaftControls { throttle: 1.0, turn: 0.0 }, 0.1, &cfg.skiff, &water);
        }
        assert!(skiff.speed > cargo.speed);
        assert!((cargo.speed - cfg.cargo.top_speed_mps).abs() < 1e-4);
    }

    #[test]
    fn forward_throttle_moves_toward_minus_z_at_yaw_zero() {
        let cfg = RaftTuning::default();
        let water = |_: Vec2| true;
        let mut r = raft(RaftKind::Cargo);
        for _ in 0..10 {
            step(&mut r, RaftControls { throttle: 1.0, turn: 0.0 }, 0.1, &cfg, &water);
        }
        assert!(r.pos.y < 0.0 && r.pos.x.abs() < 1e-5);
    }

    #[test]
    fn shore_stops_the_raft_and_keeps_position() {
        let cfg = RaftTuning::default();
        let water = |p: Vec2| p.y > -1.0;
        let mut r = raft(RaftKind::Skiff);
        r.speed = 3.0;
        let before = r.pos;
        let out = step(&mut r, RaftControls { throttle: 1.0, turn: 0.0 }, 1.0, &cfg, &water);
        assert_eq!(out, RaftStep::BlockedShore);
        assert_eq!(r.pos, before);
        assert_eq!(r.speed, 0.0);
    }
}
