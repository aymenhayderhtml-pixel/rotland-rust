//! St. Jude Hospital (V10 W4A): the second inside world. A hospital building near a town is the
//! portal; inside are two floors of box rooms (reception, corridors, wards, pharmacy, surgery,
//! records, morgue, stairwells). This is the pure part: the data (`data/hospital.json`), the room
//! graph, the box meshes, the dressing and the site. The game wires it in `rotland/src/hospital`.

mod config;
mod layout;
mod mesh;
mod props;
mod site;
#[cfg(test)]
mod tests;

pub use config::{
    ContainerRule, DoorDef, HospitalConfig, LampDef, RoomDef, RoomDress, StairDef, ZombieDef,
};
pub use layout::{
    HospitalLayout, are_joined, hops_from, neighbours, part_at, part_count, part_index, part_name,
    reachable_from, room_bounds, room_floor, shell_part,
};
pub use mesh::{HospitalBlockMesh, build_blocks};
pub use props::{
    ContainerPlace, HospitalProp, SpawnPoint, containers, dress, local_lamps, spawn_points,
    yaw_facing,
};
pub use site::{HospitalSite, footprint, place_near_town};
