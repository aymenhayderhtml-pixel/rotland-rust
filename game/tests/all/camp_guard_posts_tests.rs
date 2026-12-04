//! Tests for guard tower posts per guard level (R57-02, game_camp/src/camp/guard_posts.rs).

use glam::Vec3;
use game::camp::guard_posts::{tower_guard_positions, tower_indices_for_level, TOWER_GUARD_PREFIX};
use game::camp::{CampLifeConfig, CampLifeDirector, SettlementNpc};
use game::camp_upgrades::CampUpgradesConfig;
use world::{CampLayoutConfigData, SettlementConfig, SettlementConfigData, SettlementSite};

const WOOD_Y: f32 = 6.0;
const METAL_Y: f32 = 7.0;

fn load_layout() -> CampLayoutConfigData {
    CampLayoutConfigData::load_from_file(paths::repo_path("data/camp_layout.json"))
        .expect("data/camp_layout.json must load")
}

fn load_settlement() -> SettlementConfigData {
    SettlementConfig::load_from_file(paths::repo_path("data/settlements.json"))
        .expect("data/settlements.json must load")
}

fn test_site() -> SettlementSite {
    SettlementSite::new("camp_guard_test", Vec3::new(120.0, 0.0, -40.0), 0.7)
}

fn new_director(site: SettlementSite, cfg: &SettlementConfigData) -> CampLifeDirector {
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");
    CampLifeDirector::new(site, data, cfg)
}

fn guard_npcs(d: &CampLifeDirector) -> Vec<&SettlementNpc> {
    d.fixed_npcs().iter().filter(|n| n.role == "guard").collect()
}

fn tower_npcs(d: &CampLifeDirector) -> Vec<&SettlementNpc> {
    d.fixed_npcs()
        .iter()
        .filter(|n| n.id.starts_with(TOWER_GUARD_PREFIX))
        .collect()
}

fn ground_positions(d: &CampLifeDirector) -> Vec<(String, Vec3)> {
    d.fixed_npcs()
        .iter()
        .filter(|n| n.id == "npc_guard_1" || n.id == "npc_guard_2")
        .map(|n| (n.id.clone(), n.position))
        .collect()
}

#[test]
fn camp_guard_posts_total_matches_guard_count() {
    let upgrades = CampUpgradesConfig::load_default().expect("data/camp_upgrades.json must load");
    let layout = load_layout();
    let cfg = load_settlement();
    let mut d = new_director(test_site(), &cfg);
    for level in 0u8..=3 {
        d.set_guard_level(level, &layout, &cfg, WOOD_Y, METAL_Y);
        let expected = upgrades.guards[level as usize].guard_count as usize;
        assert_eq!(guard_npcs(&d).len(), expected, "guard count at level {level}");
        assert_eq!(d.guards().len(), expected, "SettlementGuard count at level {level}");
    }
}

#[test]
fn camp_guard_posts_level_0_has_no_tower_guard() {
    let layout = load_layout();
    let cfg = load_settlement();
    let mut d = new_director(test_site(), &cfg);
    assert!(!d.set_guard_level(0, &layout, &cfg, WOOD_Y, METAL_Y));
    assert!(tower_npcs(&d).is_empty());
    assert!(tower_indices_for_level(&layout, 0).is_empty());
}

#[test]
fn camp_guard_posts_level_1_and_2_use_corner_1() {
    let layout = load_layout();
    let cfg = load_settlement();
    let site = test_site();
    let mut d = new_director(site.clone(), &cfg);
    for level in [1u8, 2] {
        d.set_guard_level(level, &layout, &cfg, WOOD_Y, METAL_Y);
        let towers = tower_npcs(&d);
        assert_eq!(towers.len(), 1, "one tower guard at level {level}");
        let corner = &layout.tower_corners[1];
        let expected = site.center + site.local(corner.x, WOOD_Y, corner.z);
        assert!(towers[0].position.distance(expected) < 0.001, "level {level} position");
    }
}

