//! Fire in the game (R89): owns the fire grid (`game::fire`) and asks the world what burns
//! (`sample.rs`). Per-frame steps, damage and flame particles are in `app/frame_fire.rs`; the
//! pure rules are in `game_core::fire` and `data/fire.json`.

mod sample;

use game::fire::{FireConfig, FireCounts, FireEnv, FireGrid};
use glam::{Vec2, Vec3};
use world::WorldGenerator;

// new: DECISIONS 2026-12-06 (R89 fire seed; any constant)
/// Seed of the fire's random rolls.
const FIRE_SEED: u64 = 0x0F1E_2026;

/// The fire of the world. Empty (no fire at all) when `data/fire.json` does not load.
pub struct FirePlay {
    cfg: Option<FireConfig>,
    grid: Option<FireGrid>,
}

impl Default for FirePlay {
    fn default() -> Self {
        Self::new()
    }
}

impl FirePlay {
    /// Loads `data/fire.json`. A broken file turns fire off instead of stopping the game.
    pub fn new() -> Self {
        let cfg = match FireConfig::load() {
            Ok(c) => Some(c),
            Err(e) => {
                log::warn!("fire off: {e}");
                None
            }
        };
        let grid = cfg.clone().map(|c| FireGrid::new(c, FIRE_SEED));
        Self { cfg, grid }
    }

    /// A new world (or a load) starts with no fire: saves do not keep fire.
    pub fn clear(&mut self) {
        if let Some(cfg) = self.cfg.clone() {
            self.grid = Some(FireGrid::new(cfg, FIRE_SEED));
        }
    }

    /// Colour of the char marks, if fire is on.
    pub fn char_color(&self) -> Option<[u8; 4]> {
        self.cfg.as_ref().map(|c| c.draw.char_color)
    }

    /// The fire grid, if fire is on.
    pub fn grid(&self) -> Option<&FireGrid> {
        self.grid.as_ref()
    }

    /// Fire counts for the stats (zero when fire is off).
    pub fn counts(&self) -> FireCounts {
        self.grid.as_ref().map(|g| g.counts()).unwrap_or_default()
    }

    /// A molotov bursts at `pos`: dry cells in the molotov radius catch fire, bare ground gets a
    /// short flame pool. Returns how many cells were lit.
    pub fn ignite_molotov(&mut self, pos: Vec3, wg: &WorldGenerator) -> usize {
        let Some(cfg) = self.cfg.as_ref() else { return 0 };
        let (radius, pool) = (cfg.molotov.radius_m, cfg.molotov.pool_s);
        self.ignite(pos, radius, pool, wg)
    }

    /// A frag grenade blast at `pos` lights the dry cells near it (no pool).
    pub fn ignite_blast(&mut self, pos: Vec3, wg: &WorldGenerator) -> usize {
        let Some(cfg) = self.cfg.as_ref() else { return 0 };
        let radius = cfg.explosion_radius_m;
        self.ignite(pos, radius, 0.0, wg)
    }

    /// Lights the dry cells within `radius` of `pos` (no flame pool). Used by scenes and blasts.
    pub fn ignite(&mut self, pos: Vec3, radius: f32, pool_s: f32, wg: &WorldGenerator) -> usize {
        let Some(grid) = self.grid.as_mut() else { return 0 };
        let road_m = grid.cfg().road_half_m;
        let camp = sample::camp_xz(wg);
        let camp_m = grid.cfg().camp_safe_m;
        let sample = |p: Vec2| sample::fuel_at(wg, road_m, p);
        let safe = |p: Vec2| camp.is_some_and(|c| c.distance(p) <= camp_m);
        grid.ignite_area(Vec2::new(pos.x, pos.z), radius, pool_s, &sample, &safe)
    }

    /// Advances the fire by `dt` game seconds with the weather and the player's position.
    pub fn update(&mut self, dt: f32, env: FireEnv, player: Vec3, wg: &WorldGenerator) {
        let Some(grid) = self.grid.as_mut() else { return };
        let road_m = grid.cfg().road_half_m;
        let camp = sample::camp_xz(wg);
        let camp_m = grid.cfg().camp_safe_m;
        let sample = |p: Vec2| sample::fuel_at(wg, road_m, p);
        let safe = |p: Vec2| camp.is_some_and(|c| c.distance(p) <= camp_m);
        grid.step(dt, &env, Vec2::new(player.x, player.z), &sample, &safe);
    }
}
