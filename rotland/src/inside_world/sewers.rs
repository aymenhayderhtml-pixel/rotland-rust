//! The New Halden Sewers as entry #4 of the inside worlds (V10 W5 W4C).

use glam::Vec3;
use world::inside_world::{InsideWorldDef, InsideWorldsConfig, resolve_parts};
use world::sewers::{SewerLayout, SewerSite, SewersConfig};

use super::InsideWorld;

/// The sewers' id in data/inside_worlds.json.
pub const SEWERS_INSIDE_ID: &str = "sewers";

/// The sewers' entry in the data list (no placement needed).
pub fn sewers_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(SEWERS_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{SEWERS_INSIDE_ID}' world"))
}

/// Resolves the sewers' inside world for this world's manhole: the outside parts come from the
/// sewers layout and the portal is the manhole floor.
pub fn sewers_inside(cfg: &SewersConfig, site: SewerSite) -> Result<InsideWorld, String> {
    let def = sewers_entry()?;
    let layout = SewerLayout::new(cfg);
    let outside = resolve_parts(&layout, &def.outside_parts);
    if outside.len() != def.outside_parts.len() {
        log::warn!("inside world '{SEWERS_INSIDE_ID}': some outsideParts are not in the sewers layout");
    }
    let portal = site.to_world(Vec3::from_array(def.portal));
    Ok(InsideWorld { def, outside, portal })
}

/// Warns when the sewers' inside-world entry and data/sewers.json `game` disagree. The entry is
/// used for inside mode; data/sewers.json keeps the sewers' own numbers, and silent drift is a bug.
pub fn warn_on_mismatch(def: &InsideWorldDef, game: &crate::sewers::SewersGame) {
    let checks = [
        (def.outside_parts != game.outside_parts, "outsideParts"),
        (def.draw.range_m != game.draw_range_m, "drawRangeM"),
        (def.draw.uploads_per_frame != game.uploads_per_frame, "uploadsPerFrame"),
        (def.draw.visible_hops != game.visible_hops, "visibleHops"),
        (def.solid.range_m != game.solid_range_m, "solidRangeM"),
        (def.solid.off_extra_m != game.solid_off_extra_m, "solidOffExtraM"),
        (def.inside_sdf_m != game.inside_sdf_m, "insideSdfM"),
        (def.actor_keep_m != game.actor_keep_m, "actorKeepM"),
        (def.lamps.dynamic != game.dynamic_lamps, "lamps.dynamic"),
    ];
    let bad: Vec<&str> = checks.into_iter().filter_map(|(diff, name)| diff.then_some(name)).collect();
    if !bad.is_empty() {
        log::warn!("inside world '{}' disagrees with data/sewers.json on: {}", def.id, bad.join(", "));
    }
}
