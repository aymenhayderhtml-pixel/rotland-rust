//! The Sector 4 Bunker as entry #3 of the inside worlds (V10 W4B).

use glam::{Vec2, Vec3};
use world::bunker::{BunkerConfig, BunkerLayout, BunkerSite};
use world::inside_world::{resolve_parts, InsideWorldDef, InsideWorldsConfig};

use super::InsideWorld;

/// The bunker's id in data/inside_worlds.json.
pub const BUNKER_INSIDE_ID: &str = "bunker";

/// The bunker's entry in the data list (no placement needed).
pub fn bunker_entry() -> Result<InsideWorldDef, String> {
    let worlds = InsideWorldsConfig::from_repo()?;
    worlds
        .world(BUNKER_INSIDE_ID)
        .cloned()
        .ok_or_else(|| format!("data/inside_worlds.json has no '{BUNKER_INSIDE_ID}' world"))
}

/// Resolves the bunker's inside world for this world's hatch: the outside parts come from the
/// bunker layout and the portal is the hatch floor.
pub fn bunker_inside(cfg: &BunkerConfig, site: BunkerSite) -> Result<InsideWorld, String> {
    let def = bunker_entry()?;
    let layout = BunkerLayout::new(cfg);
    let outside = resolve_parts(&layout, &def.outside_parts);
    if outside.len() != def.outside_parts.len() {
        log::warn!("inside world '{BUNKER_INSIDE_ID}': some outsideParts are not in the bunker layout");
    }
    let portal = site.to_world(Vec3::from_array(def.portal));
    Ok(InsideWorld { def, outside, portal })
}

/// Warns when the bunker's inside-world entry and data/bunker.json `game` disagree. The entry is
/// used for inside mode; data/bunker.json keeps the bunker's own numbers, and silent drift is a bug.
pub fn warn_on_mismatch(def: &InsideWorldDef, game: &crate::bunker::BunkerGame) {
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
        log::warn!("inside world '{}' disagrees with data/bunker.json on: {}", def.id, bad.join(", "));
    }
}

/// How close on the ground (metres) the player must stand to the hatch for its E prompt (PB).
pub const ENTRY_RANGE_M: f32 = 2.5;
/// The E prompt on the surface, in front of the hatch.
pub const ENTER_PROMPT: &str = "[E] Enter bunker";
/// The E prompt in the hall, at the entry spot, to go back up.
pub const LEAVE_PROMPT: &str = "[E] Leave bunker";

/// True when a ground point (x, z) is within `ENTRY_RANGE_M` of an entry spot (x, z).
pub fn within_entry_range(player_xz: Vec2, spot_xz: Vec2) -> bool {
    player_xz.distance_squared(spot_xz) <= ENTRY_RANGE_M * ENTRY_RANGE_M
}

#[cfg(test)]
mod entry_tests {
    use super::*;

    #[test]
    fn entry_range_is_about_two_and_a_half_metres() {
        let spot = Vec2::new(10.0, -4.0);
        assert!(within_entry_range(Vec2::new(11.0, -4.0), spot));
        assert!(within_entry_range(Vec2::new(10.0, -6.4), spot));
        assert!(!within_entry_range(Vec2::new(10.0, -7.0), spot));
    }

    #[test]
    fn prompts_are_the_e_hints() {
        assert_eq!(ENTER_PROMPT, "[E] Enter bunker");
        assert_eq!(LEAVE_PROMPT, "[E] Leave bunker");
    }
}
