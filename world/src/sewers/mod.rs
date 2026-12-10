//! New Halden Sewers (V10 W5 W4C): the fourth inside world, a flooded sewer network under the
//! city. Pure layout and brick mesh (no GPU): tunnels, junction rooms, a pump room, a ladder shaft
//! and the manhole are boxes in sewers-local metres; `data/sewers.json` holds every number. The
//! game runtime lives in `rotland/src/sewers`, and the manhole is entry #4 of
//! `data/inside_worlds.json`.
//!
//! `SewerLayout` is the layout through the generic inside-world interface (`InsideLayout`).

mod config;
mod layout;
mod mesh;
mod site;
#[cfg(test)]
mod tests;

pub use config::{
    LampDef, LinkDef, LootDef, PropDef, SewerColors, SewersConfig, SiteConfig, SpaceDef, ZombiePointDef,
    ZombiesDef,
};
pub use layout::{Link, SewerLayout, Space, SpaceKind};
pub use mesh::{build_space, SewerBlockMesh};
pub use site::{place_in_city, yaw_facing_xz, SewerPlacement, SewerSite};
