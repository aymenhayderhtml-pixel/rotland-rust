//! Pure S15 camp-side routing, runner flanking, brute weak-wall targeting, defence inputs,
//! crawler far-shot evasion, and siege spawn side distribution.

mod camp_side;
mod defence;
mod routing;

pub use camp_side::{
    count_by_side, outer_corner_waypoint, side_wall_spot, to_camp_local, to_camp_world, CampSide,
};
pub use defence::{
    compute_sector_defences, crawler_evades_far_shot, sector_local_dir, sector_to_side,
    side_defences_from_sectors, DefenceGuard, DefenceInputs,
};
pub use routing::{
    id_unit_hash, plan_attacker_route, siege_side_counts, AttackerRoute, RouteRole,
};
