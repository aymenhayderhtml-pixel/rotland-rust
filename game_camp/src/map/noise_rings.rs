//! Minimap noise rings: a small capped pool of rings for guns, the car and screams.
//!
//! Pure logic only: no drawing. Numbers come from `data/noise_rings.json`.
//! New feature (R61-04). Rings are not saved.

use glam::Vec2;
use serde::Deserialize;

/// What made the noise. The draw code picks the colour from `colors` in the data file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoiseKind {
    Gun,
    Car,
    Scream,
}

/// One ring on the minimap. `age` is seconds since it was pushed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseRing {
    pub kind: NoiseKind,
    pub position: Vec2,
    pub radius: f32,
    pub age: f32,
}

/// Pool limits, read from `data/noise_rings.json`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoiseRingConfig {
    pub cap: usize,
    pub lifetime_seconds: f32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawNoiseRingConfig {
    cap: usize,
    lifetime_seconds: f32,
}

impl NoiseRingConfig {
    /// Reads `cap` and `lifetimeSeconds` from the JSON text and checks them.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let raw: RawNoiseRingConfig =
            serde_json::from_str(text).map_err(|e| format!("noise_rings.json: {e}"))?;
        let cfg = Self {
            cap: raw.cap,
            lifetime_seconds: raw.lifetime_seconds,
        };
        cfg.validate()?;
        Ok(cfg)
    }

    /// Cap must be 1..=200 and the lifetime must be above zero.
    // new: DECISIONS 2026-12-05 (sanity bound on the pool size, not a tuning number)
    pub fn validate(&self) -> Result<(), String> {
        if self.cap == 0 || self.cap > 200 {
            return Err(format!("noise ring cap must be 1..=200, got {}", self.cap));
        }
        if self.lifetime_seconds.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return Err(format!(
                "noise ring lifetime must be above zero, got {}",
                self.lifetime_seconds
            ));
        }
        Ok(())
    }
}

/// A capped pool of noise rings.
#[derive(Debug, Clone)]
pub struct NoiseRings {
    cfg: NoiseRingConfig,
    rings: Vec<NoiseRing>,
}

impl NoiseRings {
    pub fn new(cfg: NoiseRingConfig) -> Self {
        Self {
            cfg,
            rings: Vec::with_capacity(cfg.cap),
        }
    }

    /// Adds a ring. A radius of zero or less is ignored. A full pool replaces the oldest ring.
    pub fn push(&mut self, kind: NoiseKind, position: Vec2, radius: f32) {
        if radius <= 0.0 {
            return;
        }
        let ring = NoiseRing {
            kind,
            position,
            radius,
            age: 0.0,
        };
        if self.rings.len() < self.cfg.cap {
            self.rings.push(ring);
        } else if let Some(idx) = self.oldest_index() {
            self.rings[idx] = ring;
        }
    }

    /// Ages every ring. One step counts at most 1 second, so a long frame cannot skip a ring.
    /// Rings that reach the lifetime are dropped.
    // new: DECISIONS 2026-12-05 (1 s max step, keeps big frame hitches from wiping rings)
    pub fn tick(&mut self, dt: f32) {
        let step = dt.clamp(0.0, 1.0);
        for ring in &mut self.rings {
            ring.age += step;
        }
        let lifetime = self.cfg.lifetime_seconds;
        self.rings.retain(|ring| ring.age < lifetime);
    }

    pub fn rings(&self) -> &[NoiseRing] {
        &self.rings
    }

    pub fn clear(&mut self) {
        self.rings.clear();
    }

    /// 1.0 when the ring is new, 0.0 at the end of its lifetime.
    pub fn fade(&self, ring: &NoiseRing) -> f32 {
        (1.0 - ring.age / self.cfg.lifetime_seconds).clamp(0.0, 1.0)
    }

    fn oldest_index(&self) -> Option<usize> {
        self.rings
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.age.total_cmp(&b.1.age))
            .map(|(idx, _)| idx)
    }
}
