use glam::Vec3;
use crate::camp_layout::buildings::camp_gunsmith_prop_with_config;
use crate::camp_layout::{
    camp_upgrade_props_night, camp_upgrade_props_with_config, CampLayoutConfigData, CampLevels,
    CampNightLook, WallLook,
};
use crate::settlement::SettlementSite;

#[test]
fn wall_look_from_hp_cases() {
    assert_eq!(WallLook::from_hp(500.0, 500.0, 0.5), WallLook::Whole);
    assert_eq!(WallLook::from_hp(240.0, 500.0, 0.5), WallLook::Damaged);
    assert_eq!(WallLook::from_hp(0.0, 500.0, 0.5), WallLook::Breached);
    assert_eq!(WallLook::from_hp(0.0, 0.0, 0.5), WallLook::Whole);
}

#[test]
fn wall_look_default_matches_camp_upgrade_props_with_config() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::new(12.0, 0.0, -34.0), 0.7);
    let levels = CampLevels {
        walls: 3,
        guards: 3,
        workshop: 2,
        traders: 4,
        gunsmith: 3,
    };
    let expected = camp_upgrade_props_with_config(&site, levels, &cfg);
    let actual = camp_upgrade_props_night(&site, levels, CampNightLook::default(), &cfg);
    assert_eq!(actual, expected);
}

#[test]
fn wall_look_damaged_halves_sections_per_tier() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let tiers = [
        (1, "camp_wall_wood", "camp_wall_wood_damaged", "camp_gate_wood"),
        (2, "camp_wall_metal", "camp_wall_metal_damaged", "camp_gate_metal"),
        (3, "camp_wall_concrete", "camp_wall_concrete_damaged", "camp_gate_concrete"),
    ];
    for (lvl, whole, damaged, gate) in tiers {
        let levels = CampLevels { walls: lvl, ..Default::default() };
        let look = CampNightLook { wall: WallLook::Damaged, red_smoke: false };
        let props = camp_upgrade_props_night(&site, levels, look, &cfg);

        let whole_count = props.iter().filter(|p| p.model == whole).count();
        let damaged_count = props.iter().filter(|p| p.model == damaged).count();
        let gate_count = props.iter().filter(|p| p.model == gate).count();

        assert_eq!(gate_count, 1, "gate missing at tier {lvl}");
        assert_eq!(whole_count, damaged_count, "expected equal whole/damaged split at tier {lvl}");
        assert_eq!(whole_count + damaged_count, 38, "unexpected total wall sections at tier {lvl}");
    }
}

#[test]
fn wall_look_breached_skips_north_gap_and_damages_all() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let levels = CampLevels { walls: 2, ..Default::default() };
    let look = CampNightLook { wall: WallLook::Breached, red_smoke: false };
    let props = camp_upgrade_props_night(&site, levels, look, &cfg);

    assert!(props.iter().all(|p| p.model != "camp_wall_metal"), "whole section left in breached wall");
    assert_eq!(props.iter().filter(|p| p.model == "camp_gate_metal").count(), 1);

    let north: Vec<_> = props
        .iter()
        .filter(|p| p.model == "camp_wall_metal_damaged" && (p.position.z - (-20.0)).abs() < 1e-4)
        .collect();
    assert_eq!(north.len(), 6, "north side should have 2 fewer sections (8 - 2 = 6)");
    assert!(north.iter().all(|p| (p.position.x + 6.0).abs() > 0.1 && (p.position.x - 6.0).abs() > 0.1));
    assert_eq!(props.iter().filter(|p| p.model == "camp_wall_metal_damaged").count(), 36);
}

#[test]
fn wall_look_level_0_breached_places_no_walls() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let levels = CampLevels::default();
    let look = CampNightLook { wall: WallLook::Breached, red_smoke: false };
    let props = camp_upgrade_props_night(&site, levels, look, &cfg);
    assert!(props.is_empty());
}

