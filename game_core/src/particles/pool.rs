//! Capped particle pool: fixed capacity, no allocation after `new`, dead particles are removed
//! in place. Gravity is positive downward (sparks fall, smoke uses a negative value to rise).

use glam::Vec3;

/// One live particle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub age: f32,
    pub life: f32,
    pub size0: f32,
    pub size1: f32,
    pub color0: [f32; 4],
    pub color1: [f32; 4],
    pub gravity: f32,
    pub drag: f32,
    pub additive: bool,
}

/// What the renderer needs for one particle: where, how big, what colour (already blended over
/// its life) and which blend mode.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleInstance {
    pub pos: Vec3,
    pub size: f32,
    pub color: [f32; 4],
    pub additive: bool,
}

/// Fixed-capacity pool of particles.
#[derive(Clone, Debug)]
pub struct ParticlePool {
    items: Vec<Particle>,
    cap: usize,
}

impl ParticlePool {
    /// An empty pool that never holds more than `cap` particles.
    pub fn new(cap: usize) -> Self {
        Self { items: Vec::with_capacity(cap), cap }
    }

    /// Adds a particle; returns false (and drops it) when the pool is full.
    pub fn spawn(&mut self, p: Particle) -> bool {
        if self.items.len() >= self.cap || !p.pos.is_finite() {
            return false;
        }
        self.items.push(p);
        true
    }

    /// Ages every particle by `dt` seconds and removes the ones whose life is over.
    pub fn update(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let mut i = 0;
        while i < self.items.len() {
            let p = &mut self.items[i];
            p.age += dt;
            if p.age >= p.life {
                self.items.swap_remove(i);
                continue;
            }
            p.vel.y -= p.gravity * dt;
            p.vel *= (-p.drag * dt).exp();
            p.pos += p.vel * dt;
            i += 1;
        }
    }

    /// Particles alive now.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when no particle is alive.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Most particles the pool holds.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Removes every particle.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Writes one instance per live particle into `out` (cleared first; reuses its memory).
    pub fn fill_instances(&self, additive: bool, out: &mut Vec<ParticleInstance>) {
        out.clear();
        for p in self.items.iter().filter(|p| p.additive == additive) {
            out.push(instance_of(p));
        }
    }
}

/// The instance for one particle at its current age.
pub fn instance_of(p: &Particle) -> ParticleInstance {
    let t = if p.life > 0.0 { (p.age / p.life).clamp(0.0, 1.0) } else { 1.0 };
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    ParticleInstance {
        pos: p.pos,
        size: lerp(p.size0, p.size1),
        color: [
            lerp(p.color0[0], p.color1[0]),
            lerp(p.color0[1], p.color1[1]),
            lerp(p.color0[2], p.color1[2]),
            lerp(p.color0[3], p.color1[3]),
        ],
        additive: p.additive,
    }
}
