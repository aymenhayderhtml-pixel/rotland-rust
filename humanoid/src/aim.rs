//! Upper-body look-pitch aiming, damped-spring weapon recoil, and reload timing.

const DEFAULT_VERSION: u32 = 1; // data: aim.json version
const DEFAULT_MAX_PITCH_UP_DEG: f32 = 55.0; // data: aim.json maxPitchUpDeg
const DEFAULT_MAX_PITCH_DOWN_DEG: f32 = 50.0; // data: aim.json maxPitchDownDeg
const DEFAULT_PITCH_SPINE: f32 = 0.2; // data: aim.json pitchBones.spine
const DEFAULT_PITCH_CHEST: f32 = 0.35; // data: aim.json pitchBones.chest
const DEFAULT_PITCH_NECK: f32 = 0.2; // data: aim.json pitchBones.neck
const DEFAULT_PITCH_HEAD: f32 = 0.25; // data: aim.json pitchBones.head
const DEFAULT_CARRY_PITCH_FRACTION: f32 = 0.25; // data: aim.json carryPitchFraction
const DEFAULT_PITCH_RATE: f32 = 18.0; // data: aim.json pitchRate
const DEFAULT_MAX_KICK_DEG: f32 = 22.0; // data: aim.json maxKickDeg

/// Sign for positive pitch/recoil rotation around local X (+X right, +Y up, -Z forward).
/// Positive rotation around +X rotates forward (-Z) upward (+Y) and tilts upright (+Y) back (+Z).
const PITCH_SIGN: f32 = 1.0; // new: DECISIONS 2026-11-23
const RECOIL_SPINE_SHARE: f32 = 0.2; // new: DECISIONS 2026-11-23
const RECOIL_CHEST_SHARE: f32 = 0.5; // new: DECISIONS 2026-11-23
const RECOIL_ARM_SHARE: f32 = 0.3; // new: DECISIONS 2026-11-23
const MAX_BACK_MULTIPLIER: f32 = 2.0; // new: DECISIONS 2026-11-23
const SPRING_CRIT_EPS: f32 = 1e-4; // new: DECISIONS 2026-11-23
const SETTLE_EPS: f32 = 1e-4; // new: DECISIONS 2026-11-23
const APPLY_EPS: f32 = 1e-5; // new: DECISIONS 2026-11-23
const HALF: f32 = 0.5; // new: DECISIONS 2026-11-23
const TWO: f32 = 2.0; // new: DECISIONS 2026-11-23

mod config;
mod controller;
mod joints;
mod spring;

pub use config::{AimClassConfig, AimConfig, PitchBones};
pub use controller::AimController;
pub use joints::AimJoints;
