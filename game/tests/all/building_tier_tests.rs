//! Building material tiers: data loading, HP scaling, upgrade cost, and old save defaults.

use game::building::{upgrade_part, BaseState, BuildConfig, PlacedPart, UpgradeError};
use game::Inventory;

#[test]
fn tiers_load_from_data_and_scale_hp() {
    let cfg = BuildConfig::load_default().expect("data/build_parts.json");
    assert!(
        cfg.tiers.order.len() >= 5,
        "data/building_tiers.json must load its tiers, got {:?}",
        cfg.tiers.order
    );
    let wall_hp = cfg.get("wall").expect("wall part").hp;
    assert!(cfg.tiers.max_hp(wall_hp, "steel") > cfg.tiers.max_hp(wall_hp, "scrap_wood"));
    assert_eq!(cfg.tiers.next("steel"), None, "steel is the top tier");
}

#[test]
fn upgrading_a_wall_spends_materials_and_adds_hp() {
    let cfg = BuildConfig::load_default().expect("data/build_parts.json");
    let mut base = BaseState::default();
    let wall_hp = cfg.get("wall").expect("wall part").hp;
    let id = base.place_part(PlacedPart {
        part: "wall".to_string(),
        hp: wall_hp,
        ..Default::default()
    });

    let mut bag = Inventory::default();
    let cost = cfg.tiers.tier("plank").expect("plank tier").upgrade_cost.clone();
    assert!(!cost.is_empty(), "the plank tier costs something");
    for (item, count) in &cost {
        bag.add(item, *count);
    }

    let out = upgrade_part(&mut base, &cfg, id, &mut bag).expect("upgrade to plank");
    assert_eq!(out.tier, "plank");
    assert!(base.get(id).unwrap().hp > wall_hp);
    for item in cost.keys() {
        assert_eq!(bag.count(item), 0, "{item} was spent");
    }

    // Empty bag: the next tier is refused and the part keeps its tier.
    let err = upgrade_part(&mut base, &cfg, id, &mut bag).unwrap_err();
    assert!(matches!(&err, UpgradeError::NeedMaterials { .. }), "got {err:?}");
    assert_eq!(base.get(id).unwrap().tier_id(), "plank");
}

#[test]
fn an_old_part_without_a_tier_counts_as_scrap_wood() {
    let part = PlacedPart::default();
    assert_eq!(part.tier_id(), "scrap_wood");
}
