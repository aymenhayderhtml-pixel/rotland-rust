//! Which `KillMethod` one lethal hit was: read from the damage tag and whether the zombie had
//! noticed the player (an unaware zombie killed in melee counts as a stealth kill).

use game::adapt::{KillMethod, Variant};

/// Every kill method in `KillMethod` order (index = method as usize).
pub const METHODS: [KillMethod; 5] = [
    KillMethod::Fire,
    KillMethod::Gun,
    KillMethod::Melee,
    KillMethod::Stealth,
    KillMethod::Explosive,
];

/// The kill method of one hit. Tags are the ones the game sets on `DamageInfo`
/// ("melee", "bullet", "projectile", "fire", "explosion"); anything else is melee.
pub fn kill_method(damage_type: &str, unaware: bool) -> KillMethod {
    match damage_type {
        "explosion" | "grenade" => KillMethod::Explosive,
        "fire" | "burn" | "flame" => KillMethod::Fire,
        "bullet" | "projectile" | "gun" => KillMethod::Gun,
        _ if unaware => KillMethod::Stealth,
        _ => KillMethod::Melee,
    }
}

/// The wording of the "learning to resist ..." toast for a variant.
pub fn resist_word(variant: Variant) -> &'static str {
    match variant {
        Variant::Charred => "fire",
        Variant::Armoured => "guns",
        Variant::Keen => "stealth",
        Variant::Normal => "",
    }
}
