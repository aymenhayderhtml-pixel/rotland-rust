//! Mounting and getting off (R52-07a): the timed phases and the checks behind the E key.

use game::horses::ride::{dismount_check, mount_check};

use crate::horse_view::HorseSim;

/// The mount or dismount in progress. `Off` means the rider is steady (on the horse or on foot).
/// The seconds count up from the start of the phase.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RidePhase {
    #[default]
    Off,
    Mounting(f32),
    Dismounting(f32),
}

impl RidePhase {
    /// True while the rider is climbing on or off: the controls are locked.
    pub fn is_busy(self) -> bool {
        self != RidePhase::Off
    }
}

/// Starts a mount when E is pressed beside a saddled, stopped horse. Returns the refusal text otherwise.
pub fn request_mount(sim: &mut HorseSim, dist_m: f32) -> Result<(), &'static str> {
    let Some(t) = sim.tamed.as_ref() else {
        return Err("No horse here");
    };
    mount_check(t.speed, dist_m, sim.care.saddled, &sim.ride_cfg)?;
    sim.ride_phase = RidePhase::Mounting(0.0);
    Ok(())
}

/// Starts getting off when E is pressed on the horse. Returns the refusal text when it is too fast.
pub fn request_dismount(sim: &mut HorseSim) -> Result<(), &'static str> {
    let speed = sim.tamed.as_ref().map_or(0.0, |t| t.speed);
    dismount_check(speed, &sim.ride_cfg)?;
    sim.ride_phase = RidePhase::Dismounting(0.0);
    Ok(())
}
