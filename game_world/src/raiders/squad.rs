//! The raider squad: spawning groups at road checkpoints and roaming bands,
//! stepping every raider, and collecting loot and kills. Max `maxActive` alive.

use std::collections::HashMap;
use std::f32::consts::TAU;

use glam::Vec3;
use world::Road;

use super::ai::{AiInput, RaiderShot, step_ai};
use super::config::RaiderConfig;
use super::loot::roll_loot;
use super::placement::{checkpoint_spots, roam_spot};
use super::rng::RaiderRng;
use super::state::{FIRST_RAIDER_ID, Raider, RaiderState, RaiderTarget};
use crate::guns_fire::GunTarget;
use crate::melee::MeleeTarget;

/// The world a raider tick reads.
pub struct RaiderWorld<'a> {
    pub player: Vec3,
    pub player_alive: bool,
    /// 0..1 stealth visibility of the player this frame.
    pub player_visibility: f32,
    pub zombies: &'a [(u64, Vec3, bool)],
    pub ground: &'a dyn Fn(f32, f32) -> Option<f32>,
    pub los: &'a dyn Fn(Vec3, Vec3) -> bool,
    /// Points near a raider where the given threat cannot see them.
    pub cover: &'a dyn Fn(Vec3, Vec3) -> Vec<Vec3>,
}

/// What happened to the raiders this tick.
#[derive(Default)]
pub struct RaiderFrame {
    pub shots: Vec<RaiderShot>,
}

/// A raider death: where, what dropped and whether the player did it.
#[derive(Clone, Debug, PartialEq)]
pub struct RaiderDeath {
    pub id: u64,
    pub group: u64,
    pub position: Vec3,
    pub killed_by_player: bool,
    pub loot: Vec<(String, u32)>,
}

/// All raiders of this world and the timers that spawn them.
pub struct Raiders {
    cfg: RaiderConfig,
    seed: u64,
    rng: RaiderRng,
    list: Vec<Raider>,
    next_id: u64,
    next_group: u64,
    roam_timer: f32,
    /// Group id -> seconds until that spot may spawn again.
    group_cooldowns: HashMap<u64, f32>,
    /// Deaths waiting for the game to drop loot and change reputation.
    pending_deaths: Vec<RaiderDeath>,
}

impl Raiders {
    /// A squad for `seed` with the given numbers.
    pub fn new(cfg: RaiderConfig, seed: u64) -> Self {
        let roam_timer = cfg.roam_interval_s;
        Self {
            cfg,
            seed,
            rng: RaiderRng::new(seed ^ 0xBA1D_E220_0000_0001),
            list: Vec::new(),
            next_id: FIRST_RAIDER_ID,
            next_group: 0,
            roam_timer,
            group_cooldowns: HashMap::new(),
            pending_deaths: Vec::new(),
        }
    }

    /// Loads `data/raiders.json` and makes a squad for `seed`.
    pub fn from_repo(seed: u64) -> Result<Self, String> {
        Ok(Self::new(RaiderConfig::from_repo()?, seed))
    }

    pub fn config(&self) -> &RaiderConfig {
        &self.cfg
    }

    /// Every raider, living or a body.
    pub fn raiders(&self) -> &[Raider] {
        &self.list
    }

    /// Living raiders.
    pub fn active_count(&self) -> usize {
        self.list.iter().filter(|r| !r.is_dead()).count()
    }

    /// Deaths since the last call, for loot drops and reputation.
    pub fn take_deaths(&mut self) -> Vec<RaiderDeath> {
        std::mem::take(&mut self.pending_deaths)
    }

    /// Spawns checkpoint groups near the player and forgets raiders left far behind.
    /// `no_spawn` keeps groups out of places like the camp safe zone.
    pub fn sync(
        &mut self,
        player: Vec3,
        roads: &[Road],
        ground: &dyn Fn(f32, f32) -> Option<f32>,
        no_spawn: &dyn Fn(Vec3) -> bool,
    ) {
        self.list
            .retain(|r| flat_distance(r.position, player) <= self.cfg.despawn_radius_m);
        let spots = checkpoint_spots(roads, self.seed, player, &self.cfg, ground);
        for spot in spots {
            if self.active_count() >= self.cfg.max_active {
                break;
            }
            if no_spawn(spot.position) {
                continue;
            }
            if self
                .list
                .iter()
                .any(|r| !r.is_dead() && r.group == spot.key)
            {
                continue;
            }
            if self
                .group_cooldowns
                .get(&spot.key)
                .is_some_and(|left| *left > 0.0)
            {
                continue;
            }
            self.spawn_group_at(spot.position, spot.key, spot.yaw, ground);
        }
    }

