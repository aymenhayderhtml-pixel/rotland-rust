//! Weapon rules from the saddle (R53-03): pistol and one-handed melee work, two-handed do not.

use game_core::weapons::{WeaponKind, WeaponRegistry};
use game_player::riding_weapon::{
    saddle_refusal, weapon_allowed_on_horse, RidingWeaponText,
};

fn kind_name(kind: WeaponKind) -> &'static str {
    match kind {
        WeaponKind::Melee => "melee",
        WeaponKind::Gun => "gun",
        WeaponKind::Bow => "bow",
        WeaponKind::Throwable => "throwable",
    }
}

#[test]
fn riding_weapon_rules_basic_kinds() {
    assert!(weapon_allowed_on_horse("gun", false), "pistol");
    assert!(weapon_allowed_on_horse("melee", false), "knife");
    assert!(!weapon_allowed_on_horse("gun", true), "rifle");
    assert!(!weapon_allowed_on_horse("melee", true), "spear");
    assert!(!weapon_allowed_on_horse("bow", false), "bow");
    assert!(!weapon_allowed_on_horse("throwable", false), "grenade");
}

#[test]
fn riding_weapon_rules_real_registry() {
    let text = std::fs::read_to_string(paths::repo_path("data/weapons.json")).unwrap();
    let reg = WeaponRegistry::from_json(&text).unwrap();
    let mut checked = 0;
    for w in reg.iter() {
        let kind = kind_name(w.kind);
        let expected = (w.kind == WeaponKind::Gun || w.kind == WeaponKind::Melee) && !w.two_handed;
        assert_eq!(
            weapon_allowed_on_horse(kind, w.two_handed),
            expected,
            "weapon {} (kind {kind}, twoHanded {})",
            w.id,
            w.two_handed
        );
        checked += 1;
    }
    assert!(checked > 0, "registry is empty");
}

#[test]
fn riding_weapon_rules_refusal_notice() {
    let text = RidingWeaponText::default();
    assert_eq!(
        saddle_refusal("melee", true, &text),
        Some("Get off to use a two-handed weapon.")
    );
    assert_eq!(saddle_refusal("gun", false, &text), None);
}

#[test]
fn riding_weapon_rules_json_loads_both_notices() {
    let text = RidingWeaponText::from_repo().unwrap();
    assert_eq!(text.blocked_notice, "Get off to use a two-handed weapon.");
    assert_eq!(text.must_be_on_foot_notice, "Get off to throw or shoot that.");
}
