//! The running train: timetable, position along the track, block events and the passenger ride.

use world::rail::{RailLine, TrackPoint};

use super::TrainConfig;

/// What stops the train.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Zombies,
    Wreck,
}

/// A block waiting ahead on this leg, `ahead_m` metres in front of the train.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingBlock {
    pub ahead_m: f32,
    pub kind: BlockKind,
}

/// Where the train is in its timetable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TrainPhase {
    Moving,
    Dwell { station: usize, remaining: f32 },
    Blocked,
}

/// The player's ride: the stop they picked and where they got on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ride {
    pub destination: usize,
    pub boarded_at: usize,
}

/// Something the frame wiring must act on.
#[derive(Clone, Debug, PartialEq)]
pub enum TrainEvent {
    Arrived(usize),
    Departed(usize),
    Blocked { kind: BlockKind, at_s: f32 },
    Climb { count: usize },
    RideEnded(usize),
}

/// The whole running train, saved between sessions.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainState {
    pub distance: f32,
    pub next_station: usize,
    pub phase: TrainPhase,
    pub pending_block: Option<PendingBlock>,
    pub ride: Option<Ride>,
    pub rng: u64,
}

impl TrainState {
    /// A train waiting at station 0.
    pub fn new(seed: u64, cfg: &TrainConfig) -> Self {
        Self {
            distance: 0.0,
            next_station: 1,
            phase: TrainPhase::Dwell { station: 0, remaining: cfg.stop_seconds },
            pending_block: None,
            ride: None,
            rng: seed | 1,
        }
    }

    /// Advances the timetable. Returns what happened so the wiring can spawn zombies, etc.
    pub fn step(&mut self, dt: f32, line: &RailLine, cfg: &TrainConfig) -> Vec<TrainEvent> {
        let mut events = Vec::new();
        if line.stations().len() < 2 {
            return events;
        }
        match self.phase {
            TrainPhase::Blocked => {}
            TrainPhase::Dwell { station, remaining } => {
                let left = remaining - dt;
                if left > 0.0 {
                    self.phase = TrainPhase::Dwell { station, remaining: left };
                    return events;
                }
                events.push(TrainEvent::Departed(station));
                self.next_station = (station + 1) % line.stations().len();
                self.phase = TrainPhase::Moving;
                if self.ride.is_some() && self.roll() < cfg.block_chance {
                    let next = &line.stations()[self.next_station];
                    let leg = (next.s - self.distance).rem_euclid(line.length()).max(1.0);
                    self.pending_block = Some(PendingBlock {
                        ahead_m: leg * (0.25 + self.roll() * 0.5),
                        kind: if self.roll() < cfg.wreck_share {
                            BlockKind::Wreck
                        } else {
                            BlockKind::Zombies
                        },
                    });
                }
            }
            TrainPhase::Moving => {
                let mut travel = cfg.speed_mps * dt;
                if let Some(block) = self.pending_block.as_mut() {
                    if travel >= block.ahead_m {
                        travel = block.ahead_m;
                        block.ahead_m = 0.0;
                        self.distance = (self.distance + travel).rem_euclid(line.length());
                        let kind = block.kind;
                        self.phase = TrainPhase::Blocked;
                        events.push(TrainEvent::Blocked { kind, at_s: self.distance });
                        return events;
                    }
                    block.ahead_m -= travel;
                }
                let raw = self.distance + travel;
                let station = &line.stations()[self.next_station];
                let target = if self.next_station == 0 { line.length() } else { station.s };
                if raw >= target - 1e-3 {
                    self.distance = station.s;
                    self.arrive(self.next_station, cfg, &mut events);
                } else {
                    self.distance = raw.rem_euclid(line.length());
                }            }
        }
        events
    }

    fn arrive(&mut self, station: usize, cfg: &TrainConfig, events: &mut Vec<TrainEvent>) {
        self.phase = TrainPhase::Dwell { station, remaining: cfg.stop_seconds };
        events.push(TrainEvent::Arrived(station));
        if let Some(ride) = self.ride
            && ride.destination == station
        {
            self.ride = None;
            events.push(TrainEvent::RideEnded(station));
        } else if self.ride.is_some() && self.roll() < cfg.climb_chance {
            events.push(TrainEvent::Climb { count: cfg.climb_zombies });
        }
    }

    /// The block is cleared: the train may move on.
    pub fn clear_block(&mut self) {
        if self.phase == TrainPhase::Blocked {
            self.pending_block = None;
            self.phase = TrainPhase::Moving;
        }
    }

    /// Boards at `station` toward `destination`. False when not stopped there or the stop is invalid.
    pub fn board(&mut self, station: usize, destination: usize, line: &RailLine) -> bool {
        if !matches!(self.phase, TrainPhase::Dwell { station: s, .. } if s == station) {
            return false;
        }
        if destination >= line.stations().len() || destination == station {
            return false;
        }
        self.ride = Some(Ride { destination, boarded_at: station });
        true
    }

    /// Leaves the train (any reason).
    pub fn disembark(&mut self) {
        self.ride = None;
    }

    /// True while the player rides.
    pub fn is_riding(&self) -> bool {
        self.ride.is_some()
    }

    /// Where the train head is on the track.
    pub fn position(&self, line: &RailLine) -> TrackPoint {
        line.point_at(self.distance)
    }

    /// Where the train will stop next (for the HUD).
    pub fn next_stop_name<'a>(&self, line: &'a RailLine) -> Option<&'a str> {
        line.stations().get(self.next_station).map(|s| s.name.as_str())
    }

    /// One deterministic roll in 0..1.
    fn roll(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }
}
