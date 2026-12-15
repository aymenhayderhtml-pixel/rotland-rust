//! Extra test hooks and state transitions for ZombieBrain (R3-09 extras).

use std::f32::consts::TAU;
use std::sync::{Arc, Mutex};

use glam::Vec3;

use super::brain::ZombieBrain;
use super::herd::ZombieHorde;
use super::state::ZombieState;

pub(super) const IDLE_MIN: f32 = 1.0;
pub(super) const IDLE_MAX: f32 = 3.0;
pub(super) const WANDER_MIN: f32 = 2.0;
pub(super) const WANDER_MAX: f32 = 8.0;

impl ZombieBrain {
    pub fn is_crawler(&self) -> bool {
        self.crawler
    }

    pub fn set_crawler(&mut self, crawler: bool) {
        self.crawler = crawler;
    }

    pub fn is_screamer(&self) -> bool {
        self.is_screamer
    }

    pub fn set_screamer(&mut self, screamer: bool) {
        self.is_screamer = screamer;
    }

    pub fn has_screamed(&self) -> bool {
        self.has_screamed
    }

    pub fn set_horde_steer(&mut self, steer: Option<Vec3>) {
        self.horde_steer = steer;
    }

    /// R79: the point scent and noise lead this zombie to this frame, or None.
    pub fn set_hunt_goal(&mut self, goal: Option<Vec3>) {
        self.hunt_goal = goal;
    }

    /// R81: switches far kinematic mode (skips feeler raycasts and ORCA while far).
    pub fn set_far_kinematic(&mut self, far: bool) {
        self.far_kinematic = far;
    }

    /// V10 C1: how visible the player is (0..1), scaling this zombie's notice range.
    pub fn set_player_visibility(&mut self, visibility: f32) {
        self.senses.set_player_visibility(visibility);
    }

    /// V10 W6 Z6: the night chase scales walking speed and hearing (1.0 = off).
    pub fn set_night_chase(&mut self, speed_mult: f32, hearing_mult: f32) {
        let speed_mult = if speed_mult.is_finite() {
            speed_mult.clamp(0.1, 4.0)
        } else {
            1.0
        };
        self.numbers.wander_speed = self.base_wander_speed * speed_mult;
        self.numbers.chase_speed = self.base_chase_speed * speed_mult;
        self.senses.set_night_hearing(hearing_mult);
    }

    /// R83: allows a zombie that climbed over intact camp walls to target the player inside camp.
    pub fn set_ignores_safe_zone(&mut self, on: bool) {
        self.ignores_safe_zone = on;
    }

    pub fn alert_chase(&mut self, target_pos: Vec3) {
        if self.state == ZombieState::Dead {
            return;
        }
        self.senses.notice_at(target_pos);
        self.enter_chase();
    }

    /// R53: walk to `spot` instead of the player (None = back to the player). Set by the horse danger pass.
    pub fn set_lure(&mut self, spot: Option<Vec3>) {
        self.lure = spot;
    }

    /// R53: the point this zombie is lured to, if any.
    pub fn lure(&self) -> Option<Vec3> {
        self.lure
    }

    pub fn set_scream_chance(&mut self, chance: f32) {
        self.scream_chance = chance;
    }

    pub fn set_eat_chance_override(&mut self, chance: Option<f32>) {
        self.eat_chance_override = chance;
    }

    pub fn set_horde(&mut self, horde: Option<Arc<Mutex<ZombieHorde>>>) {
        self.horde = horde;
    }

    pub fn is_escaping(&self) -> bool {
        self.steering.is_escaping()
    }

    /// Test hook: the zombie loses sight of the player long ago, last seen at `last_seen`.
    pub fn lose_sight_for_test(&mut self, last_seen: Vec3) {
        if self.state == ZombieState::Dead {
            return;
        }
        self.enter_chase();
        self.senses.forget_for_test(last_seen);
    }

    /// Test hook: where the zombie is walking to.
    pub fn goal(&self) -> Vec3 {
        self.goal
    }

