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

/// How close on the ground (metres) the player must stand to the manhole for its E prompt (PB).
pub const ENTRY_RANGE_M: f32 = 2.5;
/// The E prompt on the street, in front of the manhole.
pub const ENTER_PROMPT: &str = "[E] Enter sewers";
/// The E prompt at the junction, at the entry spot, to go back up.
pub const LEAVE_PROMPT: &str = "[E] Leave sewers";

/// True when a ground point (x, z) is within `ENTRY_RANGE_M` of an entry spot (x, z).
pub fn within_entry_range(player_xz: glam::Vec2, spot_xz: glam::Vec2) -> bool {
    player_xz.distance_squared(spot_xz) <= ENTRY_RANGE_M * ENTRY_RANGE_M
}

#[cfg(test)]
mod entry_tests {
    use super::*;
    use glam::Vec2;

    #[test]
    fn entry_range_is_about_two_and_a_half_metres() {
        let spot = Vec2::new(-3.0, 8.0);
        assert!(within_entry_range(Vec2::new(-3.0, 10.4), spot));
        assert!(!within_entry_range(Vec2::new(-3.0, 11.0), spot));
    }

    #[test]
    fn prompts_are_the_e_hints() {
        assert_eq!(ENTER_PROMPT, "[E] Enter sewers");
        assert_eq!(LEAVE_PROMPT, "[E] Leave sewers");
    }
}
