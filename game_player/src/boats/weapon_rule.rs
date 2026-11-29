//! Which weapons may be used in a rowing boat (pure).
//!
//! Both hands are needed for a two-handed weapon, so the rower has none free:
//! those need the player out of the boat. Pistols and one-handed melee work.

/// True when the weapon may be used while rowing. Only the `twoHanded` flag decides.
pub fn weapon_allowed_in_boat(two_handed: bool) -> bool {
    !two_handed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boat_rider_weapon_rule_blocks_only_two_handed() {
        assert!(!weapon_allowed_in_boat(true));
        assert!(weapon_allowed_in_boat(false));
    }

    #[test]
    fn boat_rider_weapon_json_two_handed_flags() {
        let text = std::fs::read_to_string(paths::repo_path("data/weapons.json")).unwrap();
        let reg = game_core::weapons::WeaponRegistry::from_json(&text).unwrap();
        let two = |id: &str| reg.get(id).unwrap_or_else(|| panic!("{id}")).two_handed;
        assert!(two("bat"));
        assert!(!two("pistol"));
        assert!(!two("knife"));
        assert!(two("spear"));
        assert!(two("army_rifle"));
    }
}
