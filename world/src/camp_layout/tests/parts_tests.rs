use std::f32::consts::FRAC_PI_2;

use glam::Vec3;

use crate::camp_layout::buildings::camp_gunsmith_prop_with_config;
use crate::camp_layout::{camp_upgrade_props, camp_upgrade_props_with_config, CampLayoutConfigData, CampLevels};
use crate::settlement::SettlementSite;

fn camp_parts_count(props: &[crate::scatter::PropInstance], model: &str) -> usize {
    props.iter().filter(|p| p.model == model).count()
}

#[test]
fn camp_parts_floodlights_only_at_guards_level_3() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    for lvl in 0..=2 {
        let props = camp_upgrade_props(&site, CampLevels { guards: lvl, ..Default::default() });
        assert_eq!(camp_parts_count(&props, "camp_floodlight"), 0, "floodlight at guards {lvl}");
    }
    let props3 = camp_upgrade_props(&site, CampLevels { guards: 3, ..Default::default() });
    assert_eq!(camp_parts_count(&props3, "camp_floodlight"), 2);
    let flood: Vec<_> = props3.iter().filter(|p| p.model == "camp_floodlight").collect();
    let has = |x: f32, z: f32| {
        flood
            .iter()
            .any(|p| (p.position.x - x).abs() < 1e-4 && (p.position.z - z).abs() < 1e-4)
    };
    assert!(has(-17.5, -17.5), "missing floodlight at corner 0");
    assert!(has(17.5, 17.5), "missing floodlight at corner 2");
    assert_eq!(camp_parts_count(&props3, "camp_tower_metal"), 2, "towers stay at corners 1 and 3");
}

#[test]
fn camp_parts_gunsmith_parts_stack_per_level() {
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let parts = |lvl: u8| {
        let props = camp_upgrade_props_with_config(&site, CampLevels { gunsmith: lvl, ..Default::default() }, &cfg);
        (
            camp_parts_count(&props, "camp_gunsmith_press"),
            camp_parts_count(&props, "camp_gunsmith_rack"),
            camp_parts_count(&props, "camp_gunsmith_canopy"),
        )
    };
    assert_eq!(parts(0), (0, 0, 0));
    assert_eq!(parts(1), (1, 0, 0));
    assert_eq!(parts(2), (1, 1, 0));
    assert_eq!(parts(3), (1, 1, 1));
    let bench = camp_gunsmith_prop_with_config(&site, &cfg);
    assert_eq!(bench.model, "gunsmith_bench", "bench is always placed by its own call");
}

#[test]
fn camp_parts_wall_tiers_use_own_models() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    for (lvl, model) in [(1, "camp_wall_wood"), (2, "camp_wall_metal"), (3, "camp_wall_concrete")] {
        let props = camp_upgrade_props(&site, CampLevels { walls: lvl, ..Default::default() });
        let walls: Vec<_> = props.iter().filter(|p| p.model.starts_with("camp_wall_")).collect();
        assert!(!walls.is_empty(), "no walls at level {lvl}");
        assert!(walls.iter().all(|p| p.model == model), "wrong wall model at level {lvl}");
    }
}

#[test]
fn camp_parts_max_level_models_are_known() {
    const KNOWN: [&str; 19] = [
        "camp_wall_wood", "camp_wall_metal", "camp_wall_concrete",
        "camp_gate_wood", "camp_gate_metal", "camp_gate_concrete",
        "camp_tower_wood", "camp_tower_metal",
        "camp_workshop_1", "camp_workshop_2", "camp_workshop_3",
        "camp_doctor", "camp_mechanic",
        "camp_floodlight", "camp_trader_stall",
        "camp_gunsmith_press", "camp_gunsmith_rack", "camp_gunsmith_canopy",
        "gunsmith_bench",
    ];
    let cfg = CampLayoutConfigData::load_default();
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let max = CampLevels { walls: 3, guards: 3, workshop: 3, traders: 4, gunsmith: 3 };
    let mut props = camp_upgrade_props_with_config(&site, max, &cfg);
    props.push(camp_gunsmith_prop_with_config(&site, &cfg));
    for p in &props {
        assert!(KNOWN.contains(&p.model.as_str()), "unknown model {}", p.model);
    }
}

#[test]
fn camp_parts_platform_heights_default_and_old_json_loads() {
    let cfg = CampLayoutConfigData::default();
    assert_eq!(cfg.tower_wood_platform_y, 6.0);
    assert_eq!(cfg.tower_metal_platform_y, 7.0);
    assert_eq!(cfg.floodlight_corners, vec![0, 2]);

    let text = std::fs::read_to_string(paths::repo_path("data/camp_layout.json")).expect("read camp_layout.json");
    let mut value: serde_json::Value = serde_json::from_str(&text).expect("parse camp_layout.json");
    let obj = value.as_object_mut().expect("camp_layout.json is an object");
    for key in [
        "towerWoodPlatformY", "towerMetalPlatformY", "floodlightCorners", "floodlightLens", "floodlightLensSpacing",
        "traderStallOffset", "traderStallYaw", "secondStallOffset", "secondStallYaw",
        "gunsmithPressOffset", "gunsmithPressYaw", "gunsmithRackOffset", "gunsmithRackYaw",
        "gunsmithCanopyOffset", "gunsmithCanopyYaw",
    ] {
        obj.remove(key);
    }
    let old = CampLayoutConfigData::from_json(&value.to_string()).expect("old JSON without new keys loads");
    assert_eq!(old.tower_wood_platform_y, 6.0);
    assert_eq!(old.tower_metal_platform_y, 7.0);
    assert_eq!(old.trader_stall_offset, [-9.5, -11.5]);
    assert_eq!(old.gunsmith_canopy_offset, [-15.5, -7.5]);
    assert!((old.gunsmith_rack_yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-6);
}

#[test]
fn camp_parts_new_offsets_from_data_match_defaults() {
    let loaded = CampLayoutConfigData::load_default();
    let defaults = CampLayoutConfigData::default();
    assert_eq!(loaded.trader_stall_offset, defaults.trader_stall_offset);
    assert_eq!(loaded.second_stall_offset, defaults.second_stall_offset);
    assert_eq!(loaded.gunsmith_press_offset, defaults.gunsmith_press_offset);
    assert_eq!(loaded.gunsmith_rack_offset, defaults.gunsmith_rack_offset);
    assert_eq!(loaded.floodlight_lens, defaults.floodlight_lens);
    assert_eq!(loaded.floodlight_lens_spacing, defaults.floodlight_lens_spacing);
    assert_eq!(loaded.floodlight_corners, defaults.floodlight_corners);
}

#[test]
fn camp_fix_gunsmith_rack_back_against_west_wall() {
    let cfg = CampLayoutConfigData::load_default();
    assert_eq!(cfg.gunsmith_rack_offset, [-19.2, -10.5]);
    assert!((cfg.gunsmith_rack_yaw + FRAC_PI_2).abs() < 1e-5, "rack faces into camp (yaw -PI/2)");
    // Turned 90 degrees the rack is 0.45 m deep along x: its back edge stays inside the wall at x = -20.
    let back_edge = cfg.gunsmith_rack_offset[0] - 0.45;
    assert!(back_edge > -20.0 && back_edge < -19.5, "rack back edge at {back_edge}");
}