    /// Test hook: sets where the zombie is walking to.
    pub fn set_goal_for_test(&mut self, goal: Vec3) {
        self.goal = goal;
    }

    /// Test hook: forces the zombie straight into a state.
    pub fn force_state_for_test(&mut self, state: ZombieState) {
        match state {
            ZombieState::Scream => self.enter_scream(None),
            ZombieState::Eat => self.enter_eat(),
            ZombieState::Bang => self.enter_bang(),
            ZombieState::Chase => self.enter_chase(),
            ZombieState::Investigate => self.enter_investigate(self.home, false),
            ZombieState::Wander => self.enter_wander(self.home),
            _ => self.enter_idle(),
        }
    }

    pub(super) fn enter(&mut self, state: ZombieState) {
        self.state = state;
        self.time_in_state = 0.0;
        self.looking_around = false;
        self.look_point = None;
    }

    /// Sends the zombie walking to `spot` (state Wander). Used by the stadium horde at night.
    pub fn walk_to_spot(&mut self, spot: Vec3) {
        if self.state == ZombieState::Dead {
            return;
        }
        self.enter(ZombieState::Wander);
        self.goal = spot;
    }

    /// R58: walk to spot (ignoring the player on the way), then bang there (camp wall attacks).
    pub fn bang_at(&mut self, spot: Vec3) {
        if self.state == ZombieState::Dead {
            return;
        }
        self.enter_investigate(spot, true);
    }

    pub(super) fn enter_idle(&mut self) {
        self.enter(ZombieState::Idle);
        self.timer = self.rng.range(IDLE_MIN, IDLE_MAX);
    }

    pub(super) fn enter_wander(&mut self, from: Vec3) {
        self.enter(ZombieState::Wander);
        let angle = self.rng.range(0.0, TAU);
        let dist = self.rng.range(WANDER_MIN, WANDER_MAX);
        let random_spot = from + Vec3::new(angle.cos(), 0.0, angle.sin()) * dist;

        if let Some(horde_arc) = &self.horde
            && let Ok(mut horde) = horde_arc.lock()
        {
            let shared = horde.wander_target.unwrap_or(random_spot);
            horde.wander_target = Some(shared);
            let spread_x = self.rng.range(-1.5, 1.5);
            let spread_z = self.rng.range(-1.5, 1.5);
            self.goal = shared + Vec3::new(spread_x, 0.0, spread_z);
            return;
        }
        self.goal = random_spot;
    }

    pub(super) fn enter_investigate(&mut self, spot: Vec3, bang_on_arrive: bool) {
        self.enter(ZombieState::Investigate);
        self.goal = spot;
        self.bang_on_arrive = bang_on_arrive;
    }

    pub(super) fn enter_chase(&mut self) {
        self.enter(ZombieState::Chase);
    }

    pub(super) fn enter_attack(&mut self) {
        self.enter(ZombieState::Attack);
        self.attack.start();
    }

    pub(super) fn enter_scream(&mut self, target: Option<Vec3>) {
        self.enter(ZombieState::Scream);
        self.timer = self.numbers.scream_seconds;
        self.look_point = target;
        self.just_screamed = true;
    }

    pub(super) fn enter_eat(&mut self) {
        self.enter(ZombieState::Eat);
        self.timer = self.rng.range(self.numbers.eat_min_seconds, self.numbers.eat_max_seconds);
    }

    pub(super) fn enter_bang(&mut self) {
        self.enter(ZombieState::Bang);
        self.timer = self.numbers.bang_seconds;
        self.walk_velocity = Vec3::ZERO;
    }

    pub(super) fn enter_dead(&mut self) {
        self.enter(ZombieState::Dead);
        self.walk_velocity = Vec3::ZERO;
    }
}

impl ZombieBrain {
    /// True while the zombie chases or attacks the player (V3.1: the sweep checks these for stuck ones).
    pub fn is_chasing(&self) -> bool {
        matches!(self.state, super::state::ZombieState::Chase | super::state::ZombieState::Attack)
    }
}
