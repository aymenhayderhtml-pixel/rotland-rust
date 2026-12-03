//! Numbers for the scripted `--horse=ride` run (R52-07c). Read from the `run` object of
//! `data/horse_ride.json`. Test-only rules: the real game never reads them.

use serde::{Deserialize, Serialize};

/// The scripted ride run's limits and route rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunConfig {
    /// The run fails when it has lasted this long (s).
    pub limit_s: f32,
    /// The run fails when the best remaining distance has not improved for this long (s).
    pub stuck_s: f32,
    /// A new best remaining distance must beat the old one by this much (m).
    pub progress_m: f32,
    /// Reaching this close to the town centre passes (m).
    pub arrive_m: f32,
    /// A jump bigger than this in one frame is a teleport (m).
    pub teleport_m: f32,
    /// The mount key is pressed again every this many seconds until the rider is up.
    pub mount_retry_s: f32,
    /// The mount gives up after this long (s).
    pub mount_limit_s: f32,
    /// A horse that moves less than `stall_m` in `stall_s` steers aside.
    pub stall_m: f32,
    pub stall_s: f32,
    /// The steer aside is this many degrees from the town direction; the side alternates.
    pub avoid_deg: f32,
    /// A steer aside lasts `avoid_s`, plus `avoid_repeat_extra_s` for each earlier steer aside.
    pub avoid_s: f32,
    pub avoid_repeat_extra_s: f32,
    /// Gallop while stamina is at least this (a gallop keeps going until `walk_below_stamina`).
    pub gallop_stamina: f32,
    /// Below this stamina the horse walks to recover.
    pub walk_below_stamina: f32,
    /// A turn smaller than this (degrees) is not steered.
    pub steer_dead_deg: f32,
    /// The run steers to a planned waypoint until the horse is this close to it (m, R52-11).
    pub waypoint_reach_m: f32,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            // data: horse_ride.json run.limitS (R52-07c: the owner's 1200 s limit)
            limit_s: 1200.0,
            // data: horse_ride.json run.stuckS
            stuck_s: 60.0,
            // data: horse_ride.json run.progressM
            progress_m: 2.0,
            // data: horse_ride.json run.arriveM
            arrive_m: 25.0,
            // data: horse_ride.json run.teleportM
            teleport_m: 5.0,
            // data: horse_ride.json run.mountRetryS
            mount_retry_s: 1.5,
            // data: horse_ride.json run.mountLimitS
            mount_limit_s: 10.0,
            // data: horse_ride.json run.stallM
            stall_m: 2.0,
            // data: horse_ride.json run.stallS
            stall_s: 2.0,
            // data: horse_ride.json run.avoidDeg
            avoid_deg: 60.0,
            // data: horse_ride.json run.avoidS
            avoid_s: 2.0,
            // data: horse_ride.json run.avoidRepeatExtraS
            avoid_repeat_extra_s: 1.0,
            // data: horse_ride.json run.gallopStamina
            gallop_stamina: 80.0,
            // data: horse_ride.json run.walkBelowStamina
            walk_below_stamina: 20.0,
            // data: horse_ride.json run.steerDeadDeg
            steer_dead_deg: 3.0,
            // data: horse_ride.json run.waypointReachM (R52-11)
            waypoint_reach_m: 5.0,
        }
    }
}
