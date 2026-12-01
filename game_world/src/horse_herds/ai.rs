//! Wild horse state machine and deterministic RNG helpers.

use std::f32::consts::TAU;

use glam::Vec3;

use super::motion::{face_direction, flat};
use super::{HerdStepConfig, WildHorse};

// new: DECISIONS 2026-12-01 (arrive distance for calm wander target)
const WANDER_STOP_M: f32 = 0.6;
// new: DECISIONS 2026-12-01 (minimum wander offset from home)
const WANDER_MIN_M: f32 = 3.0;
// new: DECISIONS 2026-12-01 (lookahead distance for flee target ray)
const FLEE_PROJECTION_M: f32 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum WildHorseState {
    #[default]
    Calm,
    Graze,
    Wander,
    Rear,
    Flee,
    Dead,
}

#[derive(Clone, Debug)]
pub(crate) struct WildHorseAI {
    pub(super) timer: f32,
    pub(super) hurt_timer: f32,
    pub(super) body_left: f32,
    pub(super) threat: Vec3,
    pub(super) flee_dir: Vec3,
    pub(super) wander_target: Vec3,
    pub(super) has_wander: bool,
    pub(super) steer_sign: f32,
    rng: u64,
}

pub(super) struct StepIntent {
    pub(super) target: Option<(Vec3, f32)>,
    pub(super) wanted_yaw: Option<f32>,
    pub(super) clip: &'static str,
}

pub(super) struct AiTickInput {
    pub(super) pos: Vec3,
    pub(super) calm_hold: bool,
    pub(super) dt: f32,
}

impl WildHorseAI {
    pub(super) fn new(seed: u64, cfg: &HerdStepConfig) -> Self {
        let mut rng = seed.max(1);
        let initial_timer = rand_range(&mut rng, 1.0, cfg.graze_max_sec);
        let steer_sign = if (next_u32(&mut rng) & 1) == 0 { 1.0 } else { -1.0 };
        Self {
            timer: initial_timer,
            hurt_timer: 0.0,
            body_left: 0.0,
            threat: Vec3::ZERO,
            flee_dir: Vec3::NEG_Z,
            wander_target: Vec3::ZERO,
            has_wander: false,
            steer_sign,
            rng,
        }
    }

    pub(super) fn step(
        &mut self,
        state: &mut WildHorseState,
        home: &mut Vec3,
        input: AiTickInput,
        cfg: &HerdStepConfig,
    ) -> StepIntent {
        let AiTickInput { pos, calm_hold, dt } = input;
        if self.hurt_timer > 0.0 {
            self.hurt_timer = (self.hurt_timer - dt).max(0.0);
        }

        if *state == WildHorseState::Dead {
            self.body_left -= dt;
            return StepIntent { target: None, wanted_yaw: None, clip: "die" };
        }

        if calm_hold && matches!(*state, WildHorseState::Calm | WildHorseState::Graze | WildHorseState::Wander) {
            if *state == WildHorseState::Wander {
                *state = WildHorseState::Calm;
            }
            let clip = if *state == WildHorseState::Graze { "graze" } else { "idle" };
            return StepIntent { target: None, wanted_yaw: None, clip };
        }

        match *state {
            WildHorseState::Calm | WildHorseState::Graze => self.step_calm_or_graze(state, *home, dt, cfg),
            WildHorseState::Wander => self.step_wander(state, pos, *home, cfg),
            WildHorseState::Rear => self.step_rear(state, pos, dt, cfg),
            WildHorseState::Flee => self.step_flee(state, pos, home, dt, cfg),
            WildHorseState::Dead => StepIntent { target: None, wanted_yaw: None, clip: "die" },
        }
    }

    fn step_calm_or_graze(
        &mut self,
        state: &mut WildHorseState,
        home: Vec3,
        dt: f32,
        cfg: &HerdStepConfig,
    ) -> StepIntent {
        self.timer -= dt;
        if self.timer <= 0.0 {
            let angle = rand_f32(&mut self.rng) * TAU;
            let dist = rand_range(&mut self.rng, WANDER_MIN_M, cfg.wander_radius_m.max(WANDER_MIN_M));
            self.wander_target = home + Vec3::new(angle.cos() * dist, 0.0, angle.sin() * dist);
            self.has_wander = true;
            *state = WildHorseState::Wander;
            return StepIntent {
                target: Some((self.wander_target, cfg.walk_speed_mps)),
                wanted_yaw: None,
                clip: "walk",
            };
        }
        let clip = if *state == WildHorseState::Graze { "graze" } else { "idle" };
        StepIntent { target: None, wanted_yaw: None, clip }
    }

