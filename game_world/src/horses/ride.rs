//! Riding rules for the owner's horse: gaits from held keys, stamina, slopes, shallow water,
//! and mount/dismount checks. Numbers come from `data/horse_ride.json` (speeds from `data/horse.json`).

use serde::{Deserialize, Serialize};

use super::config::HorseConfig;
use super::ride_run::RunConfig;

/// Gait the ridden horse is using. `clip()` names the matching animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gait {
    Idle,
    Walk,
    Trot,
    Gallop,
}

impl Gait {
    /// Animation clip name for this gait.
    pub fn clip(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Trot => "trot",
            Self::Gallop => "gallop",
        }
    }
}

/// Riding parameters (`data/horse_ride.json`), plus gait speeds copied from `data/horse.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RideConfig {
    pub mount_range_m: f32,
    pub mount_seconds: f32,
    pub dismount_seconds: f32,
    pub mount_max_speed_mps: f32,
    pub dismount_max_speed_mps: f32,
    pub gallop_stamina_min: f32,
    pub gallop_drain_per_sec: f32,
    pub walk_regen_per_sec: f32,
    pub idle_regen_per_sec: f32,
    pub trot_regen_per_sec: f32,
    pub max_slope_deg: f32,
    pub slope_speed_divisor_deg: f32,
    pub slope_floor_factor: f32,
    pub shallow_max_depth_m: f32,
    pub shallow_speed_factor: f32,
    pub rider_seat_offset_m: [f32; 3],
    pub rider_side_offset_m: f32,
    /// Height of the rider's seat above the horse's feet (placeholder until the saddle joint is wired in R52-07b).
    pub seat_height_m: f32,
    /// Chase camera: metres behind the horse, metres up, and metres above the back to aim at.
    pub chase_back_m: f32,
    pub chase_up_m: f32,
    pub chase_aim_above_back_m: f32,
    /// Lift above the ground when the rider lands after getting off.
    pub dismount_lift_m: f32,
    pub turn_deg_per_sec: f32,
    /// The scripted test run's numbers (R52-07c), under `run` in `data/horse_ride.json`.
    #[serde(default)]
    pub run: RunConfig,
    /// Not in `horse_ride.json`: filled from `data/horse.json` by `set_speeds`.
    #[serde(skip)]
    pub walk_speed_mps: f32,
    /// Not in `horse_ride.json`: filled from `data/horse.json` by `set_speeds`.
    #[serde(skip)]
    pub trot_speed_mps: f32,
    /// Not in `horse_ride.json`: filled from `data/horse.json` by `set_speeds`.
    #[serde(skip)]
    pub gallop_speed_mps: f32,
}

impl Default for RideConfig {
    fn default() -> Self {
        Self {
            // data: horse_ride.json mountRangeM
            mount_range_m: 2.5,
            // data: horse_ride.json mountSeconds
            mount_seconds: 1.0,
            // data: horse_ride.json dismountSeconds
            dismount_seconds: 1.2,
            // data: horse_ride.json mountMaxSpeedMps
            mount_max_speed_mps: 1.6,
            // data: horse_ride.json dismountMaxSpeedMps
            dismount_max_speed_mps: 4.0,
            // data: horse_ride.json gallopStaminaMin
            gallop_stamina_min: 20.0,
            // data: horse_ride.json gallopDrainPerSec
            gallop_drain_per_sec: 10.0,
            // data: horse_ride.json walkRegenPerSec
            walk_regen_per_sec: 6.0,
            // data: horse_ride.json idleRegenPerSec
            idle_regen_per_sec: 12.0,
            // data: horse_ride.json trotRegenPerSec
            trot_regen_per_sec: 0.0,
            // data: horse_ride.json maxSlopeDeg
            max_slope_deg: 35.0,
            // data: horse_ride.json slopeSpeedDivisorDeg
            slope_speed_divisor_deg: 45.0,
            // data: horse_ride.json slopeFloorFactor
            slope_floor_factor: 0.5,
            // data: horse_ride.json shallowMaxDepthM (R52-11: 0.9 m, owner decision 2026-12-03 to wade rivers)
            shallow_max_depth_m: 0.9,
            // data: horse_ride.json shallowSpeedFactor
            shallow_speed_factor: 0.6,
            // data: horse_ride.json riderSeatOffsetM
            rider_seat_offset_m: [0.0, 0.0, 0.0],
            // data: horse_ride.json riderSideOffsetM
            rider_side_offset_m: 1.0,
            // data: horse_ride.json seatHeightM
            seat_height_m: 1.5,
            // data: horse_ride.json chaseBackM
            chase_back_m: 4.5,
            // data: horse_ride.json chaseUpM
            chase_up_m: 2.4,
            // data: horse_ride.json chaseAimAboveBackM
            chase_aim_above_back_m: 1.6,
            // data: horse_ride.json dismountLiftM
            dismount_lift_m: 0.1,
            // data: horse_ride.json turnDegPerSec
            turn_deg_per_sec: 90.0,
            // data: horse.json walkSpeedMps
            walk_speed_mps: 1.6,
            // data: horse.json trotSpeedMps
            trot_speed_mps: 4.0,
            // data: horse.json gallopSpeedMps
            gallop_speed_mps: 9.0,
            run: RunConfig::default(),
        }
    }
}

impl RideConfig {
    /// Copies the three gait speeds from the horse config (`data/horse.json`).
    pub fn set_speeds(&mut self, horse: &HorseConfig) {
        self.walk_speed_mps = horse.walk_speed_mps;
        self.trot_speed_mps = horse.trot_speed_mps;
        self.gallop_speed_mps = horse.gallop_speed_mps;
    }

