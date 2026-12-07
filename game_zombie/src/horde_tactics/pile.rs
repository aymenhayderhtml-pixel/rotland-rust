//! Pure wall pile-up and climb-over state machine (R83 S15).
//!
//! When blocked zombies stack at a camp wall (`>= minCountToStack` within `clusterRadiusM`),
//! eligible climbers rise on top of the pile and climb over the wall, subject to strict caps
//! (`maxActiveClimbers`, `maxClimbersPerSpot`, `maxClimbOversPerSiege`). If supporting zombies
//! at the base are killed, unsupported climbers fall back down.

mod helpers;
mod tracker;
mod types;

pub use tracker::PileTracker;
pub use types::{PileMember, PilePoseOverride, PileRole, PileSpotInfo, PileStepOut};
