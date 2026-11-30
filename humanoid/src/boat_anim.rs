//! Boat pose clip names: rowing (R49-08) and the motor boat driver (R50-09).
//!
//! The seated rower plays `boat_row` (2.0 s loop, from `poses_boat.py`) while
//! rowing. The seated motor boat driver plays `boat_motor` (2.0 s loop, same
//! file) with one hand on the tiller. The game code places the player facing
//! the bow for the motor boat and the stern for the rowing boat.

/// Looping seated rowing pose: both hands on the oar handles, one stroke every 2 s.
pub const BOAT_ROW_CLIP: &str = "boat_row";

/// Looping seated motor boat pose: torso turned to the tiller, right hand on the grip.
pub const BOAT_MOTOR_CLIP: &str = "boat_motor";
