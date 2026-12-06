//! The footprint pool: a ring of prints, plus the stride rule that decides when a step leaves one.

use glam::{Vec2, Vec3};

use crate::marks::Ring;

use super::config::FootprintConfig;

/// What a print is left in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Snow,
    Mud,
}

/// One print on the ground (world position, feet on the ground) with its age in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub pos: Vec3,
    pub surface: Surface,
    pub age: f32,
}

/// Walking distance tracker: a step is due every `stride` metres, and the feet alternate sides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StepTrail {
    last: Option<Vec2>,
    right: bool,
}

/// Returns `Some(right_foot)` when `pos` is at least `stride_m` from the last step.
/// The first call only records the position.
pub fn step_due(trail: &mut StepTrail, pos: Vec2, stride_m: f32) -> Option<bool> {
    match trail.last {
        None => {
            trail.last = Some(pos);
            None
        }
        Some(last) if pos.distance(last) >= stride_m => {
            trail.last = Some(pos);
            trail.right = !trail.right;
            Some(trail.right)
        }
        Some(_) => None,
    }
}

/// The ring of prints and their fading.
#[derive(Clone, Debug)]
pub struct FootprintPool {
    ring: Ring<Footprint>,
    lifetime: f32,
    fade: f32,
}

impl FootprintPool {
    /// An empty pool sized and timed from the config.
    pub fn new(cfg: &FootprintConfig) -> Self {
        Self {
            ring: Ring::new(cfg.max_footprints),
            lifetime: cfg.lifetime_sec.max(0.0),
            fade: cfg.fade_sec.max(0.0),
        }
    }

    /// Adds a print at `pos` (feet on the ground). A print on a foot's side is placed by the caller.
    pub fn push(&mut self, pos: Vec3, surface: Surface) {
        if pos.is_finite() {
            self.ring.push(Footprint { pos, surface, age: 0.0 });
        }
    }

    /// Ages every print by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        for f in self.ring.iter_mut() {
            f.age += dt;
        }
    }

    /// Scale of a print at `age`: 1 while fresh, fading to 0 over the last `fade` seconds.
    pub fn scale_at(&self, age: f32) -> f32 {
        if age >= self.lifetime {
            0.0
        } else if self.fade > 0.0 && age > self.lifetime - self.fade {
            ((self.lifetime - age) / self.fade).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// Prints still visible, with their draw scale.
    pub fn visible(&self) -> impl Iterator<Item = (Footprint, f32)> + '_ {
        self.ring.iter().filter_map(move |f| {
            let s = self.scale_at(f.age);
            (s > 0.0).then_some((*f, s))
        })
    }

    /// Prints held (faded or not).
    pub fn len(&self) -> usize {
        self.ring.len()
    }

    /// True when no print is held.
    pub fn is_empty(&self) -> bool {
        self.ring.is_empty()
    }

    /// Removes every print.
    pub fn clear(&mut self) {
        self.ring.clear();
    }
}
