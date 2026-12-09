//! St. Jude Hospital as entry #2 of the inside worlds (V10 W4A).

use glam::Vec3;
use world::hospital::{HospitalConfig, HospitalLayout, HospitalSite};
use world::inside_world::{InsideWorldDef, InsideWorldsConfig, resolve_parts};

use super::InsideWorld;

/// The hospital's id in data/inside_worlds.json.
pub const HOSPITAL_INSIDE_ID: &str = "hospital";

/// The hospital's entry in the data list (no placement needed).
pub fn hospital_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(HOSPITAL_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{HOSPITAL_INSIDE_ID}' world"))
}

/// Resolves the hospital's inside world for this world's hospital: the outside parts come from the
/// hospital layout and the portal is the inner door.
pub fn hospital_inside(cfg: &HospitalConfig, site: HospitalSite) -> Result<InsideWorld, String> {
    let def = hospital_entry()?;
    let layout = HospitalLayout::new(cfg);
    let outside = resolve_parts(&layout, &def.outside_parts);
    if outside.len() != def.outside_parts.len() {
        log::warn!(
            "inside world '{HOSPITAL_INSIDE_ID}': some outsideParts are not in the hospital layout"
        );
    }
    let portal = site.to_world(Vec3::from_array(def.portal));
    Ok(InsideWorld {
        def,
        outside,
        portal,
    })
}
