//! Footprints (R88): prints left by the player's steps in snow and mud (and on wet ground). The
//! rules and the ring are in `game::footprints`; this module feeds the steps and draws the prints.
//! Zombies do not leave prints yet.

use game::footprints::{step_due, FootprintConfig, FootprintPool, StepTrail, Surface};
use glam::{Vec2, Vec3};

use crate::ground_discs::{GroundDisc, GroundDiscs};

const PRINT_COLOR: [u8; 4] = [40, 36, 34, 255]; // new: DECISIONS 2026-12-06 (R88 print, dark wet earth)

/// The prints on the ground and their drawing.
pub struct FootprintFx {
    cfg: FootprintConfig,
    pool: FootprintPool,
    trail: StepTrail,
    discs: GroundDiscs,
}

impl Default for FootprintFx {
    fn default() -> Self {
        Self::new()
    }
}

impl FootprintFx {
    /// Loads `data/footprints.json`; a broken file panics at start, like the other data files.
    pub fn new() -> Self {
        let cfg = FootprintConfig::load().unwrap_or_else(|e| panic!("failed to load data/footprints.json: {e}"));
        Self {
            pool: FootprintPool::new(&cfg),
            cfg,
            trail: StepTrail::default(),
            discs: GroundDiscs::new("footprint", PRINT_COLOR),
        }
    }

    /// Removes every print and the step tracker (a new world starts clean).
    pub fn clear(&mut self) {
        self.pool.clear();
        self.trail = StepTrail::default();
    }

    /// Ages the prints by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.pool.tick(dt);
    }

    /// Prints still held (for stats and tests).
    pub fn count(&self) -> usize {
        self.pool.len()
    }

    /// The rule for this ground (see `FootprintConfig::surface_for`).
    pub fn surface_for(&self, biome_key: &str, wetness: f32) -> Option<Surface> {
        self.cfg.surface_for(biome_key, wetness)
    }

    /// Feeds one walking player: a print is left every stride, feet alternating. `feet` is the
    /// ground point under the player, `yaw` the player's yaw (Godot convention), `ground_y` the height.
    pub fn walk(&mut self, feet: Vec2, ground_y: f32, yaw: f32, sprint: bool, surface: Option<Surface>) {
        let stride = if sprint { self.cfg.sprint_stride_m } else { self.cfg.stride_m };
        let Some(right) = step_due(&mut self.trail, feet, stride) else {
            return;
        };
        let Some(surface) = surface else {
            return;
        };
        // Facing direction (yaw forward = (-sin, -cos)); the feet sit to either side of it.
        let forward = Vec2::new(-yaw.sin(), -yaw.cos());
        let side = Vec2::new(-forward.y, forward.x) * if right { 1.0 } else { -1.0 };
        let at = feet + side * self.cfg.side_offset_m;
        self.pool.push(Vec3::new(at.x, ground_y, at.y), surface);
    }

    /// The batch of prints to draw, or None when there are none.
    pub fn batch(&mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'_>> {
        let size = self.cfg.size_m;
        let lift = self.cfg.lift_m;
        let pool = &self.pool;
        self.discs.batch(
            device,
            pool.visible().map(|(f, s)| GroundDisc { pos: f.pos, radius: size * s }),
            lift,
        )
    }
}
