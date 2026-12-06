//! Manager for R80 wandering mega-herds: placement, coarse far stepping, noise lure,
//! hysteresis spawn-in / merge-back, camp safe-zone guard, HUD warnings, and save/load.

use glam::{Vec2, Vec3};

use crate::influence::Grid;

use super::config::MegaHerdConfig;
use super::route::RouteGraph;
use super::state::{
    MEGA_HERD_SAVE_VERSION, MegaHerd, MegaHerdRecord, MegaHerdSaveState, dir_from_yaw, yaw_from_dir,
};

mod goals;
mod noise;
mod rng;
mod save;
mod spawn;
mod step;

use goals::advance_towards;
use rng::xorshift_unit;
/// Default golden angle in radians for compact herd formation offsets.
const FORMATION_ANGLE: f32 = 2.399_963; // new: DECISIONS 2026-12-06 (golden angle formation scatter)
const RNG_SEED_SALT: u64 = 0x4D45_4741_5238_3001; // new: DECISIONS 2026-12-06 (mega-herd RNG salt)

/// Spawn order emitted when a mega-herd activates or refills from virtual reserve.
#[derive(Clone, Debug, PartialEq)]
pub struct MegaHerdSpawn {
    pub herd_id: u32,
    pub positions: Vec<Vec3>,
    pub kinds: Vec<String>,
    pub target: Vec3,
    pub speed: f32,
}

/// Orders emitted each tick for `rotland/` to materialize or merge back real zombies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MegaHerdOrders {
    pub spawns: Vec<MegaHerdSpawn>,
    pub despawn_herds: Vec<u32>,
}

/// Warning snapshot for a nearby living mega-herd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MegaHerdWarning {
    pub herd_id: u32,
    pub position: Vec2,
    pub size: u32,
}

/// Coordinates all wandering mega-herds in a world.
#[derive(Clone, Debug)]
pub struct MegaHerdManager {
    cfg: MegaHerdConfig,
    graph: RouteGraph,
    herds: Vec<MegaHerd>,
    camp_center: Option<Vec2>,
    camp_excl_radius_m: f32,
    rng_state: u64,
    far_accum: f32,
}

impl MegaHerdManager {
    /// Deterministically initializes `cfg.herd_count` wandering mega-herds along `graph`.
    pub fn new(
        cfg: MegaHerdConfig,
        graph: RouteGraph,
        seed: u64,
        player_start: Vec2,
        camp_center: Option<Vec2>,
        safe_zone_half: f32,
    ) -> Self {
        let camp_excl_radius_m = cfg
            .min_dist_from_camp_m
            .max(safe_zone_half + cfg.camp_safe_padding_m);
        let rng_state = (seed ^ RNG_SEED_SALT) | 1;
        let mut mgr = Self {
            cfg,
            graph,
            herds: Vec::new(),
            camp_center,
            camp_excl_radius_m,
            rng_state,
            far_accum: 0.0,
        };
        mgr.populate_initial(player_start);
        mgr
    }

    pub fn config(&self) -> &MegaHerdConfig {
        &self.cfg
    }

    pub fn graph(&self) -> &RouteGraph {
        &self.graph
    }

    pub fn herds(&self) -> &[MegaHerd] {
        &self.herds
    }

    pub fn herds_mut(&mut self) -> &mut [MegaHerd] {
        &mut self.herds
    }

    pub fn camp_exclusion_radius(&self) -> f32 {
        self.camp_excl_radius_m
    }
}
