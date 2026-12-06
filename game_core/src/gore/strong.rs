//! Which hits are strong enough to knock a limb off (R87). Pure rule.

use super::GoreConfig;

/// A hit is strong when it is heavy melee (`strongMeleeMin` or more) or its damage type is in
/// `strongDamageTypes` (shotgun pellets, explosions). Rifle and pistol bullets are never strong:
/// a pistol headshot (30 x 2) must not take a head.
pub fn is_strong_hit(cfg: &GoreConfig, amount: f32, damage_type: &str) -> bool {
    (damage_type == "melee" && amount >= cfg.strong_melee_min) || cfg.strong_damage_types.iter().any(|t| t == damage_type)
}
