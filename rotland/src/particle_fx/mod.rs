//! Game hooks for particles (R85): muzzle sparks and smoke, impact sparks and dust, campfire
//! flames and smoke. The rules and budgets are in `game_core::particles` (`data/particles.json`);
//! this module only decides where each effect starts and hands the list to the GPU renderer.

mod draw;
mod fires;
mod flames; // new: R89 grass-fire flames and smoke
mod exhaust; // new: DECISIONS 2026-12-16 (bike exhaust smoke)

use game::particles::{spawn_burst, spawn_steady, ParticleConfig, ParticleInstance, ParticlePool, PresetDef};
use glam::Vec3;

use engine::render::particles::ParticleVertex;

/// Step between the seeds of two spawns, so no two bursts share random values.
const SEED_STEP: u64 = 1_000_003; // new: DECISIONS 2026-12-06 (R85 seed step, any odd prime)
/// Height above a campfire's flame base where its smoke starts, in metres.
const SMOKE_START_M: f32 = 0.6; // new: DECISIONS 2026-12-06 (R85 smoke starts above the flames)

/// Owns the particle pool, the campfire emitters and the per-frame draw lists.
pub struct ParticleFx {
    config: Option<ParticleConfig>,
    pool: ParticlePool,
    seed: u64,
    fire_emitters: fires::FireEmitters,
    scratch: Vec<ParticleInstance>,
    alpha: Vec<ParticleVertex>,
    additive: Vec<ParticleVertex>,
    war_alpha: Vec<ParticleVertex>,
    war_add: Vec<ParticleVertex>,
    renderer: Option<engine::render::particles::ParticleRenderer>,
}

impl Default for ParticleFx {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleFx {
    /// Loads `data/particles.json` (medium budget until the graphics preset says otherwise).
    /// A broken file turns the effects off instead of stopping the game.
    pub fn new() -> Self {
        let config = match ParticleConfig::load() {
            Ok(c) => Some(c),
            Err(e) => {
                log::warn!("particles off: {e}");
                None
            }
        };
        let cap = config.as_ref().map_or(0, |c| c.budget_for("medium"));
        Self {
            config,
            pool: ParticlePool::new(cap),
            seed: 0x5EED_1985,
            fire_emitters: fires::FireEmitters::default(),
            scratch: Vec::new(),
            alpha: Vec::new(),
            additive: Vec::new(),
            war_alpha: Vec::new(),
            war_add: Vec::new(),
            renderer: None,
        }
    }

    /// Sets the budget for a graphics preset name (`low`, `medium`, `high`). Drops live particles.
    pub fn set_quality(&mut self, quality: &str) {
        if let Some(c) = self.config.as_ref() {
            let cap = c.budget_for(quality);
            if cap != self.pool.capacity() {
                self.pool = ParticlePool::new(cap);
            }
        }
    }

    /// Particles alive now (for stats and tests).
    pub fn live(&self) -> usize {
        self.pool.len()
    }

    fn preset(&self, name: &str) -> Option<PresetDef> {
        self.config.as_ref().and_then(|c| c.preset(name)).cloned()
    }

    fn next_seed(&mut self) -> u64 {
        self.seed = self.seed.wrapping_add(SEED_STEP);
        self.seed
    }

    fn burst(&mut self, name: &str, origin: Vec3, dir: Vec3) {
        if let Some(p) = self.preset(name) {
            let seed = self.next_seed();
            spawn_burst(&mut self.pool, &p, origin, dir, seed);
        }
    }

    /// One shot leaves the muzzle at `muzzle` along `dir`: a few sparks and a small smoke puff.
    pub fn on_shot(&mut self, muzzle: Vec3, dir: Vec3) {
        self.burst("muzzleSpark", muzzle, dir);
        self.burst("muzzleSmoke", muzzle, dir);
    }

    /// A shot hit the world at `point` on a surface facing `normal`: sparks, and dust that is
    /// ground-coloured on floors and grey on walls.
    pub fn on_impact(&mut self, point: Vec3, normal: Vec3) {
        let n = normal.normalize_or_zero();
        let n = if n == Vec3::ZERO { Vec3::Y } else { n };
        self.burst("impactSpark", point, n);
        let min_up = self.config.as_ref().map_or(1.0, |c| c.ground_normal_min_y);
        let dust = if n.y >= min_up { "impactDustGround" } else { "impactDustWall" };
        self.burst(dust, point, n);
    }

    /// Plays the named preset from data/particles.json at `origin`, pushed along `dir` (R87 limb puffs).
    pub fn on_puff(&mut self, name: &str, origin: Vec3, dir: Vec3) {
        self.burst(name, origin, dir);
    }

    /// Advances every particle by `dt` and feeds the campfire emitters. `fires` lists each
    /// campfire's flame base and whether it is lit.
    pub fn tick(&mut self, dt: f32, fires: impl IntoIterator<Item = (Vec3, bool)>) {
        self.pool.update(dt);
        let Some(flame) = self.preset("campfireFlame") else { return };
        let smoke = self.preset("campfireSmoke");
        let seed = self.next_seed();
        for (i, (base, lit)) in fires.into_iter().enumerate() {
            if !lit {
                continue;
            }
            let n_flame = self.fire_emitters.flame(i, flame.rate, dt);
            let s = seed.wrapping_add(i as u64 * 31);
            spawn_steady(&mut self.pool, &flame, base, Vec3::Y, n_flame, s);
            if let Some(sm) = smoke.as_ref() {
                let n_smoke = self.fire_emitters.smoke(i, sm.rate, dt);
                let base_up = base + Vec3::Y * SMOKE_START_M;
                spawn_steady(&mut self.pool, sm, base_up, Vec3::Y, n_smoke, s ^ 0xA5);
            }
        }
    }

    /// Scratch buffers for distant horizon war smoke (V3 W5-SMOKE), refilled per frame.
    pub(crate) fn war_buffers_mut(&mut self) -> (&mut Vec<ParticleVertex>, &mut Vec<ParticleVertex>) {
        (&mut self.war_alpha, &mut self.war_add)
    }

    /// Rebuilds the two draw lists (smoke and dust in `alpha`; sparks and fire in `additive`).
    pub(crate) fn fill_lists(&mut self) {
        self.pool.fill_instances(false, &mut self.scratch);
        to_vertices(&self.scratch, &mut self.alpha);
        self.alpha.extend_from_slice(&self.war_alpha);
        self.pool.fill_instances(true, &mut self.scratch);
        to_vertices(&self.scratch, &mut self.additive);
        self.additive.extend_from_slice(&self.war_add);
    }
}

fn to_vertices(src: &[ParticleInstance], out: &mut Vec<ParticleVertex>) {
    out.clear();
    out.extend(src.iter().map(|i| ParticleVertex {
        pos: i.pos.to_array(),
        size: i.size,
        color: i.color,
    }));
}