#[test]
fn wall_look_red_smoke_placed_only_when_enabled() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::new(50.0, 10.0, 80.0), 0.4);
    let levels = CampLevels::default();

    let off = camp_upgrade_props_night(&site, levels, CampNightLook { wall: WallLook::Whole, red_smoke: false }, &cfg);
    assert_eq!(off.iter().filter(|p| p.model == "camp_red_smoke").count(), 0);

    let on = camp_upgrade_props_night(&site, levels, CampNightLook { wall: WallLook::Whole, red_smoke: true }, &cfg);
    let smokes: Vec<_> = on.iter().filter(|p| p.model == "camp_red_smoke").collect();
    assert_eq!(smokes.len(), 1);
    let expected = site.center + site.local(cfg.red_smoke_offset[0], 0.0, cfg.red_smoke_offset[1]);
    assert!((smokes[0].position - expected).length() < 1e-4);
    assert!((smokes[0].yaw - site.yaw).abs() < 1e-4);
}

#[test]
fn wall_look_red_smoke_does_not_overlap_camp_boxes() {
    struct Box2D {
        name: &'static str,
        min_x: f32,
        max_x: f32,
        min_z: f32,
        max_z: f32,
    }
    impl Box2D {
        fn overlaps(&self, other: &Box2D) -> bool {
            !(self.max_x <= other.min_x
                || self.min_x >= other.max_x
                || self.max_z <= other.min_z
                || self.min_z >= other.max_z)
        }
    }

    let existing = vec![
        Box2D { name: "trader_stall", min_x: -11.0, max_x: -6.0, min_z: -9.5, max_z: -5.5 },
        Box2D { name: "bank_shack", min_x: 5.8, max_x: 10.2, min_z: -9.5, max_z: -5.5 },
        Box2D { name: "guard_platform_1", min_x: -8.8, max_x: -5.8, min_z: -19.3, max_z: -16.2 },
        Box2D { name: "guard_platform_2", min_x: 5.8, max_x: 8.8, min_z: -19.3, max_z: -16.2 },
        Box2D { name: "tent_1", min_x: -14.3, max_x: -11.7, min_z: 6.4, max_z: 9.6 },
        Box2D { name: "tent_2", min_x: 10.7, max_x: 13.3, min_z: 6.4, max_z: 9.6 },
        Box2D { name: "campfire", min_x: -1.6, max_x: 1.6, min_z: -1.6, max_z: 1.6 },
        Box2D { name: "water_barrel", min_x: -5.0, max_x: -4.0, min_z: 2.0, max_z: 3.0 },
        Box2D { name: "crates_east", min_x: 7.8, max_x: 10.4, min_z: -3.6, max_z: -1.4 },
        Box2D { name: "flagpole", min_x: -0.5, max_x: 0.5, min_z: 14.5, max_z: 15.5 },
        Box2D { name: "woodpile", min_x: -19.0, max_x: -17.0, min_z: -0.5, max_z: 3.5 },
        Box2D { name: "gate_lane", min_x: -3.0, max_x: 3.0, min_z: -19.0, max_z: -2.0 },
    ];

    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let max = CampLevels { walls: 3, guards: 3, workshop: 3, traders: 4, gunsmith: 3 };
    let mut props = camp_upgrade_props_night(&site, max, CampNightLook { wall: WallLook::Damaged, red_smoke: true }, &cfg);
    props.push(camp_gunsmith_prop_with_config(&site, &cfg));

    let smoke = props.iter().find(|p| p.model == "camp_red_smoke").expect("red smoke missing");
    let smoke_box = Box2D {
        name: "camp_red_smoke",
        min_x: smoke.position.x - 0.6,
        max_x: smoke.position.x + 0.6,
        min_z: smoke.position.z - 0.6,
        max_z: smoke.position.z + 0.6,
    };
    assert!(smoke_box.min_x > -20.0 && smoke_box.max_x < 20.0);
    assert!(smoke_box.min_z > -20.0 && smoke_box.max_z < 20.0);

    for ex in &existing {
        assert!(!smoke_box.overlaps(ex), "red smoke overlaps existing {}", ex.name);
    }
    for p in &props {
        let (hw, hd) = match p.model.as_str() {
            "camp_workshop_3" => (3.0, 2.0),
            "camp_doctor" => (2.5, 2.0),
            "camp_mechanic" => (3.5, 2.5),
            "gunsmith_bench" => (1.25, 0.75),
            "camp_tower_metal" => (1.5, 1.5),
            "camp_floodlight" => (1.0, 1.0),
            "camp_trader_stall" => (1.6, 1.0),
            "camp_gunsmith_press" => (0.6, 0.5),
            "camp_gunsmith_rack" => (0.9, 0.45),
            "camp_gunsmith_canopy" => (1.6, 1.2),
            _ => continue,
        };
        let (ex, ez) = (
            p.yaw.cos().abs() * hw + p.yaw.sin().abs() * hd,
            p.yaw.sin().abs() * hw + p.yaw.cos().abs() * hd,
        );
        let b = Box2D {
            name: "upgrade",
            min_x: p.position.x - ex,
            max_x: p.position.x + ex,
            min_z: p.position.z - ez,
            max_z: p.position.z + ez,
        };
        assert!(!smoke_box.overlaps(&b), "red smoke overlaps {}", p.model);
    }
}

