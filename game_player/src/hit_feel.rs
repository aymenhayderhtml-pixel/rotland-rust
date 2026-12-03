//! Pure, deterministic hit-feel rules: hit pause, melee camera shake, and pooled blood marks.

use std::f32::consts::TAU;

use glam::Vec3;
use serde::Deserialize;

/// Tuning parameters loaded from `data/hit_feel.json`.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HitFeelConfig {
    pub hit_pause_sec: f32,
    pub hit_pause_cooldown_sec: f32,
    pub flash_duration_sec: f32,
    pub shake_amplitude_m: f32,
    pub shake_duration_sec: f32,
    pub shake_freq_hz: f32,
    pub blood_max_marks: usize,
    pub blood_lifetime_sec: f32,
    pub blood_fade_sec: f32,
    pub blood_hit_radius_m: f32,
    pub blood_kill_radius_m: f32,
    pub blood_y_offset_m: f32,
}

impl Default for HitFeelConfig {
    fn default() -> Self {
        Self {
            hit_pause_sec: 0.045,         // data: hit_feel.json hitPauseSec
            hit_pause_cooldown_sec: 0.08, // data: hit_feel.json hitPauseCooldownSec
            flash_duration_sec: 0.12,     // data: hit_feel.json flashDurationSec
            shake_amplitude_m: 0.045,     // data: hit_feel.json shakeAmplitudeM
            shake_duration_sec: 0.14,     // data: hit_feel.json shakeDurationSec
            shake_freq_hz: 38.0,          // data: hit_feel.json shakeFreqHz
            blood_max_marks: 48,          // data: hit_feel.json bloodMaxMarks
            blood_lifetime_sec: 25.0,     // data: hit_feel.json bloodLifetimeSec
            blood_fade_sec: 4.0,          // data: hit_feel.json bloodFadeSec
            blood_hit_radius_m: 0.38,     // data: hit_feel.json bloodHitRadiusM
            blood_kill_radius_m: 0.62,    // data: hit_feel.json bloodKillRadiusM
            blood_y_offset_m: 0.025,      // data: hit_feel.json bloodYOffsetM
        }
    }
}

impl HitFeelConfig {
    /// Loads `data/hit_feel.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/hit_feel.json");
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        serde_json::from_str(&raw).map_err(|e| format!("invalid hit_feel.json: {e}"))
    }
}

/// Non-stacking combat hit-pause timer with post-pause cooldown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HitPause {
    remaining: f32,
    cooldown: f32,
}

impl HitPause {
    /// Creates an inactive hit-pause state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a hit pause only when neither paused nor inside cooldown.
    pub fn trigger(&mut self, cfg: &HitFeelConfig) {
        if self.remaining <= 0.0 && self.cooldown <= 0.0 {
            self.remaining = cfg.hit_pause_sec.max(0.0);
            self.cooldown = cfg.hit_pause_cooldown_sec.max(0.0);
        }
    }

    /// Advances pause and cooldown timers by `dt` seconds and returns whether still paused.
    pub fn tick(&mut self, dt: f32) -> bool {
        if dt.is_finite() && dt > 0.0 {
            self.remaining = (self.remaining - dt).max(0.0);
            self.cooldown = (self.cooldown - dt).max(0.0);
        }
        self.is_paused()
    }

    /// Returns `true` while the hit pause is active.
    pub fn is_paused(&self) -> bool {
        self.remaining > 0.0
    }
}

/// Short damped camera shake on player melee hits, suppressed while driving.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeleeShake {
    timer: f32,
    duration: f32,
    amp: f32,
    freq_hz: f32,
    seed: u32,
}

impl MeleeShake {
    /// Creates an idle melee camera shake state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a new melee shake and alternates the kick direction seed.
    pub fn trigger(&mut self, cfg: &HitFeelConfig) {
        self.timer = cfg.shake_duration_sec.max(0.0);
        self.duration = cfg.shake_duration_sec;
        self.amp = cfg.shake_amplitude_m;
        self.freq_hz = cfg.shake_freq_hz;
        self.seed = self.seed.wrapping_add(1);
    }

