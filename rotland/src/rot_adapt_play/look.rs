//! The look (base walker model + colour tint) each adapted variant draws. The tint itself lives in
//! `rotland/src/zombies/mod.rs` `TINT_LOOKS`, next to the spitter and riot tints.

use game::adapt::Variant;

/// Near-black burnt body (answer to fire and explosives).
pub const CHARRED_LOOK: &str = "zombie_charred";
/// Grey-blue armoured body (answer to guns).
pub const ARMOURED_LOOK: &str = "zombie_armoured";
/// Pale yellow body (answer to stealth and melee).
pub const KEEN_LOOK: &str = "zombie_keen";

/// The look name a variant draws, or None for a plain zombie (its kind's own look).
pub fn variant_look(variant: Variant) -> Option<&'static str> {
    match variant {
        Variant::Charred => Some(CHARRED_LOOK),
        Variant::Armoured => Some(ARMOURED_LOOK),
        Variant::Keen => Some(KEEN_LOOK),
        Variant::Normal => None,
    }
}
