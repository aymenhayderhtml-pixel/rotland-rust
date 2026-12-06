//! R83 horde tactics (S15) and wall pile-up climbing.

pub mod config;
pub mod pile;
pub mod tactics;
#[cfg(test)]
mod tests;

pub use config::{
    BruteTacticsConfig, CrawlerTacticsConfig, DefenceWeightsConfig, HordeTacticsConfig,
    LearningTacticsConfig, PileTacticsConfig, RunnerTacticsConfig,
};
pub use pile::{PileMember, PilePoseOverride, PileRole, PileSpotInfo, PileStepOut, PileTracker};
pub use tactics::{
    compute_sector_defences, count_by_side, crawler_evades_far_shot, id_unit_hash,
    outer_corner_waypoint, plan_attacker_route, sector_local_dir, sector_to_side,
    side_defences_from_sectors, side_wall_spot, siege_side_counts, to_camp_local, to_camp_world,
    AttackerRoute, CampSide, DefenceGuard, DefenceInputs, RouteRole,
};