#[test]
fn wall_look_old_json_loads_defaults() {
    let text = std::fs::read_to_string(paths::repo_path("data/camp_layout.json")).expect("read camp_layout.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("parse camp_layout.json");
    let obj = value.as_object_mut().expect("camp_layout.json is an object");
    for key in ["damagedSectionEvery", "breachGapCoords", "redSmokeOffset"] {
        assert!(obj.contains_key(key), "missing key {key} in data/camp_layout.json");
        obj.remove(key);
    }
    let old = CampLayoutConfigData::from_json(&value.to_string()).expect("old JSON loads");
    let defaults = CampLayoutConfigData::default();
    assert_eq!(old.damaged_section_every, defaults.damaged_section_every);
    assert_eq!(old.breach_gap_coords, defaults.breach_gap_coords);
    assert_eq!(old.red_smoke_offset, defaults.red_smoke_offset);
}

#[test]
fn wall_look_max_level_damaged_includes_all_damaged_and_smoke() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let mut models = Vec::new();
    for wall_lvl in 1..=3 {
        let levels = CampLevels {
            walls: wall_lvl,
            guards: 3,
            workshop: 3,
            traders: 4,
            gunsmith: 3,
        };
        let look = CampNightLook { wall: WallLook::Damaged, red_smoke: true };
        for p in camp_upgrade_props_night(&site, levels, look, &cfg) {
            if !models.contains(&p.model) {
                models.push(p.model);
            }
        }
    }
    for required in [
        "camp_wall_wood_damaged",
        "camp_wall_metal_damaged",
        "camp_wall_concrete_damaged",
        "camp_red_smoke",
    ] {
        assert!(models.iter().any(|m| m == required), "missing {required} in {models:?}");
    }
}

#[test]
fn night_fix_settlement_model_follows_wall_look() {
    let cfg = CampLayoutConfigData::load_default();
    assert_eq!(cfg.settlement_model_for(WallLook::Whole), "settlement");
    assert_eq!(cfg.settlement_model_for(WallLook::Damaged), "settlement");
    assert_eq!(cfg.settlement_model_for(WallLook::Breached), "settlement_breached");
    // Old data (the two model keys missing) loads the default names
    let mut json: serde_json::Value =
        serde_json::from_str(include_str!("../../../data/camp_layout.json")).expect("camp_layout.json is JSON");
    json.as_object_mut().expect("object").remove("settlementModel");
    json.as_object_mut().expect("object").remove("breachedSettlementModel");
    let old = CampLayoutConfigData::from_json(&json.to_string()).expect("old layout must load");
    assert_eq!(old.settlement_model_for(WallLook::Breached), "settlement_breached");
    assert_eq!(old.settlement_model, cfg.settlement_model);
}
