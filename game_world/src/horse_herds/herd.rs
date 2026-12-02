//! Herd synchronization, throttling, noise/sprint scare checks, and wild hits.

use std::collections::{HashMap, HashSet};

use game_core::damage::DamageInfo;
use game_core::health::Health;
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};
use world::HerdSpot;

use super::ai::{AiTickInput, WildHorseAI, WildHorseState, spook_herd_horses};
use super::solids::solid_step;
use super::motion::{
    MoveStep, ThreatQuery, detect_herd_threat, flat, min_herd_dist_sq, step_move_avoiding_blocked,
    turn_towards,
};
use super::separation::cancel_crowding_moves;
use super::{HerdStepConfig, WildHorse};

// new: DECISIONS 2026-12-01 (default first horse runtime entity ID, distinct from animals/zombies)
const DEFAULT_FIRST_HORSE_ID: u64 = 1 << 33;

/// Manages active wild horse herds spawned from deterministic `HerdSpot`s.
#[derive(Clone, Debug)]
pub struct HorseHerds {
    pub config: HerdStepConfig,
    horses: Vec<WildHorse>,
    throttle_accums: HashMap<u64, f32>,
    killed_wild_ids: HashSet<u64>,
    next_id: u64,
}

impl Default for HorseHerds {
    fn default() -> Self {
        Self::new(HerdStepConfig::default())
    }
}

impl HorseHerds {
    pub fn new(config: HerdStepConfig) -> Self {
        Self {
            config,
            horses: Vec::new(),
            throttle_accums: HashMap::new(),
            killed_wild_ids: HashSet::new(),
            next_id: DEFAULT_FIRST_HORSE_ID,
        }
    }

    pub fn set_first_id(&mut self, id: u64) {
        self.next_id = id;
    }

    /// Synchronizes active herds against nearby `HerdSpot`s and `player_pos`.
    /// Keeps any herd whose spot is listed OR that has a horse within `activeRadiusM + despawnPadM`.
    pub fn sync_spots(&mut self, spots: &[HerdSpot], skip: &HashSet<u64>, player_pos: Vec3) {
        let keep_r = self.config.active_radius_m + self.config.despawn_pad_m;
        let keep_r_sq = keep_r * keep_r;
        let mut kept_herds: HashSet<u64> = spots.iter().map(|s| s.herd_uid).collect();
        for h in &self.horses {
            if flat(h.position - player_pos).length_squared() <= keep_r_sq {
                kept_herds.insert(h.herd_uid);
            }
        }

        self.horses
            .retain(|h| kept_herds.contains(&h.herd_uid) && !skip.contains(&h.wild_uid));
        self.throttle_accums
            .retain(|herd_uid, _| kept_herds.contains(herd_uid));

        let existing_herds: HashSet<u64> = self.horses.iter().map(|h| h.herd_uid).collect();
        for spot in spots {
            if existing_herds.contains(&spot.herd_uid) {
                continue;
            }
            for &(wild_uid, offset, coat_idx) in &spot.member_offsets {
                if skip.contains(&wild_uid) || self.killed_wild_ids.contains(&wild_uid) {
                    continue;
                }
                let id = self.next_id;
                self.next_id += 1;
                let pos = spot.center + offset;
                let yaw = ((wild_uid % 360) as f32).to_radians();
                self.horses.push(WildHorse {
                    id,
                    wild_uid,
                    herd_uid: spot.herd_uid,
                    coat_idx,
                    position: pos,
                    yaw,
                    health: Health::new(self.config.max_health),
                    clip: "graze".to_string(),
                    state: WildHorseState::Graze,
                    speed: 0.0,
                    home: spot.center,
                    calm_hold: false,
                    solid_stuck_sec: 0.0,
                    ai: WildHorseAI::new(wild_uid, &self.config),
                });
            }
        }
    }

    /// Steps all active herds within `activeRadiusM + despawnPadM`, returning `herd_uid`s scared in this call.
    /// Horses are stopped by the solids of `physics` (trees, rocks, fences, cars), walked with `body`.
    #[allow(clippy::too_many_arguments)]
    pub fn step_herds(
        &mut self,
        dt: f32,
        player_pos: Vec3,
        player_crouch: bool,
        player_sprint: bool,
        player_speed: f32,
        noises: &[(Vec3, f32)],
        ground: &dyn Fn(f32, f32) -> f32,
        blocked: &dyn Fn(f32, f32) -> bool,
        physics: &PhysicsWorld,
        body: &CharacterMover,
    ) -> Vec<u64> {
        let herd_uids = self.active_herd_uids();
        let mut scared_herds = Vec::new();
        let keep_r = self.config.active_radius_m + self.config.despawn_pad_m;
        let keep_sq = keep_r * keep_r;
        let throttle_sq = self.config.throttle_radius_m * self.config.throttle_radius_m;

        for herd_uid in herd_uids {
            let Some(min_dist_sq) = min_herd_dist_sq(&self.horses, herd_uid, player_pos) else {
                continue;
            };
            if min_dist_sq > keep_sq {
                continue;
            }

            let query = ThreatQuery {
                player_pos,
                player_crouch,
                player_sprint,
                player_speed,
                noises,
            };
            if let Some(threat) = detect_herd_threat(&self.horses, herd_uid, &query, &self.config) {
                self.spook_herd(herd_uid, threat);
                scared_herds.push(herd_uid);
            }

            let any_alert_or_flee = self.horses.iter().any(|h| {
                h.herd_uid == herd_uid
                    && !h.is_dead()
                    && (matches!(h.state, WildHorseState::Rear | WildHorseState::Flee) || h.ai.hurt_timer > 0.0)
            });
            let step_dt = if min_dist_sq <= throttle_sq || any_alert_or_flee {
                self.throttle_accums.remove(&herd_uid);
                dt
            } else {
                let acc = self.throttle_accums.entry(herd_uid).or_insert(0.0);
                *acc += dt;
                if *acc < self.config.throttle_step_sec {
                    continue;
                }
                std::mem::take(acc)
            };

            self.step_one_herd(herd_uid, step_dt, ground, blocked, physics, body);
        }

        self.horses.retain(|h| !(h.is_dead() && h.ai.body_left <= 0.0));
        scared_herds
    }

