//! Inside worlds (V10 W3): pocket interiors reached through a portal, where the game draws the
//! interior only. This is the pure, layout-agnostic part: the data list (`data/inside_worlds.json`)
//! and the mode rules. An interior plugs in with its own layout generator implementing
//! [`InsideLayout`] plus one entry in the data file; the mountain mine is entry #1 (`world::mine`).

mod config;
mod layout;
mod mode;
#[cfg(test)]
mod tests;

pub use config::{InsideDraw, InsideLampSettings, InsideSolid, InsideWorldDef, InsideWorldsConfig};
pub use layout::InsideLayout;
pub use mode::{classify, resolve_parts, touches_any, within_hops, InsideView};
