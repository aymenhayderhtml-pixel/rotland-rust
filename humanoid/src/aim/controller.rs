//! Per-character aim state: look pitch, recoil spring and reload timer.

use super::spring::{apply_pitch_x, step_spring_exact};
use super::{AimClassConfig, AimConfig, AimJoints};
use super::{
    APPLY_EPS, MAX_BACK_MULTIPLIER, RECOIL_ARM_SHARE, RECOIL_CHEST_SHARE, RECOIL_SPINE_SHARE,
    SETTLE_EPS,
};
use crate::pose_buffer::LocalTransform;
use crate::stance::StanceClass;

/// Per-character upper-body look pitch, recoil spring, and reload timer.
#[derive(Clone, Debug)]
pub struct AimController {
    config: AimConfig,
    class: Option<StanceClass>,
    target_pitch: f32,
    smoothed_pitch: f32,
    recoil_deg: f32,
    recoil_vel: f32,
    reload_remaining: f32,
}

impl Default for AimController {
    fn default() -> Self {
        Self::new()
    }
}

impl AimController {
    /// Creates a controller backed by the shared `data/aim.json` config.
    pub fn new() -> Self {
        Self::with_config(AimConfig::load_shared().clone())
    }

    /// Creates a controller with an explicit `AimConfig` (preferred for unit tests).
    pub fn with_config(config: AimConfig) -> Self {
        Self {
            config,
            class: None,
            target_pitch: 0.0,
            smoothed_pitch: 0.0,
            recoil_deg: 0.0,
            recoil_vel: 0.0,
            reload_remaining: 0.0,
        }
    }

    /// Updates the equipped weapon class; stops any active recoil and reload.
    pub fn set_class(&mut self, class: Option<StanceClass>) {
        self.class = class;
        self.recoil_deg = 0.0;
        self.recoil_vel = 0.0;
        self.reload_remaining = 0.0;
    }

    /// Sets camera look pitch in radians (positive looks upward), clamped to configured limits.
    pub fn set_look_pitch(&mut self, radians: f32) {
        if !radians.is_finite() {
            return;
        }
        self.target_pitch = self.clamp_pitch(radians);
    }

    /// Adds one shot's recoil kick for the active weapon class, capped at `maxKickDeg`.
    pub fn fire(&mut self) {
        let Some(cfg) = self.active_class_config() else {
            return;
        };
        let max_kick = self.config.max_kick_deg.max(0.0);
        let kick = cfg.kick_deg.max(0.0);
        self.recoil_deg = (self.recoil_deg + kick).min(max_kick);
        self.recoil_vel = self.recoil_vel.max(0.0);
    }

    /// Returns the reload clip name and playback speed that makes the clip last `seconds`.
    pub fn start_reload(
        &mut self,
        seconds: f32,
        clip_duration: impl Fn(&str) -> Option<f32>,
    ) -> Option<(&str, f32)> {
        if !seconds.is_finite() || seconds <= 0.0 {
            return None;
        }
        let class = self.class?;
        let duration = {
            let clip_name = self.config.class_for(class)?.reload_clip.as_deref()?;
            clip_duration(clip_name)?
        };
        if !duration.is_finite() || duration <= 0.0 {
            return None;
        }
        let speed = duration / seconds;
        self.reload_remaining = seconds;
        let clip_name = self.config.class_for(class)?.reload_clip.as_deref()?;
        Some((clip_name, speed))
    }

    /// Stops any active reload timer immediately.
    pub fn cancel_reload(&mut self) {
        self.reload_remaining = 0.0;
    }

    /// Returns `true` while a reload started via `start_reload` is still running.
    pub fn is_reloading(&self) -> bool {
        self.reload_remaining > 0.0
    }

    /// Advances look-pitch smoothing, closed-form recoil spring, and reload timer by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }

        let rate = self.config.pitch_rate.max(0.0);
        if rate > 0.0 {
            let alpha = 1.0 - (-rate * dt).exp();
            self.smoothed_pitch = self.clamp_pitch(
                self.smoothed_pitch + (self.target_pitch - self.smoothed_pitch) * alpha,
            );
        }

        if let Some(cfg) = self.active_class_config() {
            let (next_x, next_v) = step_spring_exact(
                self.recoil_deg,
                self.recoil_vel,
                cfg.stiffness,
                cfg.damping,
                dt,
            );
            let max_kick = self.config.max_kick_deg.max(0.0);
            self.recoil_deg = next_x.clamp(-max_kick, max_kick);
            self.recoil_vel = next_v;
            if self.recoil_deg.abs() < SETTLE_EPS && self.recoil_vel.abs() < SETTLE_EPS {
                self.recoil_deg = 0.0;
                self.recoil_vel = 0.0;
            }
        } else {
            self.recoil_deg = 0.0;
            self.recoil_vel = 0.0;
        }

        if self.reload_remaining > 0.0 {
            self.reload_remaining = (self.reload_remaining - dt).max(0.0);
        }
    }

    /// Applies look pitch and weapon recoil to the local pose. `aim_weight` is in `0..=1`.
    pub fn apply(&self, joints: &AimJoints, local: &mut [LocalTransform], aim_weight: f32) {
        let Some(cfg) = self.active_class_config() else {
            return;
        };
        let aim_w = if aim_weight.is_finite() {
            aim_weight.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let carry = self.config.carry_pitch_fraction.clamp(0.0, 1.0);
        let pitch_scale = carry + (1.0 - carry) * aim_w;
        let effective_pitch = self.smoothed_pitch * pitch_scale;
        let recoil_rad = self.recoil_deg.to_radians();

        if effective_pitch.abs() <= APPLY_EPS && recoil_rad.abs() <= APPLY_EPS {
            return;
        }

        let pb = self.config.pitch_bones;
        apply_pitch_x(local, joints.spine, effective_pitch * pb.spine + recoil_rad * RECOIL_SPINE_SHARE);
        apply_pitch_x(local, joints.chest, effective_pitch * pb.chest + recoil_rad * RECOIL_CHEST_SHARE);
        apply_pitch_x(local, joints.neck, effective_pitch * pb.neck);
        apply_pitch_x(local, joints.head, effective_pitch * pb.head);
        apply_pitch_x(local, joints.upper_arm_r, recoil_rad * RECOIL_ARM_SHARE);

        if let Some(chest_idx) = joints.chest
            && chest_idx < local.len()
            && cfg.kick_deg > 0.0
            && cfg.kick_back > 0.0
        {
            let ratio = (self.recoil_deg / cfg.kick_deg).clamp(0.0, MAX_BACK_MULTIPLIER);
            local[chest_idx].0.z += ratio * cfg.kick_back;
        }
    }

    /// Current recoil kick angle in degrees.
    pub fn kick_deg(&self) -> f32 {
        self.recoil_deg
    }

    /// Current smoothed camera pitch in radians.
    pub fn smoothed_pitch(&self) -> f32 {
        self.smoothed_pitch
    }

    fn active_class_config(&self) -> Option<&AimClassConfig> {
        self.class.and_then(|c| self.config.class_for(c))
    }

    fn clamp_pitch(&self, radians: f32) -> f32 {
        let max_up = self.config.max_pitch_up_deg.max(0.0).to_radians();
        let max_down = self.config.max_pitch_down_deg.max(0.0).to_radians();
        radians.clamp(-max_down, max_up)
    }
}
