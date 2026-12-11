//! The plague nests in the game (V10 W4 Z3): placed from the world seed, drawn as one prop,
//! shot and struck through `Prey`, defended by a zombie wave, and saved under `nests`.
//! The rules live in `game_zombie::nests`.

use glam::{Vec2, Vec3};
use game::guns_fire::GunTarget;
use game::melee::MeleeTarget;
use game::nests::{NestConfigData, NestReward, NestSpot, Nests};
use physics::PhysicsWorld;
use world::WorldGenerator;

use crate::props::{Placed, PropLibrary};
use crate::zombies::Zombies;

/// Nest target ids start here, above the zombies, animals, horses and raiders.
pub const FIRST_NEST_ID: u64 = 1 << 35;

/// One nest's place in the drawn world.
struct NestSite {
    position: Vec3,
    /// Ambient zombies spawned by this nest that are still alive.
    spawned: Vec<u64>,
}

/// The nest runtime: the pure nest state plus the world positions and spawn bookkeeping.
#[derive(Default)]
pub struct NestPlay {
    nests: Nests,
    cfg: Option<NestConfigData>,
    sites: Vec<NestSite>,
    built: bool,
    spawn_timer: f32,
    /// A save value read before the nests were built (applied after the build).
    pending_save: Option<serde_json::Value>,
}

impl NestPlay {
    /// Builds the nests from the world seed once. Does nothing after that.
    pub fn ensure_built(&mut self, world_gen: &WorldGenerator) {
        if self.built {
            return;
        }
        self.built = true;
        let cfg = match self.cfg.clone() {
            Some(cfg) => cfg,
            None => match NestConfigData::from_repo() {
                Ok(cfg) => {
                    self.cfg = Some(cfg.clone());
                    cfg
                }
                Err(e) => {
                    log::warn!("nests: {e}; no plague nests");
                    return;
                }
            },
        };
        let towns: Vec<game::nests::NestAnchor> = world_gen
            .towns()
            .iter()
            .map(|t| game::nests::NestAnchor {
                id: t.key.clone(),
                center: t.center,
                radius: t.radius,
            })
            .collect();
        let city = world_gen.city().map(|c| game::nests::NestAnchor {
            id: "city".to_string(),
            center: c.origin + Vec2::splat(c.size * 0.5),
            radius: c.size * 0.5,
        });
        let spots: Vec<NestSpot> = game::nests::place_nests(world_gen.seed(), &towns, city.as_ref(), &cfg);
        self.nests = Nests::new(&spots, &cfg);
        self.sites = spots
            .iter()
            .map(|s| {
                let p = free_spot(s.position, world_gen);
                NestSite {
                    position: Vec3::new(p.x, world_gen.height(p.x, p.y), p.y),
                    spawned: Vec::new(),
                }
            })
            .collect();
        if let Some(value) = self.pending_save.take() {
            self.nests.load_save(&value, &cfg);
        }
    }

    /// The save value stored under `nests`.
    pub fn to_save(&self) -> serde_json::Value {
        self.nests.to_save()
    }

    /// Plague nests destroyed so far, and all nests (V10 P3 endings).
    pub fn counts(&self) -> (u32, u32) {
        let total = self.sites.len();
        (total.saturating_sub(self.nests.alive()) as u32, total as u32)
    }

    /// Nests still standing in `town` (V10 N6 reclaim).
    pub fn alive_in_town(&self, town: &str) -> usize {
        self.nests.alive_in_town(town)
    }

