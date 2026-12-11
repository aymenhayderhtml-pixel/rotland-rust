//! The handcar on the rail loop: pumping speed, stamina, station stops and the train gap.

use glam::Vec2;
use world::rail::{RailLine, TrackPoint};

use super::config::HandcarConfig;

/// Something the frame wiring must act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandcarEvent {
    /// Stopped at station `index` (the handcar dwells there).
    Stopped(usize),
    /// Leaves station `index`.
    Departed(usize),
    /// The train is just ahead; the handcar held back.
    Blocked,
}

/// The handcar's place and motion along the loop.
#[derive(Clone, Debug, PartialEq)]
pub struct HandcarState {
    /// Distance from the loop start, metres.
    pub s: f32,
    /// Speed in m/s, never negative.
    pub speed: f32,
    /// +1 when moving forward along the loop, -1 backward.
    pub dir: f32,
    pub stamina: f32,
    /// Station index and seconds left while stopped at a station.
    pub dwell: Option<(usize, f32)>,
    /// True while the player is on the handcar.
    pub rider: bool,
}

impl HandcarState {
    /// A parked handcar at distance `s`, with full stamina.
    pub fn new(s: f32, cfg: &HandcarConfig) -> Self {
        Self { s, speed: 0.0, dir: 1.0, stamina: cfg.stamina_max, dwell: None, rider: false }
    }

    /// One frame. `presses` is how many pump presses happened this frame and `dir` the way
    /// they push (+1 forward, -1 back). `train_s` is the train's loop distance, if it runs.
    pub fn step(
        &mut self,
        dt: f32,
        presses: u32,
        dir: f32,
        line: &RailLine,
        cfg: &HandcarConfig,
        train_s: Option<f32>,
    ) -> Vec<HandcarEvent> {
        let mut events = Vec::new();
        let len = line.length();
        if len <= 0.0 || dt <= 0.0 {
            return events;
        }
        if let Some((station, left)) = self.dwell {
            let left = left - dt;
            if left > 0.0 {
                self.dwell = Some((station, left));
                self.speed = 0.0;
                return events;
            }
            self.dwell = None;
            events.push(HandcarEvent::Departed(station));
        }
        if presses > 0 && dir != 0.0 {
            self.dir = dir.signum();
        }
        self.apply_pumps(presses, cfg);
        if presses == 0 {
            self.stamina = (self.stamina + cfg.stamina_regen_per_s * dt).min(cfg.stamina_max);
        }
        self.speed = (self.speed - cfg.coast_decel_mps2 * dt).max(0.0);

        let mut move_m = self.speed * dt;
        if let Some(t) = train_s {
            let ahead = self.distance_ahead(t, len);
            if ahead < cfg.train_gap_m + move_m {
                move_m = (ahead - cfg.train_gap_m).max(0.0);
                if move_m <= 0.0 {
                    self.speed = 0.0;
                    events.push(HandcarEvent::Blocked);
                }
            }
        }
        if move_m <= 0.0 {
            return events;
        }
        let before = self.s;
        self.s = (self.s + move_m * self.dir).rem_euclid(len);
        if let Some(stop) = self.station_passed(before, move_m, line) {
            let (index, s) = stop;
            self.s = s;
            self.speed = 0.0;
            self.dwell = Some((index, cfg.station_stop_seconds));
            events.push(HandcarEvent::Stopped(index));
        }
        events
    }

    /// Pump presses add speed; each costs stamina, and a tired pump adds much less.
    fn apply_pumps(&mut self, presses: u32, cfg: &HandcarConfig) {
        for _ in 0..presses {
            let mul = if self.stamina >= cfg.pump_stamina_cost { 1.0 } else { cfg.tired_gain_mul };
            self.speed = (self.speed + cfg.pump_gain_mps * mul).min(cfg.max_speed_mps);
            self.stamina = (self.stamina - cfg.pump_stamina_cost).max(0.0);
        }
    }

    /// Metres from the handcar to `target` in the direction it travels.
    fn distance_ahead(&self, target: f32, len: f32) -> f32 {
        if self.dir >= 0.0 {
            (target - self.s).rem_euclid(len)
        } else {
            (self.s - target).rem_euclid(len)
        }
    }

    /// The first station reached while moving `move_m` from `before`, with its loop distance.
    fn station_passed(&self, before: f32, move_m: f32, line: &RailLine) -> Option<(usize, f32)> {
        let len = line.length();
        let mut best: Option<(usize, f32, f32)> = None;
        for (i, st) in line.stations().iter().enumerate() {
            let to_st = if self.dir >= 0.0 {
                (st.s - before).rem_euclid(len)
            } else {
                (before - st.s).rem_euclid(len)
            };
            // A tiny epsilon keeps a handcar that just left a station from stopping there again.
            if to_st > 1e-3 && to_st <= move_m && best.is_none_or(|(_, d, _)| to_st < d) {
                best = Some((i, to_st, st.s));
            }
        }
        best.map(|(i, _, s)| (i, s))
    }

    /// The track point under the handcar (yaw flips when it rolls backward).
    pub fn position(&self, line: &RailLine) -> TrackPoint {
        let mut tp = line.point_at(self.s);
        if self.dir < 0.0 {
            tp.yaw += std::f32::consts::PI;
            tp.tangent = -tp.tangent;
        }
        tp
    }

    /// The player gets on when within `board_radius_m` of the handcar. False if already riding.
    pub fn board(&mut self, player_xz: Vec2, line: &RailLine, cfg: &HandcarConfig) -> bool {
        if self.rider || self.position(line).pos.distance(player_xz) > cfg.board_radius_m {
            return false;
        }
        self.rider = true;
        true
    }

    /// The player gets off.
    pub fn dismount(&mut self) {
        self.rider = false;
    }
}
