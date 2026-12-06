//! Wound marks on one zombie (R87): a capped list, oldest first. Each mark is attached to a rig
//! joint in bind space, so it moves with the body. Pure rules.

use glam::Vec3;

/// One wound mark. `q` is the point in the joint's bind space, `normal` the outward direction in
/// model space, `age` seconds since the hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wound {
    pub joint: usize,
    pub q: Vec3,
    pub normal: Vec3,
    pub age: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WoundList {
    items: Vec<Wound>,
}

impl WoundList {
    /// Adds a mark. At the cap the oldest mark goes first. Returns true when one was dropped.
    pub fn push(&mut self, wound: Wound, cap: usize) -> bool {
        let mut dropped = false;
        while self.items.len() >= cap.max(1) {
            self.items.remove(0);
            dropped = true;
        }
        self.items.push(wound);
        dropped
    }

    /// Ages every mark by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        for w in &mut self.items {
            w.age += dt;
        }
    }

    pub fn items(&self) -> &[Wound] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// A fresh mark is wet and red; after `fresh_sec` it is a dried, near-black mark.
pub fn is_fresh(wound: &Wound, fresh_sec: f32) -> bool {
    wound.age < fresh_sec
}
