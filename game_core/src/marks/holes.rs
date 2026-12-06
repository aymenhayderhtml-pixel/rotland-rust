//! Bullet holes: short-lived marks on walls and ground where a shot hit (R85).

use glam::Vec3;

use super::config::ImpactMarksConfig;
use super::ring::Ring;

/// One hole: where it is, which way its surface faces, and how old it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BulletHole {
    pub pos: Vec3,
    pub normal: Vec3,
    pub age: f32,
}

/// Pool of bullet holes.
#[derive(Clone, Debug)]
pub struct BulletHoles {
    ring: Ring<BulletHole>,
    lifetime: f32,
    fade: f32,
}

impl BulletHoles {
    /// An empty pool sized and timed from the config.
    pub fn new(cfg: &ImpactMarksConfig) -> Self {
        Self {
            ring: Ring::new(cfg.max_bullet_holes),
            lifetime: cfg.hole_lifetime_sec.max(0.0),
            fade: cfg.hole_fade_sec.max(0.0),
        }
    }

    /// Adds a hole at `pos` on a surface facing `normal` (a zero normal becomes up).
    pub fn push(&mut self, pos: Vec3, normal: Vec3) {
        let n = normal.normalize_or_zero();
        let normal = if n == Vec3::ZERO { Vec3::Y } else { n };
        if pos.is_finite() {
            self.ring.push(BulletHole { pos, normal, age: 0.0 });
        }
    }

    /// Ages every hole by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        for h in self.ring.iter_mut() {
            h.age += dt;
        }
    }

    /// Scale of a hole at `age`: 1 while fresh, fading to 0 over the last `fade` seconds,
    /// and 0 once the lifetime is over.
    pub fn scale_at(&self, age: f32) -> f32 {
        if age >= self.lifetime {
            0.0
        } else if self.fade > 0.0 && age > self.lifetime - self.fade {
            ((self.lifetime - age) / self.fade).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Holes still visible, with their draw scale (skips fully faded ones).
    pub fn visible(&self) -> impl Iterator<Item = (BulletHole, f32)> + '_ {
        self.ring.iter().filter_map(move |h| {
            let s = self.scale_at(h.age);
            (s > 0.0).then_some((*h, s))
        })
    }

    /// Number of holes held (faded or not).
    pub fn len(&self) -> usize {
        self.ring.len()
    }

    /// True when no hole is held.
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    /// Removes every hole.
    pub fn clear(&mut self) {
        self.ring.clear();
    }
}