#[test]
fn camp_guard_posts_level_3_uses_corners_1_and_3() {
    let layout = load_layout();
    let cfg = load_settlement();
    let site = test_site();
    let mut d = new_director(site.clone(), &cfg);
    d.set_guard_level(3, &layout, &cfg, WOOD_Y, METAL_Y);
    let towers = tower_npcs(&d);
    assert_eq!(towers.len(), 2);
    for (npc, idx) in towers.iter().zip([1usize, 3]) {
        let corner = &layout.tower_corners[idx];
        let expected = site.center + site.local(corner.x, METAL_Y, corner.z);
        assert!(npc.position.distance(expected) < 0.001, "corner {idx} position");
    }
}

#[test]
fn camp_guard_posts_tower_guard_height_follows_tower_level() {
    let layout = load_layout();
    let cfg = load_settlement();
    let site = test_site();
    let mut d = new_director(site.clone(), &cfg);
    for (level, want_y) in [(1u8, WOOD_Y), (2, WOOD_Y), (3, METAL_Y)] {
        d.set_guard_level(level, &layout, &cfg, WOOD_Y, METAL_Y);
        let expected_y = site.local(0.0, want_y, 0.0).y;
        for npc in tower_npcs(&d) {
            assert!((npc.position.y - expected_y).abs() < 0.001, "level {level} height");
        }
    }
}

#[test]
fn camp_guard_posts_ground_guards_never_move() {
    let layout = load_layout();
    let cfg = load_settlement();
    let mut d = new_director(test_site(), &cfg);
    let before = ground_positions(&d);
    assert_eq!(before.len(), 2);
    for level in [1u8, 3, 2, 0, 3] {
        d.set_guard_level(level, &layout, &cfg, WOOD_Y, METAL_Y);
        assert_eq!(ground_positions(&d), before, "ground guards at level {level}");
    }
}

#[test]
fn camp_guard_posts_downgrade_removes_tower_guards() {
    let layout = load_layout();
    let cfg = load_settlement();
    let mut d = new_director(test_site(), &cfg);
    d.set_guard_level(3, &layout, &cfg, WOOD_Y, METAL_Y);
    assert_eq!(tower_npcs(&d).len(), 2);
    d.set_guard_level(1, &layout, &cfg, WOOD_Y, METAL_Y);
    assert_eq!(tower_npcs(&d).len(), 1);
    assert_eq!(d.guards().len(), 3);
    d.set_guard_level(0, &layout, &cfg, WOOD_Y, METAL_Y);
    assert!(tower_npcs(&d).is_empty());
    assert_eq!(d.guards().len(), 2);
    assert!(d.guards().iter().all(|g| !g.id.starts_with(TOWER_GUARD_PREFIX)));
}

#[test]
fn camp_guard_posts_same_level_twice_is_noop() {
    let layout = load_layout();
    let cfg = load_settlement();
    let mut d = new_director(test_site(), &cfg);
    assert!(d.set_guard_level(2, &layout, &cfg, WOOD_Y, METAL_Y));
    assert!(!d.set_guard_level(2, &layout, &cfg, WOOD_Y, METAL_Y));
    assert_eq!(d.guards().len(), 3);
}

#[test]
fn camp_guard_posts_yaw_finite_and_near_camp() {
    let layout = load_layout();
    let cfg = load_settlement();
    let site = test_site();
    let mut d = new_director(site.clone(), &cfg);
    d.set_guard_level(3, &layout, &cfg, WOOD_Y, METAL_Y);
    for npc in tower_npcs(&d) {
        assert!(npc.yaw.is_finite());
        let flat = Vec3::new(npc.position.x - site.center.x, 0.0, npc.position.z - site.center.z);
        assert!(flat.length() < 25.0, "tower guard within 25 m of camp centre");
    }
    for g in d.guards() {
        assert!(g.yaw.is_finite());
    }
}

#[test]
fn camp_guard_posts_positions_helper_skips_bad_index() {
    let mut layout = load_layout();
    layout.guard_tower_corners.insert("3".to_string(), vec![1, 99]);
    let posts = tower_guard_positions(&test_site(), &layout, 3, WOOD_Y, METAL_Y);
    assert_eq!(posts.len(), 1);
}

#[test]
fn camp_guard_posts_layout_defaults_keep_corner_1() {
    let layout = CampLayoutConfigData::default();
    assert_eq!(tower_indices_for_level(&layout, 1), vec![1]);
    assert_eq!(tower_indices_for_level(&layout, 2), vec![1]);
    assert_eq!(tower_indices_for_level(&layout, 3), vec![1, 3]);
}