    fn step_wander(
        &mut self,
        state: &mut WildHorseState,
        pos: Vec3,
        home: Vec3,
        cfg: &HerdStepConfig,
    ) -> StepIntent {
        if !self.has_wander {
            let angle = rand_f32(&mut self.rng) * TAU;
            let dist = rand_range(&mut self.rng, WANDER_MIN_M, cfg.wander_radius_m.max(WANDER_MIN_M));
            self.wander_target = home + Vec3::new(angle.cos() * dist, 0.0, angle.sin() * dist);
            self.has_wander = true;
        }
        if flat(self.wander_target - pos).length() <= WANDER_STOP_M {
            *state = if rand_f32(&mut self.rng) < 0.7 {
                WildHorseState::Graze
            } else {
                WildHorseState::Calm
            };
            self.has_wander = false;
            self.timer = rand_range(&mut self.rng, cfg.graze_min_sec, cfg.graze_max_sec);
            let clip = if *state == WildHorseState::Graze { "graze" } else { "idle" };
            return StepIntent { target: None, wanted_yaw: None, clip };
        }
        StepIntent {
            target: Some((self.wander_target, cfg.walk_speed_mps)),
            wanted_yaw: None,
            clip: "walk",
        }
    }

    fn step_rear(
        &mut self,
        state: &mut WildHorseState,
        pos: Vec3,
        dt: f32,
        cfg: &HerdStepConfig,
    ) -> StepIntent {
        self.timer -= dt;
        let to_threat = flat(self.threat - pos);
        let wanted_yaw = (to_threat.length_squared() > 1e-4).then(|| face_direction(to_threat.normalize()));
        if self.timer <= 0.0 {
            *state = WildHorseState::Flee;
            self.timer = cfg.flee_seconds;
            let clip = if self.hurt_timer > 0.0 { "hurt" } else { "gallop" };
            return StepIntent {
                target: Some((pos + self.flee_dir * FLEE_PROJECTION_M, cfg.gallop_speed_mps)),
                wanted_yaw: None,
                clip,
            };
        }
        let clip = if self.hurt_timer > 0.0 { "hurt" } else { "rear" };
        StepIntent { target: None, wanted_yaw, clip }
    }

    fn step_flee(
        &mut self,
        state: &mut WildHorseState,
        pos: Vec3,
        home: &mut Vec3,
        dt: f32,
        cfg: &HerdStepConfig,
    ) -> StepIntent {
        self.timer -= dt;
        if self.timer <= 0.0 {
            *state = WildHorseState::Graze;
            *home = pos;
            self.has_wander = false;
            self.timer = rand_range(&mut self.rng, cfg.graze_min_sec, cfg.graze_max_sec);
            return StepIntent { target: None, wanted_yaw: None, clip: "graze" };
        }
        let clip = if self.hurt_timer > 0.0 { "hurt" } else { "gallop" };
        StepIntent {
            target: Some((pos + self.flee_dir * FLEE_PROJECTION_M, cfg.gallop_speed_mps)),
            wanted_yaw: None,
            clip,
        }
    }
}

pub(super) fn spook_herd_horses(horses: &mut [WildHorse], herd_uid: u64, from: Vec3, cfg: &HerdStepConfig) {
    let mut sum = Vec3::ZERO;
    let mut count = 0usize;
    for h in horses.iter().filter(|h| h.herd_uid == herd_uid && !h.is_dead()) {
        sum += flat(h.position);
        count += 1;
    }
    if count == 0 {
        return;
    }
    let away = flat(sum / count as f32 - from);
    let flee_dir = if away.length_squared() > 1e-3 {
        away.normalize()
    } else {
        herd_fallback_dir(herd_uid)
    };
    let rear_sq = cfg.rear_range_m * cfg.rear_range_m;

    for h in horses.iter_mut().filter(|h| h.herd_uid == herd_uid && !h.is_dead()) {
        h.calm_hold = false;
        h.ai.threat = from;
        h.ai.flee_dir = flee_dir;
        if h.state == WildHorseState::Flee {
            h.ai.timer = cfg.flee_seconds;
            continue;
        }
        if h.state == WildHorseState::Rear {
            continue;
        }
        if flat(h.position - from).length_squared() <= rear_sq {
            h.state = WildHorseState::Rear;
            h.ai.timer = cfg.rear_seconds;
            h.speed = 0.0;
            if h.ai.hurt_timer <= 0.0 {
                h.clip = "rear".to_string();
            }
        } else {
            h.state = WildHorseState::Flee;
            h.ai.timer = cfg.flee_seconds;
            h.speed = cfg.gallop_speed_mps;
            if h.ai.hurt_timer <= 0.0 {
                h.clip = "gallop".to_string();
            }
        }
    }
}

fn herd_fallback_dir(herd_uid: u64) -> Vec3 {
    let angle = ((splitmix64(herd_uid) >> 40) as f32 / (1u32 << 24) as f32) * TAU;
    Vec3::new(angle.cos(), 0.0, angle.sin())
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn next_u32(state: &mut u64) -> u32 {
    *state = splitmix64(*state);
    (*state >> 32) as u32
}

fn rand_f32(state: &mut u64) -> f32 {
    (next_u32(state) >> 8) as f32 / (1u32 << 24) as f32
}

fn rand_range(state: &mut u64, min: f32, max: f32) -> f32 {
    min + rand_f32(state) * (max - min)
}
