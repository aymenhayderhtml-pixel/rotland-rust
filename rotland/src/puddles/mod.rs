//! Puddles (R88): flat dark water in the low spots near the player while the ground is wet. The spots
//! come from `game::wetness::puddle_spots`; they are found again when the player walks on or the
//! wetness changes, not every frame. Numbers: `data/wetness.json` (`puddles`).

use game::wetness::{puddle_spots, PuddleConfig, WetnessConfig};
use glam::{Vec2, Vec3};
use world::WorldGenerator;

use crate::ground_discs::{GroundDisc, GroundDiscs};

const PUDDLE_COLOR: [u8; 4] = [26, 34, 42, 255]; // new: DECISIONS 2026-12-06 (R88 puddle, dark still water)
const REFIND_MOVE_M: f32 = 1.5; // new: DECISIONS 2026-12-06 (R88 puddles re-found after 1.5 m of walking)
const REFIND_WET: f32 = 0.02; // new: DECISIONS 2026-12-06 (R88 puddles re-found after a 0.02 wetness change)
const REFIND_SECS: f32 = 1.0; // new: DECISIONS 2026-12-06 (R88 puddles re-found at least once a second)

/// The puddles near the player and their drawing.
pub struct PuddleFx {
    cfg: PuddleConfig,
    spots: Vec<GroundDisc>,
    centre: Option<Vec2>,
    last_wet: f32,
    timer: f32,
    discs: GroundDiscs,
}

impl Default for PuddleFx {
    fn default() -> Self {
        Self::new()
    }
}

impl PuddleFx {
    /// Loads `data/wetness.json`; a broken file panics at start, like the other data files.
    pub fn new() -> Self {
        let cfg = WetnessConfig::load()
            .unwrap_or_else(|e| panic!("failed to load data/wetness.json: {e}"))
            .puddles;
        Self {
            cfg,
            spots: Vec::new(),
            centre: None,
            last_wet: 0.0,
            timer: 0.0,
            discs: GroundDiscs::new("puddle", PUDDLE_COLOR),
        }
    }

    /// Forgets every puddle (a new world starts dry).
    pub fn clear(&mut self) {
        self.spots.clear();
        self.centre = None;
        self.last_wet = 0.0;
    }

    /// Puddles drawn right now.
    pub fn count(&self) -> usize {
        self.spots.len()
    }

    /// Finds the puddles again when they are due. `seed` is the world seed.
    pub fn update(&mut self, dt: f32, player: Vec3, wetness: f32, seed: i32, generator: &WorldGenerator) {
        self.timer -= dt.max(0.0);
        let here = Vec2::new(player.x, player.z);
        let moved = self.centre.is_none_or(|c| c.distance(here) > REFIND_MOVE_M);
        let wet_changed = (wetness - self.last_wet).abs() > REFIND_WET;
        if !(moved || wet_changed || self.timer <= 0.0) {
            return;
        }
        self.timer = REFIND_SECS;
        self.last_wet = wetness;
        self.centre = Some(here);
        let found = puddle_spots(&self.cfg, (here.x, here.y), wetness, seed);
        self.spots = found
            .into_iter()
            .map(|p| GroundDisc { pos: Vec3::new(p.x, generator.height(p.x, p.z), p.z), radius: p.radius })
            .collect();
    }

    /// The batch of puddles to draw, or None when there are none.
    pub fn batch(&mut self, device: &wgpu::Device) -> Option<engine::render::SkinnedBatch<'_>> {
        let lift = self.cfg.lift_m;
        self.discs.batch(device, self.spots.iter().copied(), lift)
    }
}
