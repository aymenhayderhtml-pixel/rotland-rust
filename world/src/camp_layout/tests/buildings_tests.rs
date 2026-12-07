use std::f32::consts::FRAC_PI_2;

use glam::Vec3;

use crate::camp_layout::buildings::camp_gunsmith_prop_with_config;
use crate::camp_layout::{camp_upgrade_props, camp_upgrade_props_with_config, CampLayoutConfigData, CampLevels, TowerCorner};
use crate::settlement::SettlementSite;

#[test]
fn camp_layout_workshop_tiers() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    for (lvl, expected_model) in [(1, "camp_workshop_1"), (2, "camp_workshop_2"), (3, "camp_workshop_3")] {
        let props = camp_upgrade_props(&site, CampLevels { workshop: lvl, ..Default::default() });
        assert_eq!(props.len(), 1);
        assert_eq!(props[0].model, expected_model);
    }
}

#[test]
fn camp_layout_trader_tiers() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let count = |props: &[crate::scatter::PropInstance], m: &str| props.iter().filter(|p| p.model == m).count();

    let p0 = camp_upgrade_props(&site, CampLevels { traders: 0, ..Default::default() });
    assert!(p0.is_empty());

    let p1 = camp_upgrade_props(&site, CampLevels { traders: 1, ..Default::default() });
    assert_eq!(p1.len(), 1);
    assert_eq!(p1[0].model, "camp_trader_stall");

    let p2 = camp_upgrade_props(&site, CampLevels { traders: 2, ..Default::default() });
    assert_eq!(count(&p2, "camp_doctor"), 1);
    assert_eq!(count(&p2, "camp_mechanic"), 0);
    assert_eq!(count(&p2, "camp_trader_stall"), 1);

    let p3 = camp_upgrade_props(&site, CampLevels { traders: 3, ..Default::default() });
    assert_eq!(count(&p3, "camp_doctor"), 1);
    assert_eq!(count(&p3, "camp_mechanic"), 1);
    assert_eq!(count(&p3, "camp_trader_stall"), 1);

    let p4 = camp_upgrade_props(&site, CampLevels { traders: 4, ..Default::default() });
    assert_eq!(count(&p4, "camp_trader_stall"), 2);
    assert_eq!(count(&p4, "camp_doctor"), 1);
    assert_eq!(count(&p4, "camp_mechanic"), 1);
}

#[test]
fn camp_layout_config_loading() {
    let path = paths::repo_path("data/camp_layout.json");
    let loaded = CampLayoutConfigData::load_from_file(&path).expect("failed to load from file");
    assert_eq!(loaded.wall_radius, 20.0);

    let json = std::fs::read_to_string(&path).expect("failed to read json");
    let from_str = CampLayoutConfigData::from_json(&json).expect("failed to parse json");
    assert_eq!(from_str.wall_radius, 20.0);

    let default_cfg = CampLayoutConfigData::load_default();
    assert_eq!(default_cfg.wall_radius, 20.0);

    let corner = TowerCorner { x: 10.0, z: 20.0, yaw: 0.0 };
    assert_eq!(corner.x, 10.0);

    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let custom_props = camp_upgrade_props_with_config(&site, CampLevels::default(), &loaded);
    assert!(custom_props.is_empty());
}

#[test]
fn camp_layout_gunsmith_bench_placed_and_rotates() {
    let cfg = CampLayoutConfigData::load_from_file(paths::repo_path("data/camp_layout.json"))
        .expect("data/camp_layout.json must load");
    let site0 = SettlementSite::new("camp_0", Vec3::new(100.0, 50.0, 200.0), 0.0);
    let bench0 = camp_gunsmith_prop_with_config(&site0, &cfg);
    assert_eq!(bench0.model, "gunsmith_bench");
    assert!((bench0.position.x - (100.0 + cfg.gunsmith_offset[0])).abs() < 1e-4);
    assert!((bench0.position.z - (200.0 + cfg.gunsmith_offset[1])).abs() < 1e-4);

    let site_rot = SettlementSite::new("camp_r", Vec3::new(100.0, 50.0, 200.0), FRAC_PI_2);
    let bench_r = camp_gunsmith_prop_with_config(&site_rot, &cfg);
    let local0 = bench0.position - site0.center;
    let local_r = bench_r.position - site_rot.center;
    assert!((local_r.x - local0.z).abs() < 1e-3);
    assert!((local_r.z - (-local0.x)).abs() < 1e-3);
    assert!((bench_r.yaw - (bench0.yaw + FRAC_PI_2)).abs() < 1e-4);
}
