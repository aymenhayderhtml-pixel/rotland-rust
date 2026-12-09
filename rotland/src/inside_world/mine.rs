//! The mountain mine as entry #1 of the inside worlds (V10 W3).

use glam::Vec3;
use world::inside_world::{resolve_parts, InsideWorldDef, InsideWorldsConfig};
use world::mine::{MineConfig, MineLayout, MineSite};

use super::InsideWorld;

/// The mine's id in data/inside_worlds.json.
pub const MINE_INSIDE_ID: &str = "mine";

/// The mine's entry in the data list (no placement needed).
pub fn mine_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(MINE_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{MINE_INSIDE_ID}' world"))
}

/// Resolves the mine's inside world for this world's mine: the outside parts come from the mine
/// layout and the portal is the mouth.
pub fn mine_inside(cfg: &MineConfig, site: MineSite, seed: i32) -> Result<InsideWorld, String> {
    let def = mine_entry()?;
    let layout = MineLayout::new(cfg, seed);
    let outside = resolve_parts(&layout, &def.outside_parts);
    if outside.len() != def.outside_parts.len() {
        log::warn!("inside world '{MINE_INSIDE_ID}': some outsideParts are not in the mine layout");
    }
    let portal = site.to_world(Vec3::from_array(def.portal));
    Ok(InsideWorld { def, outside, portal })
}

/// Warns when the mine's inside-world entry and data/mine.json disagree. The entry is used for
/// inside mode; data/mine.json keeps the mine's own numbers, and a silent drift would be a bug.
pub fn warn_on_mismatch(def: &InsideWorldDef, cfg: &MineConfig, game: &crate::mine::MineGame) {
    let (l, m) = (&def.lamps, &cfg.lamps);
    let checks = [
        (def.outside_parts != game.outside_parts, "outsideParts"),
        (def.draw.range_m != game.draw_range_m, "drawRangeM"),
        (def.draw.uploads_per_frame != game.uploads_per_frame, "uploadsPerFrame"),
        (def.draw.visible_hops != game.visible_hops, "visibleHops"),
        (def.solid.range_m != game.solid_range_m, "solidRangeM"),
        (def.solid.off_extra_m != game.solid_off_extra_m, "solidOffExtraM"),
        (def.inside_sdf_m != game.inside_sdf_m, "insideSdfM"),
        (def.actor_keep_m != game.actor_keep_m, "actorKeepM"),
        (l.dynamic != game.dynamic_lamps, "lamps.dynamic"),
        (l.rgb != m.rgb, "lamps.rgb"),
        (l.range_m != m.range_m, "lamps.rangeM"),
        (l.energy != m.energy, "lamps.energy"),
        (l.angle_deg != m.angle_deg, "lamps.angleDeg"),
    ];
    let bad: Vec<&str> = checks.into_iter().filter_map(|(diff, name)| diff.then_some(name)).collect();
    if !bad.is_empty() {
        log::warn!("inside world '{}' disagrees with data/mine.json on: {}", def.id, bad.join(", "));
    }
}
