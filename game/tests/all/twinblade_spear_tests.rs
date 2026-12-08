//! Twinblade spear (R100): long reach, wide arc, several targets in one sweep.

use game::items::{ItemCategory, ItemRegistry};
use game::melee::{Attacker, MeleeSwing, MeleeTarget};
use game::{MeleeMovesConfig, Stamina, WeaponRegistry};
use glam::Vec3;

const TWINBLADE: &str = "double_spear";

fn weapons() -> WeaponRegistry {
    let path = paths::repo_path("data/weapons.json");
    WeaponRegistry::load(&path).expect("data/weapons.json must load")
}

fn weapon(id: &str) -> game::WeaponDef {
    weapons()
        .get(id)
        .unwrap_or_else(|| panic!("{id} in weapons.json"))
        .clone()
}

/// Attacker at (10, 0, 10) facing -Z, sight at head height.
fn attacker() -> Attacker {
    Attacker {
        id: 1,
        position: Vec3::new(10.0, 0.0, 10.0),
        facing: Vec3::NEG_Z,
        eye: Vec3::new(10.0, 1.7, 10.0),
    }
}

/// A target `forward` metres ahead (-Z) and `side` metres to the side.
fn target_at(id: u64, forward: f32, side: f32) -> MeleeTarget {
    MeleeTarget {
        id,
        position: Vec3::new(10.0 + side, 0.0, 10.0 - forward),
        radius: 0.4,
    }
}

/// One completed swing with `weapon_id` against `targets`, returning the hit ids in order.
fn swing_ids(weapon_id: &str, targets: &[MeleeTarget]) -> Vec<u64> {
    let world = crate::test_util::flat_world();
    let w = weapon(weapon_id);
    let mut stamina = Stamina::default();
    let mut swing = MeleeSwing::new();
    assert!(
        swing.try_start(&w, &mut stamina),
        "{weapon_id} must start a swing"
    );
    swing
        .update(w.windup + 0.01, attacker(), targets, &world)
        .iter()
        .map(|h| h.target)
        .collect()
}

#[test]
fn twinblade_is_a_long_wide_multi_target_melee() {
    let w = weapon(TWINBLADE);
    assert!(!w.is_gun(), "the twinblade is melee");
    assert!(w.two_handed, "a 2.5 m spear needs both hands");
    assert!(w.range > 2.5, "long reach, got {}", w.range);
    assert!(w.arc_deg >= 150.0, "wide sweep, got {}", w.arc_deg);
    assert!(
        w.max_targets >= 3,
        "can hit several zombies, got {}",
        w.max_targets
    );
    assert!(
        w.damage > weapon("knife").damage,
        "hits harder than a knife"
    );
    assert!(
        w.cooldown > weapon("knife").cooldown,
        "but swings slower than a knife"
    );

    // The two-handed sweep pose already exists, so no new rig clip was added.
    let moves = MeleeMovesConfig::from_repo().expect("data/melee_moves.json");
    let class = moves.class_for(TWINBLADE).expect("twinblade combo class");
    assert!(class.steps.len() >= 2, "a combo, not a single poke");
    for step in &class.steps {
        assert!(
            step.arc_scale <= 1.0,
            "arcScale {} would sweep the 160 degree base past half a turn",
            step.arc_scale
        );
    }
    let clips = std::fs::read_to_string(paths::repo_path(
        "tools/blender/characters/poses_melee_v2.py",
    ))
    .expect("poses_melee_v2.py");
    for step in &class.steps {
        if step.clip != "melee_2h" {
            // melee_2h is the procedural two-handed swing; the others are baked pose clips.
            assert!(
                clips.contains(&format!("\"{}\"", step.clip)),
                "combo clip {} is missing from poses_melee_v2.py",
                step.clip
            );
        }
    }
}

#[test]
fn wide_arc_catches_three_zombies_that_a_thrusting_spear_misses() {
    // Two targets 37 degrees off the facing, one straight ahead, all within 2.5 m.
    let targets = [
        target_at(1, 2.0, 0.0),
        target_at(2, 2.0, 1.5),
        target_at(3, 2.0, -1.5),
    ];
    let mut twin = swing_ids(TWINBLADE, &targets);
    twin.sort();
    assert_eq!(twin, vec![1, 2, 3], "the whole arc is caught");

    // The ordinary spear has a narrow thrust (35 degrees), so the side targets are missed.
    assert_eq!(swing_ids("spear", &targets), vec![1]);
}

#[test]
fn reach_catches_a_target_that_the_axe_cannot() {
    // 2.6 m ahead: inside the twinblade's 2.8 m reach, past the axe's 2.0 m.
    let targets = [target_at(1, 2.6, 0.0)];
    assert_eq!(swing_ids(TWINBLADE, &targets), vec![1]);
    assert!(
        swing_ids("axe", &targets).is_empty(),
        "the axe is too short"
    );
}

#[test]
fn item_links_to_the_weapon() {
    let items = ItemRegistry::load(&paths::repo_path("data/items.json")).expect("items.json");
    let weapons = weapons();
    items
        .validate_weapons(&weapons)
        .expect("items link to weapons");
    let item = items.get(TWINBLADE).expect("twinblade item");
    assert_eq!(item.category, ItemCategory::Weapon);
    assert_eq!(item.weapon_id, TWINBLADE);
    assert!(item.weight > 0.0);
}