    /// Steps every raider and returns this tick's shots. Kills wait in `take_deaths`.
    pub fn tick(&mut self, dt: f32, world: &RaiderWorld) -> RaiderFrame {
        let mut frame = RaiderFrame::default();
        for left in self.group_cooldowns.values_mut() {
            *left -= dt;
        }
        self.maybe_spawn_roaming(dt, world);

        let Raiders {
            cfg,
            rng,
            list,
            pending_deaths,
            group_cooldowns,
            ..
        } = self;
        for r in list.iter_mut() {
            let threat = match r.target {
                Some(RaiderTarget::Player) => Some(world.player),
                Some(RaiderTarget::Zombie(id)) => {
                    world.zombies.iter().find(|z| z.0 == id).map(|z| z.1)
                }
                None => None,
            };
            let covers = if r.state == RaiderState::Combat
                && r.health_fraction() < cfg.cover_below_health_frac
            {
                threat
                    .map(|t| (world.cover)(r.position, t))
                    .unwrap_or_default()
            } else {
                Vec::new()
            };
            let out = {
                let mut input = AiInput {
                    player: world.player,
                    player_alive: world.player_alive,
                    player_visibility: world.player_visibility,
                    zombies: world.zombies,
                    cover_points: &covers,
                    los: world.los,
                    ground: world.ground,
                    cfg: &*cfg,
                    rng: &mut *rng,
                };
                step_ai(r, dt, &mut input)
            };
            if out.bite_damage > 0.0 {
                r.health = (r.health - out.bite_damage).max(0.0);
            }
            if let Some(shot) = out.shot {
                frame.shots.push(shot);
            }
            if r.health <= 0.0 && !r.is_dead() {
                r.state = RaiderState::Dead;
                r.death_timer = 0.0;
                let loot = roll_loot(&*cfg, &mut *rng);
                pending_deaths.push(RaiderDeath {
                    id: r.id,
                    group: r.group,
                    position: r.position,
                    killed_by_player: false,
                    loot,
                });
                group_cooldowns.insert(r.group, cfg.respawn_seconds);
            }
        }
        list.retain(|r| !(r.is_dead() && r.death_timer >= cfg.body_seconds));
        frame
    }

    /// A hit from the player (gun, bow or melee). Returns true when it killed.
    /// The death is queued for `take_deaths`.
    pub fn hit(&mut self, id: u64, damage: f32, _knockback: Vec3) -> bool {
        let Raiders {
            cfg,
            rng,
            list,
            pending_deaths,
            group_cooldowns,
            ..
        } = self;
        let Some(r) = list.iter_mut().find(|r| r.id == id && !r.is_dead()) else {
            return false;
        };
        r.health = (r.health - damage).max(0.0);
        r.target = Some(RaiderTarget::Player);
        r.lost_timer = 0.0;
        if r.state == RaiderState::Patrol || r.state == RaiderState::Alert {
            r.state = RaiderState::Alert;
            r.state_timer = cfg.alert_seconds;
        }
        if r.health > 0.0 {
            return false;
        }
        r.state = RaiderState::Dead;
        r.death_timer = 0.0;
        let (group, position) = (r.group, r.position);
        pending_deaths.push(RaiderDeath {
            id,
            group,
            position,
            killed_by_player: true,
            loot: roll_loot(&*cfg, &mut *rng),
        });
        group_cooldowns.insert(group, cfg.respawn_seconds);
        true
    }