    fn active_herd_uids(&self) -> Vec<u64> {
        let mut seen = HashSet::new();
        self.horses
            .iter()
            .filter_map(|h| seen.insert(h.herd_uid).then_some(h.herd_uid))
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn step_one_herd(
        &mut self,
        herd_uid: u64,
        step_dt: f32,
        ground: &dyn Fn(f32, f32) -> f32,
        blocked: &dyn Fn(f32, f32) -> bool,
        physics: &PhysicsWorld,
        body: &CharacterMover,
    ) {
        let max_turn_rad = self.config.turn_rate_deg_per_sec.to_radians() * step_dt;
        let starts: Vec<(usize, Vec3)> = self
            .horses
            .iter()
            .enumerate()
            .filter(|(_, h)| h.herd_uid == herd_uid && !h.is_dead())
            .map(|(idx, h)| (idx, h.position))
            .collect();
        let cfg = &self.config;
        for h in self.horses.iter_mut().filter(|h| h.herd_uid == herd_uid) {
            let intent = h.ai.step(
                &mut h.state,
                &mut h.home,
                AiTickInput { pos: h.position, calm_hold: h.calm_hold, dt: step_dt },
                cfg,
            );
            if let Some((target, speed)) = intent.target {
                let (new_pos, new_yaw, actual_speed, moved, boxed_in) = step_move_avoiding_blocked(
                    MoveStep {
                        pos: h.position,
                        yaw: h.yaw,
                        target,
                        speed,
                        steer_sign: h.ai.steer_sign,
                        max_turn_rad,
                        dt: step_dt,
                    },
                    ground,
                    blocked,
                );
                let (solid_pos, solid_yaw, stuck) =
                    solid_step(h, new_pos, new_yaw, moved, step_dt, ground, blocked, physics, body, &cfg.solids);
                h.position = solid_pos;
                h.yaw = solid_yaw;
                h.speed = actual_speed;
                let boxed_in = boxed_in || stuck;
                let moved = moved && !stuck;
                if moved {
                    h.clip = intent.clip.to_string();
                } else if boxed_in && h.state == WildHorseState::Wander {
                    h.state = WildHorseState::Graze;
                    h.ai.has_wander = false;
                    h.clip = "graze".to_string();
                } else if boxed_in {
                    h.clip = if h.ai.hurt_timer > 0.0 { "hurt" } else { "idle" }.to_string();
                } else {
                    h.clip = intent.clip.to_string();
                }
            } else {
                if let Some(wy) = intent.wanted_yaw {
                    h.yaw = turn_towards(h.yaw, wy, max_turn_rad);
                }
                h.speed = 0.0;
                h.clip = intent.clip.to_string();
            }
        }
        cancel_crowding_moves(&mut self.horses, &starts, self.config.min_spacing_m);
    }

    pub fn set_calm_hold(&mut self, id: u64, hold: bool) {
        if let Some(h) = self.horses.iter_mut().find(|h| h.id == id && !h.is_dead()) {
            h.calm_hold = hold;
            if hold && h.state == WildHorseState::Wander {
                h.state = WildHorseState::Calm;
                h.speed = 0.0;
                h.clip = "idle".to_string();
            }
        }
    }

    pub fn spook_herd(&mut self, herd_uid: u64, from: Vec3) {
        spook_herd_horses(&mut self.horses, herd_uid, from, &self.config);
    }

    pub fn take(&mut self, id: u64) -> Option<WildHorse> {
        let idx = self.horses.iter().position(|h| h.id == id)?;
        Some(self.horses.remove(idx))
    }

    /// Applies damage to a wild horse, spooking its herd (`hurt` clip) and setting `Dead` (`die` clip) at 0 HP.
    pub fn hit_wild(&mut self, id: u64, damage: f32, from: Vec3) -> bool {
        let Some(idx) = self.horses.iter().position(|h| h.id == id && !h.is_dead()) else {
            return false;
        };
        let herd_uid = self.horses[idx].herd_uid;
        let wild_uid = self.horses[idx].wild_uid;
        let res = self.horses[idx].health.take_damage(DamageInfo::new(damage));
        if res.died_now {
            let h = &mut self.horses[idx];
            h.state = WildHorseState::Dead;
            h.clip = "die".to_string();
            h.speed = 0.0;
            h.calm_hold = false;
            h.ai.body_left = self.config.body_seconds;
            self.killed_wild_ids.insert(wild_uid);
            self.spook_herd(herd_uid, from);
            return true;
        }
        if res.dealt > 0.0 {
            let h = &mut self.horses[idx];
            h.ai.hurt_timer = self.config.hurt_seconds;
            h.clip = "hurt".to_string();
            self.spook_herd(herd_uid, from);
        }
        false
    }

    pub fn horses(&self) -> impl Iterator<Item = &WildHorse> {
        self.horses.iter()
    }
}
