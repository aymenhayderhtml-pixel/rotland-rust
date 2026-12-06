//! Loose limb pieces (R87): a cut-off arm or head that flies a short way, lands on the ground,
//! tumbles and settles. Capped; each piece belongs to a zombie and vanishes with it. Pure maths.

use glam::Vec3;

/// One piece in the world. `ground` is the height it lands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LooseLimb {
    pub owner: u64,
    pub pos: Vec3,
    pub vel: Vec3,
    pub ground: f32,
    pub yaw: f32,
    pub spin: f32,
    pub age: f32,
}

/// Physics numbers for the step (from `gore.json`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LooseParams {
    pub gravity: f32,
    pub friction_per_sec: f32,
    pub life_sec: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LooseLimbs {
    items: Vec<LooseLimb>,
    max: usize,
}

impl LooseLimbs {
    pub fn new(max: usize) -> Self {
        Self { items: Vec::new(), max: max.max(1) }
    }

    /// Adds a piece. At the cap the oldest piece goes first. Returns true when one was dropped.
    pub fn spawn(&mut self, piece: LooseLimb) -> bool {
        let mut dropped = false;
        while self.items.len() >= self.max {
            self.items.remove(0);
            dropped = true;
        }
        self.items.push(piece);
        dropped
    }

    /// Moves every piece by `dt`: falls, bounces once, slides to a stop and spins down.
    pub fn step(&mut self, dt: f32, p: LooseParams) {
        for it in &mut self.items {
            it.age += dt;
            let on_ground = it.pos.y <= it.ground + 1e-4;
            if !on_ground || it.vel.y > 0.0 {
                it.vel.y -= p.gravity * dt;
            }
            it.pos += it.vel * dt;
            if it.pos.y <= it.ground {
                it.pos.y = it.ground;
                it.vel.y = if it.vel.y < -1.0 { -it.vel.y * 0.25 } else { 0.0 };
            }
            let damp = (-p.friction_per_sec * dt).exp();
            it.vel.x *= damp;
            it.vel.z *= damp;
            it.spin *= damp;
            it.yaw += it.spin * dt;
        }
    }

    /// Drops pieces whose owner is gone (`alive` false) or whose life is over.
    pub fn retain(&mut self, life_sec: f32, alive: &dyn Fn(u64) -> bool) {
        self.items.retain(|it| it.age < life_sec && alive(it.owner));
    }

    pub fn items(&self) -> &[LooseLimb] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