    /// Living raiders as gun targets.
    pub fn gun_targets(&self) -> Vec<GunTarget> {
        self.list
            .iter()
            .filter(|r| !r.is_dead())
            .map(|r| GunTarget {
                id: r.id,
                position: r.position,
                body_radius: self.cfg.body_radius,
                head_center: r.position + Vec3::Y * self.cfg.head_height_m,
                head_radius: self.cfg.head_radius_m,
                headshots: true,
            })
            .collect()
    }

    /// Living raiders as melee targets.
    pub fn melee_targets(&self) -> Vec<MeleeTarget> {
        self.list
            .iter()
            .filter(|r| !r.is_dead())
            .map(|r| MeleeTarget {
                id: r.id,
                position: r.position,
                radius: self.cfg.body_radius,
            })
            .collect()
    }

    /// Random roaming band around the player when the timer and roll allow it.
    fn maybe_spawn_roaming(&mut self, dt: f32, world: &RaiderWorld) {
        self.roam_timer -= dt;
        if self.roam_timer > 0.0 {
            return;
        }
        self.roam_timer = self.cfg.roam_interval_s * self.rng.range_f32(0.75, 1.4);
        if self.active_count() >= self.cfg.max_active || !self.rng.chance(self.cfg.roam_chance) {
            return;
        }
        if let Some(at) = roam_spot(world.player, &mut self.rng, &self.cfg, world.ground) {
            let key = (1u64 << 63) | self.next_group;
            self.next_group += 1;
            self.spawn_group_at(at, key, 0.0, world.ground);
        }
    }

    /// Adds one group at `at`, up to the active cap. `group_key` is stable per spot.
    fn spawn_group_at(
        &mut self,
        at: Vec3,
        group_key: u64,
        yaw: f32,
        ground: &dyn Fn(f32, f32) -> Option<f32>,
    ) {
        let room = self.cfg.max_active.saturating_sub(self.active_count());
        if room < self.cfg.group_min {
            return;
        }
        let mut rng = RaiderRng::new(self.seed ^ group_key.rotate_left(17) ^ 0xA5A5_5A5A);
        let want = rng
            .range_usize(self.cfg.group_min, self.cfg.group_max + 1)
            .min(room);
        for _ in 0..want {
            let angle = rng.range_f32(0.0, TAU);
            let dist = rng.range_f32(0.0, self.cfg.group_spread_m);
            let x = at.x + angle.cos() * dist;
            let z = at.z + angle.sin() * dist;
            let y = ground(x, z).unwrap_or(at.y);
            let mut raider =
                Raider::new(self.next_id, group_key, Vec3::new(x, y, z), self.cfg.health);
            raider.yaw = yaw;
            self.list.push(raider);
            self.next_id += 1;
        }
        self.group_cooldowns
            .insert(group_key, self.cfg.respawn_seconds);
    }

    /// Spawns an ambush group at `at` (a roadside event). Returns how many appeared.
    pub fn spawn_ambush(
        &mut self,
        at: Vec3,
        want: usize,
        ground: &dyn Fn(f32, f32) -> Option<f32>,
    ) -> usize {
        let room = self.cfg.max_active.saturating_sub(self.active_count());
        if room == 0 {
            return 0;
        }
        let key = (1u64 << 62) | self.next_group;
        self.next_group += 1;
        let mut rng = RaiderRng::new(self.seed ^ key.rotate_left(17) ^ 0xA5A5_5A5A);
        let count = want.clamp(1, room);
        for _ in 0..count {
            let angle = rng.range_f32(0.0, TAU);
            let dist = rng.range_f32(0.0, self.cfg.group_spread_m);
            let x = at.x + angle.cos() * dist;
            let z = at.z + angle.sin() * dist;
            let y = ground(x, z).unwrap_or(at.y);
            self.list.push(Raider::new(
                self.next_id,
                key,
                Vec3::new(x, y, z),
                self.cfg.health,
            ));
            self.next_id += 1;
        }
        self.group_cooldowns
            .insert(key, self.cfg.respawn_seconds);
        count
    }
}

/// Flat distance between two points.
fn flat_distance(a: Vec3, b: Vec3) -> f32 {
    let (dx, dz) = (a.x - b.x, a.z - b.z);
    (dx * dx + dz * dz).sqrt()
}
