//! Herd synchronization, throttling, noise/sprint scare checks, and wild hits.

use std::collections::{HashMap, HashSet};

use game_core::damage::DamageInfo;
use game_core::health::Health;
use glam::Vec3;
use world::HerdSpot;

use super::HerdStepConfig;
use super::ai::{AiTickInput, WildHorseAI, WildHorseState};
use super::motion::{MoveStep, face_direction, flat, step_move_avoiding_blocked};

// new: DECISIONS 2026-12-01 (default first horse runtime entity ID, distinct from animals/zombies)
const DEFAULT_FIRST_HORSE_ID: u64 = 1 << 33;

/// One live (or freshly dead) wild horse in an active herd.
#[derive(Clone, Debug)]
pub struct WildHorse {
    pub id: u64,
    pub wild_uid: u64,
    pub herd_uid: u64,
    pub coat_idx: u8,
    pub position: Vec3,
    pub yaw: f32,
    pub health: Health,
    pub clip: String,
    pub state: WildHorseState,
    pub speed: f32,
    pub home: Vec3,
    pub calm_hold: bool,
    pub(super) ai: WildHorseAI,
}

impl WildHorse {
    pub fn is_dead(&self) -> bool {
        self.state == WildHorseState::Dead || self.health.is_dead()
    }
}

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

    /// Synchronizes active herds against nearby `HerdSpot`s, skipping tamed (`skip`) and killed wild IDs.
    pub fn sync_spots(&mut self, spots: &[HerdSpot], skip: &HashSet<u64>) {
        let active_herds: HashSet<u64> = spots.iter().map(|s| s.herd_uid).collect();
        self.horses
            .retain(|h| active_herds.contains(&h.herd_uid) && !skip.contains(&h.wild_uid));
        self.throttle_accums
            .retain(|herd_uid, _| active_herds.contains(herd_uid));

        let existing_uids: HashSet<u64> = self.horses.iter().map(|h| h.wild_uid).collect();
        for spot in spots {
            for &(wild_uid, offset, coat_idx) in &spot.member_offsets {
                if skip.contains(&wild_uid)
                    || self.killed_wild_ids.contains(&wild_uid)
                    || existing_uids.contains(&wild_uid)
                {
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
                    ai: WildHorseAI::new(wild_uid, &self.config),
                });
            }
        }
    }

    /// Steps all active herds within `active_radius_m`, returning `herd_uid`s scared in this call.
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
    ) -> Vec<u64> {
        let herd_uids: Vec<u64> = {
            let mut seen = HashSet::new();
            self.horses
                .iter()
                .filter_map(|h| seen.insert(h.herd_uid).then_some(h.herd_uid))
                .collect()
        };

        let mut scared_herds = Vec::new();
        let active_sq = self.config.active_radius_m * self.config.active_radius_m;
        let throttle_sq = self.config.throttle_radius_m * self.config.throttle_radius_m;
        let sprint_sq = self.config.scare_sprint_range_m * self.config.scare_sprint_range_m;
        let player_running =
            !player_crouch && player_sprint && player_speed > self.config.sprint_threshold_mps;

        for herd_uid in herd_uids {
            let Some(min_dist_sq) = self
                .horses
                .iter()
                .filter(|h| h.herd_uid == herd_uid)
                .map(|h| flat(h.position - player_pos).length_squared())
                .min_by(f32::total_cmp)
            else {
                continue;
            };
            if min_dist_sq > active_sq {
                continue;
            }

            // Check running player and one-frame noises EVERY frame for every active herd (even when throttled).
            let mut threat: Option<Vec3> = None;
            if player_running
                && self
                    .horses
                    .iter()
                    .any(|h| h.herd_uid == herd_uid && !h.is_dead() && flat(h.position - player_pos).length_squared() <= sprint_sq)
            {
                threat = Some(player_pos);
            }
            if threat.is_none() {
                'noise_loop: for &(npos, radius) in noises {
                    if radius < self.config.loud_noise_min_radius_m {
                        continue;
                    }
                    let r_sq = radius * radius;
                    for h in self.horses.iter().filter(|h| h.herd_uid == herd_uid && !h.is_dead()) {
                        if flat(h.position - npos).length_squared() <= r_sq {
                            threat = Some(npos);
                            break 'noise_loop;
                        }
                    }
                }
            }
            if let Some(t) = threat {
                self.spook_herd(herd_uid, t);
                scared_herds.push(herd_uid);
            }

            let step_dt = if min_dist_sq <= throttle_sq {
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

            let cfg = &self.config;
            for h in self.horses.iter_mut().filter(|h| h.herd_uid == herd_uid) {
                let intent = h.ai.step(
                    &mut h.state,
                    &mut h.home,
                    AiTickInput {
                        pos: h.position,
                        yaw: h.yaw,
                        calm_hold: h.calm_hold,
                        dt: step_dt,
                    },
                    cfg,
                );
                if let Some((target, speed)) = intent.target {
                    let (new_pos, new_yaw, actual_speed, moved) = step_move_avoiding_blocked(
                        MoveStep {
                            pos: h.position,
                            yaw: h.yaw,
                            target,
                            speed,
                            steer_sign: h.ai.steer_sign,
                            dt: step_dt,
                        },
                        ground,
                        blocked,
                    );
                    h.position = new_pos;
                    h.yaw = new_yaw;
                    h.speed = actual_speed;
                    if moved {
                        h.clip = intent.clip.to_string();
                    } else if h.state == WildHorseState::Wander {
                        h.state = WildHorseState::Graze;
                        h.ai.has_wander = false;
                        h.clip = "graze".to_string();
                    } else {
                        h.clip = if h.ai.hurt_timer > 0.0 { "hurt" } else { "idle" }.to_string();
                    }
                } else {
                    if let Some(wy) = intent.wanted_yaw {
                        h.yaw = wy;
                    }
                    h.speed = 0.0;
                    h.clip = intent.clip.to_string();
                }
            }
        }

        self.horses.retain(|h| !(h.is_dead() && h.ai.body_left <= 0.0));
        scared_herds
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
        let rear_sq = self.config.rear_range_m * self.config.rear_range_m;
        for h in self.horses.iter_mut().filter(|h| h.herd_uid == herd_uid && !h.is_dead()) {
            h.calm_hold = false;
            h.ai.threat = from;
            if h.state == WildHorseState::Flee {
                h.ai.timer = self.config.flee_seconds;
                continue;
            }
            if h.state == WildHorseState::Rear {
                continue;
            }
            if flat(h.position - from).length_squared() <= rear_sq {
                h.state = WildHorseState::Rear;
                h.ai.timer = self.config.rear_seconds;
                h.speed = 0.0;
                let to_threat = flat(from - h.position);
                if to_threat.length_squared() > 1e-4 {
                    h.yaw = face_direction(to_threat.normalize());
                }
                if h.ai.hurt_timer <= 0.0 {
                    h.clip = "rear".to_string();
                }
            } else {
                h.state = WildHorseState::Flee;
                h.ai.timer = self.config.flee_seconds;
                h.speed = self.config.gallop_speed_mps;
                let away = flat(h.position - from);
                if away.length_squared() > 1e-4 {
                    h.yaw = face_direction(away.normalize());
                }
                if h.ai.hurt_timer <= 0.0 {
                    h.clip = "gallop".to_string();
                }
            }
        }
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
