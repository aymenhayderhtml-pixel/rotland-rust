//! Camp layout and upgrade prop positioning.

pub mod types;
pub(crate) mod walls;
pub(crate) mod buildings;
mod pens;

#[cfg(test)]
mod pens_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod night_tests;

pub use buildings::{camp_gunsmith_prop, camp_gunsmith_prop_with_config};
pub use pens::{camp_pen_place, camp_pen_props, PenKind, PenPlace};
pub use types::{CampLayoutConfigData, CampLevels, CampNightLook, TowerCorner, WallLook};
pub use walls::wall_section_count;

use crate::scatter::PropInstance;
use crate::settlement::SettlementSite;

/// Generates prop instances for all camp upgrades at the given site and levels.
///
/// Returns an empty vector if all upgrade levels are 0.
pub fn camp_upgrade_props(site: &SettlementSite, levels: CampLevels) -> Vec<PropInstance> {
    camp_upgrade_props_with_config(site, levels, &CampLayoutConfigData::load_default())
}

/// Generates camp upgrade prop instances using a specific layout configuration.
pub fn camp_upgrade_props_with_config(
    site: &SettlementSite,
    levels: CampLevels,
    cfg: &CampLayoutConfigData,
) -> Vec<PropInstance> {
    camp_upgrade_props_night(site, levels, CampNightLook::default(), cfg)
}

/// Generates camp upgrade prop instances with wall damage look and siege warning smoke.
pub fn camp_upgrade_props_night(
    site: &SettlementSite,
    levels: CampLevels,
    look: CampNightLook,
    cfg: &CampLayoutConfigData,
) -> Vec<PropInstance> {
    let mut props = Vec::new();
    match look.wall {
        WallLook::Whole => walls::place_wall_ring(site, levels.walls, cfg, &mut props),
        _ => walls::place_wall_ring_look(site, levels.walls, look.wall, cfg, &mut props),
    }
    buildings::place_buildings(site, levels, cfg, &mut props);
    if look.red_smoke {
        let off = cfg.red_smoke_offset;
        props.push(PropInstance::new(
            "camp_red_smoke",
            site.center + site.local(off[0], 0.0, off[1]),
            site.yaw,
            1.0,
        ));
    }
    props
}