    /// Restores the saved nest HP/dead/seen map.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        match &self.cfg {
            Some(cfg) => self.nests.load_save(value, cfg),
            None => self.pending_save = Some(value.clone()),
        }
    }

    /// The drawn nests this frame (destroyed ones are gone).
    pub fn placed(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) -> Vec<Placed> {
        let Some(cfg) = &self.cfg else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (nest, site) in self.nests.list.iter().zip(&self.sites) {
            if nest.destroyed {
                continue;
            }
            let Some(slot) = library.get(device, pack, &cfg.model, false) else {
                continue;
            };
            out.push(library.place(slot, site.position, yaw_for(&nest.id), 1.0));
        }
        out
    }

    /// Gun targets for every standing nest (body sphere, no headshots).
    pub fn gun_targets(&self) -> Vec<GunTarget> {
        let Some(cfg) = &self.cfg else {
            return Vec::new();
        };
        self.nests
            .list
            .iter()
            .enumerate()
            .zip(&self.sites)
            .filter(|((_, nest), _)| !nest.destroyed)
            .map(|((i, _), site)| GunTarget {
                id: FIRST_NEST_ID + i as u64,
                position: site.position,
                body_radius: cfg.body_radius_m,
                head_center: site.position + Vec3::Y * cfg.body_height_m,
                head_radius: 0.0,
                headshots: false,
            })
            .collect()
    }

    /// Melee targets for every standing nest.
    pub fn melee_targets(&self) -> Vec<MeleeTarget> {
        let Some(cfg) = &self.cfg else {
            return Vec::new();
        };
        self.nests
            .list
            .iter()
            .enumerate()
            .zip(&self.sites)
            .filter(|((_, nest), _)| !nest.destroyed)
            .map(|((i, _), site)| MeleeTarget {
                id: FIRST_NEST_ID + i as u64,
                position: site.position,
                radius: cfg.body_radius_m,
            })
            .collect()
    }

    /// One gun or melee hit on a nest target. Spawns the defense wave. True when it destroyed it.
    pub fn hit(&mut self, id: u64, amount: f32, zombies: &mut Zombies) -> bool {
        let Some(index) = id.checked_sub(FIRST_NEST_ID).map(|n| n as usize) else {
            return false;
        };
        let Some(cfg) = self.cfg.clone() else {
            return false;
        };
        let Some(hit) = self.nests.hit(index, amount, &cfg) else {
            return false;
        };
        if hit.wave > 0 {
            let at = self.sites.get(index).map_or(Vec3::ZERO, |s| s.position);
            for (i, off) in game::nests::wave_offsets(hit.wave, cfg.wave_radius_m).into_iter().enumerate() {
                let _ = zombies.spawn_kind(cfg.wave_kind(i as u32), at + Vec3::new(off.x, 0.0, off.y));
            }
        }
        hit.destroyed
    }

    /// Town threat added by the alive nests, once per day.
    pub fn daily_pressure(&mut self, day: u32) -> Vec<(String, f64)> {
        let Some(cfg) = self.cfg.clone() else {
            return Vec::new();
        };
        self.nests.daily_pressure(day, &cfg)
    }

    /// Nests that just came close enough to show on the map.
    pub fn mark_seen(&mut self, player: Vec3) -> Vec<(String, Vec2)> {
        let Some(cfg) = self.cfg.clone() else {
            return Vec::new();
        };
        self.nests.mark_seen(Vec2::new(player.x, player.z), &cfg)
    }

    /// Rewards of destroyed nests, each handed out once.
    pub fn take_rewards(&mut self) -> Vec<NestReward> {
        self.nests.take_rewards()
    }

    /// Town threat removed when a nest is destroyed.
    pub fn threat_relief(&self) -> f64 {
        self.cfg.as_ref().map_or(0.0, |c| c.threat_relief)
    }

    /// World position of a nest by id (for dropping its loot on the ground).
    pub fn site_position(&self, id: &str) -> Option<Vec3> {
        self.nests
            .list
            .iter()
            .position(|n| n.id == id)
            .and_then(|i| self.sites.get(i))
            .map(|s| s.position)
    }

    /// A few ambient zombies keep wandering in around nests near the player.
    pub fn spawn_ambient(&mut self, dt: f32, player: Vec3, z: &mut Zombies, physics: &PhysicsWorld) {
        let Some(cfg) = self.cfg.clone() else {
            return;
        };
        if cfg.spawn_every_s <= 0.0 {
            return;
        }
        self.spawn_timer += dt;
        if self.spawn_timer < cfg.spawn_every_s {
            return;
        }
        self.spawn_timer = 0.0;
        for (nest, site) in self.nests.list.iter().zip(self.sites.iter_mut()) {
            if nest.destroyed {
                continue;
            }
            site.spawned
                .retain(|id| z.list.iter().any(|q| q.id == *id && !q.health.is_dead()));
            if site.spawned.len() >= cfg.max_spawned as usize {
                continue;
            }
            if site.position.distance(player) > cfg.active_range_m {
                continue;
            }
            let angle = (nest.position.x * 0.37 + nest.position.y * 0.71).sin() * std::f32::consts::TAU;
            let off = Vec2::new(angle.cos(), angle.sin()) * cfg.spawn_radius_m;
            let (x, zz) = (site.position.x + off.x, site.position.z + off.y);
            let y = physics.ground_height(x, zz).unwrap_or(site.position.y);
            if let Some(id) = z.spawn_kind(&cfg.spawn_kind, Vec3::new(x, y, zz)) {
                site.spawned.push(id);
            }
        }
    }
}

/// The first spot near `p` that is not inside a building (town lot or POI).
fn free_spot(p: Vec2, world_gen: &WorldGenerator) -> Vec2 {
    if !world_gen.indoors(p.x, p.y) {
        return p;
    }
    for ring in 1..=6 {
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::TAU / 8.0;
            let q = p + Vec2::new(a.cos(), a.sin()) * (ring as f32 * 5.0);
            if !world_gen.indoors(q.x, q.y) {
                return q;
            }
        }
    }
    p
}

/// A stable turn for a nest's model from its id.
fn yaw_for(id: &str) -> f32 {
    let h = id.bytes().fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    (h % 360) as f32 * std::f32::consts::PI / 180.0
}
