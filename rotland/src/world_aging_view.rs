//! World aging wiring (V10 W6): holds the aging config and the highest day seen, ticks it once
//! per game day (toast + journal line), and answers lamp / vine / fresh-food questions for the
//! draw and loot side. The rules live in `game_camp::world_aging`.

use game::world_aging::{
    fresh_food_chance, journal_line, lamp_is_dead, vine_strips, VineStrip, WallSpot, WorldAgingConfig, WorldAgingSave,
};
use glam::{IVec2, Vec2, Vec3};
use world::{PoiPlacer, WorldGenerator};

use crate::props::{Placed, PropLibrary};

/// Wall spots are gathered this far around the player, metres.
const VINE_DRAW_RADIUS_M: f32 = 64.0; // new: DECISIONS 2026-12-11 (near-house range; the POI scan stays 3x3 chunks)
/// The wall list is rebuilt after the player walks this far, metres.
const WALL_CACHE_STEP_M: f32 = 24.0; // new: DECISIONS 2026-12-11 (vines need not pop every metre; keeps the scan rare)
/// The vine sheet model, and its height at scale 1 (tools/blender/overgrowth/vines.py).
const VINE_MODEL: &str = "vine_wall_s";
const VINE_MODEL_HEIGHT_M: f32 = 4.0;

/// Runtime state kept on `PlaySide` (`world_aging`).
#[derive(Debug, Default)]
pub struct WorldAgingState {
    cfg: Option<WorldAgingConfig>,
    save: WorldAgingSave,
    last_day: i32,
    /// Walls near the player for the vine draw, rebuilt when the player moves far enough.
    wall_cache: Vec<WallSpot>,
    wall_centre: Vec2,
    wall_day: i32,
}

impl WorldAgingState {
    /// Loads `data/world_aging.json`; a broken file turns the aging off (no crash).
    pub fn new() -> Self {
        let cfg = WorldAgingConfig::from_repo().map_err(|e| log::warn!("data/world_aging.json: {e}")).ok();
        Self { cfg, ..Self::default() }
    }

    /// Restores the highest day seen (old saves have no key: day 0).
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        if let Ok(save) = serde_json::from_value::<WorldAgingSave>(value.clone()) {
            self.last_day = save.highest_day;
            self.save = save;
        }
    }

    /// The save block stored under `world_aging`.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(&self.save).unwrap_or(serde_json::Value::Null)
    }

    /// Once per frame with the game day. Returns the "World age" line on the first frame of a new day.
    pub fn tick(&mut self, day: i32) -> Option<String> {
        if self.cfg.is_none() || day <= self.last_day {
            return None;
        }
        self.last_day = day;
        self.save.observe(day);
        Some(journal_line(day))
    }

    /// The day the world is at (never lower than the last day seen).
    pub fn day(&self) -> i32 {
        self.last_day.max(1)
    }

    /// True when the street or house lamp at `pos` is dead for good on the current day.
    pub fn lamp_dead(&self, pos: [f32; 3]) -> bool {
        self.cfg.as_ref().is_some_and(|cfg| lamp_is_dead(cfg, pos[0], pos[2], self.day()))
    }

    /// Vine strips to draw on the current day for the given wall spots.
    pub fn vines(&self, walls: &[WallSpot]) -> Vec<VineStrip> {
        self.cfg.as_ref().map(|cfg| vine_strips(cfg, self.day(), walls)).unwrap_or_default()
    }

    /// The vine props to draw near `near` on the current day. The wall list is cached, so most
    /// frames only hash the walls they already know.
    pub fn vine_props(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        world_gen: &WorldGenerator,
        near: Vec3,
    ) -> Vec<Placed> {
        if self.cfg.is_none() {
            return Vec::new();
        }
        let day = self.day();
        let p2 = Vec2::new(near.x, near.z);
        if self.wall_day != day || self.wall_centre.distance(p2) > WALL_CACHE_STEP_M {
            self.wall_cache = wall_spots(world_gen, p2, VINE_DRAW_RADIUS_M);
            self.wall_centre = p2;
            self.wall_day = day;
        }
        let strips = self.vines(&self.wall_cache);
        let Some(slot) = library.get(device, pack, VINE_MODEL, false) else {
            return Vec::new();
        };
        strips
            .into_iter()
            .map(|s| {
                let scale = s.height_m / VINE_MODEL_HEIGHT_M;
                library.place(slot, Vec3::from(s.pos), s.yaw, scale)
            })
            .collect()
    }

    /// Chance that loot keeps fresh food, given its base chance.
    pub fn fresh_food(&self, base: f32) -> f32 {
        self.cfg.as_ref().map_or(base, |cfg| fresh_food_chance(cfg, base, self.day()))
    }
}

/// Wall spots of the houses and ruins near `near`: town building lots and POI buildings within
/// `radius`. Y is the ground (or the POI floor) at the spot.
pub fn wall_spots(world_gen: &WorldGenerator, near: Vec2, radius: f32) -> Vec<WallSpot> {
    let mut out = Vec::new();
    for town in world_gen.towns() {
        if town.center.distance(near) > radius + town.radius {
            continue;
        }
        for lot in &town.lots {
            if lot.building == world::towns::BOARDWALK_MODEL {
                continue;
            }
            out.push(WallSpot {
                pos: [lot.pos.x, world_gen.height(lot.pos.x, lot.pos.y), lot.pos.y],
                yaw: lot.yaw,
            });
        }
    }
    let chunk = WorldGenerator::CHUNK_SIZE;
    let centre = IVec2::new((near.x / chunk).floor() as i32, (near.y / chunk).floor() as i32);
    let reach = (radius / chunk).ceil() as i32;
    for dz in -reach..=reach {
        for dx in -reach..=reach {
            for poi in PoiPlacer::place(world_gen, world_gen.poi_config(), centre + IVec2::new(dx, dz)) {
                let p = Vec2::new(poi.position.x, poi.position.z);
                if p.distance(near) <= radius {
                    out.push(WallSpot { pos: [poi.position.x, poi.position.y, poi.position.z], yaw: poi.yaw });
                }
            }
        }
    }
    out
}
