//! The Ruined Mall as entry #5 of the inside worlds (V10 W6 W4D).

use glam::Vec3;
use world::inside_world::{InsideWorldDef, InsideWorldsConfig, resolve_parts};
use world::mall::{MallConfig, MallLayout, MallSite};

use super::InsideWorld;

/// The mall's id in data/inside_worlds.json.
pub const MALL_INSIDE_ID: &str = "mall";

/// The mall's entry in the data list (no placement needed).
pub fn mall_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(MALL_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{MALL_INSIDE_ID}' world"))
}

/// Resolves the mall's inside world for this world's mall: the outside parts come from the mall
/// layout and the portal is the street door.
pub fn mall_inside(cfg: &MallConfig, site: MallSite) -> Result<InsideWorld, String> {
    let def = mall_entry()?;
    let layout = MallLayout::new(cfg);
    let outside = resolve_parts(&layout, &def.outside_parts);
    if outside.len() != def.outside_parts.len() {
        log::warn!("inside world '{MALL_INSIDE_ID}': some outsideParts are not in the mall layout");
    }
    let portal = site.to_world(Vec3::from_array(def.portal));
    Ok(InsideWorld {
        def,
        outside,
        portal,
    })
}
