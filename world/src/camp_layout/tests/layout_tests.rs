use std::f32::consts::{FRAC_PI_2, PI};

use glam::Vec3;

use crate::camp_layout::{camp_upgrade_props, wall_section_count, CampLayoutConfigData, CampLevels};
use crate::settlement::SettlementSite;

#[test]
fn camp_layout_level_0_empty() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let props = camp_upgrade_props(&site, CampLevels::default());
    assert!(props.is_empty(), "level 0 should yield empty props");
}

#[test]
fn camp_layout_wall_ring_closed_except_gate_gap() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    let levels = CampLevels {
        walls: 1,
        guards: 0,
        workshop: 0,
        traders: 0,
        gunsmith: 0,
    };
    let props = camp_upgrade_props(&site, levels);

    let gate = props
        .iter()
        .find(|p| p.model == "camp_gate_wood")
        .expect("gate prop missing");
    assert!(gate.position.x.abs() < 1e-4);
    assert!((gate.position.z - (-20.0)).abs() < 1e-4);
    assert!((gate.yaw - 0.0).abs() < 1e-4);

    let north_walls: Vec<_> = props
        .iter()
        .filter(|p| (p.position.z - (-20.0)).abs() < 1e-4 && p.model == "camp_wall_wood")
        .collect();
    assert_eq!(north_walls.len(), 8);
    for w in &north_walls {
        assert!(w.position.x.abs() >= 4.0 - 1e-4, "wall inside gate opening");
    }

    let south_walls: Vec<_> = props
        .iter()
        .filter(|p| (p.position.z - 20.0).abs() < 1e-4)
        .collect();
    assert_eq!(south_walls.len(), 10);
    for w in &south_walls {
        assert_eq!(w.model, "camp_wall_wood");
        assert!((w.yaw - PI).abs() < 1e-4);
    }

    let east_walls: Vec<_> = props
        .iter()
        .filter(|p| (p.position.x - 20.0).abs() < 1e-4)
        .collect();
    assert_eq!(east_walls.len(), 10);
    for w in &east_walls {
        assert_eq!(w.model, "camp_wall_wood");
        assert!((w.yaw - (-FRAC_PI_2)).abs() < 1e-4);
    }

    let west_walls: Vec<_> = props
        .iter()
        .filter(|p| (p.position.x - (-20.0)).abs() < 1e-4)
        .collect();
    assert_eq!(west_walls.len(), 10);
    for w in &west_walls {
        assert_eq!(w.model, "camp_wall_wood");
        assert!((w.yaw - FRAC_PI_2).abs() < 1e-4);
    }
}

#[test]
fn camp_layout_section_count_matches_perimeter() {
    let cfg = CampLayoutConfigData::load_default();
    let perimeter = 8.0 * cfg.wall_radius;
    let total_4m_sections = (perimeter / cfg.wall_section_length).round() as usize;
    let gate_equiv_sections = (cfg.gate_width / cfg.wall_section_length).round() as usize;
    let expected_walls = total_4m_sections - gate_equiv_sections;

    assert_eq!(
        wall_section_count(cfg.wall_radius, cfg.wall_section_length, cfg.gate_width),
        expected_walls
    );

    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);
    for lvl in 1..=3 {
        let levels = CampLevels {
            walls: lvl,
            guards: 0,
            workshop: 0,
            traders: 0,
            gunsmith: 0,
        };
        let props = camp_upgrade_props(&site, levels);
        let walls: Vec<_> = props.iter().filter(|p| p.model.starts_with("camp_wall_")).collect();
        let gates: Vec<_> = props.iter().filter(|p| p.model.starts_with("camp_gate_")).collect();
        assert_eq!(walls.len(), expected_walls, "wall section count mismatch at level {lvl}");
        assert_eq!(gates.len(), 1, "gate count mismatch at level {lvl}");

        let covered = walls.len() as f32 * cfg.wall_section_length + cfg.gate_width;
        assert!((covered - perimeter).abs() < 1e-4, "total length covered does not match perimeter");
    }
}

#[test]
fn camp_layout_towers_at_right_corners_per_level() {
    let site = SettlementSite::new("camp_test", Vec3::ZERO, 0.0);

    let props0 = camp_upgrade_props(&site, CampLevels { guards: 0, ..Default::default() });
    assert!(props0.iter().all(|p| !p.model.contains("tower")));

    let props1 = camp_upgrade_props(&site, CampLevels { guards: 1, ..Default::default() });
    let towers1: Vec<_> = props1.iter().filter(|p| p.model.contains("tower")).collect();
    assert_eq!(towers1.len(), 1);
    assert_eq!(towers1[0].model, "camp_tower_wood");
    assert!((towers1[0].position.x - 17.5).abs() < 1e-4);
    assert!((towers1[0].position.z - (-17.5)).abs() < 1e-4);

    let props2 = camp_upgrade_props(&site, CampLevels { guards: 2, ..Default::default() });
    let towers2: Vec<_> = props2.iter().filter(|p| p.model.contains("tower")).collect();
    assert_eq!(towers2.len(), 1);
    assert_eq!(towers2[0].model, "camp_tower_wood");
    assert_eq!(towers2[0].position, towers1[0].position);

    let props3 = camp_upgrade_props(&site, CampLevels { guards: 3, ..Default::default() });
    let towers3: Vec<_> = props3.iter().filter(|p| p.model.contains("tower")).collect();
    assert_eq!(towers3.len(), 2);
    for t in &towers3 {
        assert_eq!(t.model, "camp_tower_metal");
    }
    let ne = towers3.iter().find(|t| (t.position.x - 17.5).abs() < 1e-4 && (t.position.z - (-17.5)).abs() < 1e-4);
    let sw = towers3.iter().find(|t| (t.position.x - (-17.5)).abs() < 1e-4 && (t.position.z - 17.5).abs() < 1e-4);
    assert!(ne.is_some(), "missing NE tower");
    assert!(sw.is_some(), "missing SW tower");
}

#[test]
fn camp_layout_yaw_rotates_everything() {
    let site0 = SettlementSite::new("c0", Vec3::new(100.0, 50.0, 200.0), 0.0);
    let site_rot = SettlementSite::new("cr", Vec3::new(100.0, 50.0, 200.0), FRAC_PI_2);
    let levels = CampLevels {
        walls: 2,
        guards: 3,
        workshop: 2,
        traders: 3,
        gunsmith: 0,
    };

    let p0 = camp_upgrade_props(&site0, levels);
    let pr = camp_upgrade_props(&site_rot, levels);

    assert_eq!(p0.len(), pr.len());
    for (a, b) in p0.iter().zip(pr.iter()) {
        assert_eq!(a.model, b.model);

        let local_a = a.position - site0.center;
        let local_b = b.position - site_rot.center;

        assert!((local_b.x - local_a.z).abs() < 1e-3, "model {} pos.x rotation failed", a.model);
        assert!((local_b.z - (-local_a.x)).abs() < 1e-3, "model {} pos.z rotation failed", a.model);

        let diff = (b.yaw - a.yaw - FRAC_PI_2).rem_euclid(2.0 * PI);
        assert!(
            diff.abs() < 1e-3 || (diff - 2.0 * PI).abs() < 1e-3,
            "model {} yaw rotation failed",
            a.model
        );
    }
}