    /// Immediately clears any active shake.
    pub fn clear(&mut self) {
        self.timer = 0.0;
    }

    /// Advances the shake timer or clears immediately when `driving` is true.
    pub fn update(&mut self, dt: f32, driving: bool, cfg: &HitFeelConfig) {
        if driving {
            self.clear();
            return;
        }
        if dt.is_finite() && dt > 0.0 && self.timer > 0.0 {
            self.timer = (self.timer - dt).max(0.0);
            self.freq_hz = cfg.shake_freq_hz;
        }
    }

    /// Returns the world-space camera offset along `right` and `up` for the current shake.
    pub fn offset(&self, right: Vec3, up: Vec3) -> Vec3 {
        if self.timer <= 0.0 || self.duration <= 0.0 || self.amp <= 0.0 {
            return Vec3::ZERO;
        }
        let sign = if self.seed & 1 == 0 { 1.0 } else { -1.0 };
        let env = (self.timer / self.duration).clamp(0.0, 1.0) * self.amp;
        let elapsed = (self.duration - self.timer).max(0.0);
        let phase = TAU * self.freq_hz * elapsed;
        (right * (sign * phase.cos()) + up * (sign * phase.sin())) * env
    }
}

/// One pooled ground blood splat instance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BloodMark {
    pub pos: Vec3,
    pub normal: Vec3,
    pub yaw: f32,
    pub radius: f32,
    pub age: f32,
    pub lifetime: f32,
}

/// Fixed-capacity pool of ground blood marks that reuses the oldest entry at cap.
#[derive(Clone, Debug, Default)]
pub struct BloodPool {
    marks: Vec<BloodMark>,
    max_marks: usize,
}

impl BloodPool {
    /// Creates an empty pool capped at `max_marks` active splats.
    pub fn new(max_marks: usize) -> Self {
        Self { marks: Vec::with_capacity(max_marks), max_marks }
    }

    /// Spawns a blood mark, overwriting the oldest mark in place when at capacity.
    pub fn spawn(&mut self, pos: Vec3, normal: Vec3, yaw: f32, radius: f32, lifetime: f32) {
        if self.max_marks == 0
            || !lifetime.is_finite()
            || !radius.is_finite()
            || lifetime <= 0.0
            || radius <= 0.0
        {
            return;
        }
        let mark = BloodMark { pos, normal, yaw, radius, age: 0.0, lifetime };
        if self.marks.len() >= self.max_marks {
            let mut oldest_idx = 0;
            for i in 1..self.marks.len() {
                if self.marks[i].age > self.marks[oldest_idx].age {
                    oldest_idx = i;
                }
            }
            self.marks[oldest_idx] = mark;
        } else {
            self.marks.push(mark);
        }
    }

    /// Advances mark ages by `dt` seconds and drops expired marks.
    pub fn update(&mut self, dt: f32) {
        if dt.is_finite() && dt > 0.0 {
            for mark in &mut self.marks {
                mark.age += dt;
            }
            self.marks.retain(|m| m.age < m.lifetime);
        }
    }

    /// Removes all marks from the pool.
    pub fn clear(&mut self) {
        self.marks.clear();
    }

    /// Returns the slice of active blood marks.
    pub fn marks(&self) -> &[BloodMark] {
        &self.marks
    }

    /// Returns `1.0` until `lifetime - fade_sec`, then shrinks linearly to `0.0`.
    pub fn scale_factor(mark: &BloodMark, fade_sec: f32) -> f32 {
        if mark.lifetime <= 0.0 || mark.age >= mark.lifetime {
            return 0.0;
        }
        let remaining = mark.lifetime - mark.age;
        if fade_sec <= 0.0 || remaining >= fade_sec {
            1.0
        } else {
            (remaining / fade_sec).clamp(0.0, 1.0)
        }
    }
}
