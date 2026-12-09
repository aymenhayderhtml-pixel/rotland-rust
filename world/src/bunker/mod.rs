//! Sector 4 Bunker (V10 W4): a military interior reached through a hatch in the mountains or
//! badlands. Pure layout and concrete mesh (no GPU): rooms, corridors and stairwells are boxes in
//! bunker-local metres; `data/bunker.json` holds every number. The game runtime lives in
//! `rotland/src/bunker`, and the hatch is entry #3 of `data/inside_worlds.json`.
//!
//! `BunkerLayout` is the layout through the generic inside-world interface (`InsideLayout`).

mod config;
mod layout;
mod mesh;
mod site;
#[cfg(test)]
mod tests;

pub use config::{
    BunkerColors, BunkerConfig, LampDef, LinkDef, LootDef, PropDef, SiteConfig, SpaceDef, ZombiePointDef,
    ZombiesDef,
};
pub use layout::{BunkerLayout, Link, Space, SpaceKind};
pub use mesh::{build_space, BunkerBlockMesh};
pub use site::{find_site, BunkerPlacement, BunkerSite, SiteInputs, SiteSearch};