    /// Parses `horse_ride.json` text (speeds come from the default horse config) and validates it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let mut cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.set_speeds(&HorseConfig::default());
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/horse_ride.json` and the gait speeds from `data/horse.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse_ride.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        let mut cfg = Self::from_json(&text)?;
        cfg.set_speeds(&HorseConfig::from_repo()?);
        Ok(cfg)
    }

    /// Checks that the values are in a playable range.
    pub fn validate(&self) -> Result<(), String> {
        let valid = self.mount_range_m > 0.0
            && self.mount_seconds >= 0.0
            && self.dismount_seconds >= 0.0
            && self.mount_max_speed_mps >= 0.0
            && self.dismount_max_speed_mps >= self.mount_max_speed_mps
            && (0.0..=100.0).contains(&self.gallop_stamina_min)
            && self.gallop_drain_per_sec >= 0.0
            && self.walk_regen_per_sec >= 0.0
            && self.idle_regen_per_sec >= 0.0
            && self.trot_regen_per_sec >= 0.0
            && self.max_slope_deg > 0.0
            && self.slope_speed_divisor_deg > 0.0
            && (0.0..=1.0).contains(&self.slope_floor_factor)
            && self.shallow_max_depth_m >= 0.0
            && (0.0..=1.0).contains(&self.shallow_speed_factor)
            && self.turn_deg_per_sec > 0.0;
        if !valid {
            return Err("data/horse_ride.json has a value out of range".to_string());
        }
        Ok(())
    }
}

/// Gait from held keys: W + C = walk, W + Shift = gallop, W = trot, nothing = idle.
/// Walk wins when W + C and Shift are both held.
pub fn gait_from_keys(forward: bool, sprint: bool, walk: bool) -> Gait {
    if forward && walk {
        Gait::Walk
    } else if forward && sprint {
        Gait::Gallop
    } else if forward {
        Gait::Trot
    } else {
        Gait::Idle
    }
}

/// Speed in m/s for a gait, from the config's gait speeds.
pub fn speed_for(gait: Gait, cfg: &RideConfig) -> f32 {
    match gait {
        Gait::Idle => 0.0,
        Gait::Walk => cfg.walk_speed_mps,
        Gait::Trot => cfg.trot_speed_mps,
        Gait::Gallop => cfg.gallop_speed_mps,
    }
}

/// Advances stamina for `dt` seconds and returns the gait actually used.
/// Starting a gallop needs `gallop_stamina_min`. A gallop already running continues while
/// stamina is above 0; at 0 it falls to trot, and a new gallop waits until stamina is back to the minimum.
pub fn step_gait(state: &mut RideState, wanted: Gait, dt: f32, cfg: &RideConfig) -> Gait {
    let gallop_ok = if state.gait == Gait::Gallop {
        state.stamina > 0.0
    } else {
        state.stamina >= cfg.gallop_stamina_min
    };
    let gait = if wanted == Gait::Gallop && !gallop_ok {
        Gait::Trot
    } else {
        wanted
    };
    let change_per_sec = match gait {
        Gait::Gallop => -cfg.gallop_drain_per_sec,
        Gait::Trot => cfg.trot_regen_per_sec,
        Gait::Walk => cfg.walk_regen_per_sec,
        Gait::Idle => cfg.idle_regen_per_sec,
    };
    state.stamina = (state.stamina + change_per_sec * dt).clamp(0.0, 100.0);
    state.gait = gait;
    gait
}

/// Speed factor going uphill: `None` above `max_slope_deg` (blocked); downhill is not slowed.
pub fn slope_factor(uphill_deg: f32, cfg: &RideConfig) -> Option<f32> {
    if uphill_deg > cfg.max_slope_deg {
        return None;
    }
    if uphill_deg <= 0.0 {
        return Some(1.0);
    }
    let factor = 1.0 - uphill_deg / cfg.slope_speed_divisor_deg;
    Some(factor.clamp(cfg.slope_floor_factor, 1.0))
}

/// Speed factor in water of `depth_m` (0 = dry). `None` when too deep for the horse.
pub fn water_factor(depth_m: f32, cfg: &RideConfig) -> Option<f32> {
    if depth_m <= 0.0 {
        Some(1.0)
    } else if depth_m <= cfg.shallow_max_depth_m {
        Some(cfg.shallow_speed_factor)
    } else {
        None
    }
}

/// Checks whether the player may mount the horse now.
pub fn mount_check(
    horse_speed: f32,
    dist_m: f32,
    saddled: bool,
    cfg: &RideConfig,
) -> Result<(), &'static str> {
    if dist_m > cfg.mount_range_m {
        return Err("Get closer to the horse");
    }
    if !saddled {
        return Err("The horse needs a saddle");
    }
    if horse_speed > cfg.mount_max_speed_mps {
        return Err("Stop the horse first");
    }
    Ok(())
}

/// Checks whether the rider may get off at this horse speed.
pub fn dismount_check(horse_speed: f32, cfg: &RideConfig) -> Result<(), &'static str> {
    if horse_speed > cfg.dismount_max_speed_mps {
        return Err("Slow down first");
    }
    Ok(())
}

/// Live riding state: current stamina (0..100) and the gait last used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideState {
    pub stamina: f32,
    pub gait: Gait,
}

impl Default for RideState {
    fn default() -> Self {
        // new: DECISIONS 2026-12-02 (horse starts with full stamina; standing still)
        Self {
            stamina: 100.0,
            gait: Gait::Idle,
        }
    }
}
