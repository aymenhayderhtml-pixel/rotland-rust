//! Bullet holes (R85): dark marks where shots hit walls and ground. The pool and its timing are in
//! `game_core::marks` (`data/impact_marks.json`); this module feeds it from shots and draws it.

mod render;

use game::marks::BulletHoles;

use crate::shooting::ShotImpact;
use render::HoleRenderer;

/// The hole pool plus its renderer.
pub struct HoleFx {
    holes: BulletHoles,
    lift_m: f32,
    radius_m: f32,
    renderer: HoleRenderer,
}

impl Default for HoleFx {
    fn default() -> Self {
        Self::new()
    }
}

impl HoleFx {
    /// Loads `data/impact_marks.json`; a broken file panics at start, like the other data files.
    pub fn new() -> Self {
        let cfg = game::marks::ImpactMarksConfig::load()
            .unwrap_or_else(|e| panic!("failed to load data/impact_marks.json: {e}"));
        Self {
            holes: BulletHoles::new(&cfg),
            lift_m: cfg.hole_lift_m,
            radius_m: cfg.hole_radius_m,
            renderer: HoleRenderer::new(),
        }
    }

    /// Adds a hole for every shot that hit the world this frame.
    pub fn push_impacts(&mut self, impacts: &[ShotImpact]) {
        for i in impacts {
            self.holes.push(i.point, i.normal);
        }
    }

    /// Removes every hole (a new world starts clean, R86).
    pub fn clear(&mut self) {
        self.holes.clear();
    }

    /// Ages the holes by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.holes.tick(dt);
    }

    /// Holes still on screen (for stats and tests).
    pub fn visible_count(&self) -> usize {
        self.holes.visible().count()
    }

    /// The batch for this frame's visible holes, or None when there are none.
    pub fn batch<'a>(&'a mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'a>> {
        let lift = self.lift_m;
        let radius = self.radius_m;
        let holes = &self.holes;
        self.renderer.build_batch(device, holes.visible(), lift, radius)
    }
}
