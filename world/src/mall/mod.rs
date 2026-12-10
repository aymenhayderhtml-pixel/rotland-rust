//! Ruined Mall (V10 W6 W4D): the fifth inside world. A mall building in the city is the portal;
//! inside are two floors of box rooms around a big atrium (shops, escalators, collapsed parts).
//! This is the pure part: the data (`data/mall.json`), the room graph, the box meshes, the dressing
//! and the site. The game wires it in `rotland/src/mall`.

mod config;
mod layout;
mod mesh;
mod props;
mod site;
#[cfg(test)]
mod tests;

pub use config::{
    ContainerRule, DoorDef, LampDef, MallConfig, RoomDef, RoomDress, SkylightDef, StairDef,
    ZombieDef,
};
pub use layout::{
    MallLayout, are_joined, hops_from, neighbours, part_at, part_count, part_index, part_name,
    reachable_from, room_bounds, room_floor, shell_part, shop_units,
};
pub use mesh::{MallBlockMesh, build_blocks};
pub use props::{
    ContainerPlace, MallProp, SpawnPoint, containers, dress, local_lamps, spawn_points, start_point,
    yaw_facing,
};
pub use site::{MallSite, footprint, place_in_city, place_near_town};
