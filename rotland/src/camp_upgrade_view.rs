//! Camp upgrade visual models and colliders (walls, gates, towers, workshop, doctor, mechanic).
//!
//! Holds the active prop instances and physics colliders for the camp's upgrade levels.
//! When levels change (upgrade finishes or save loads), rebuilds props via `world::camp_upgrade_props`
//! and updates colliders in `PhysicsWorld`.

#[path = "camp_upgrade_view/cli_levels.rs"]
mod cli_levels;
#[path = "camp_upgrade_view/view.rs"]
mod view;

pub use cli_levels::{override_levels, parse_camp_levels};
#[cfg(test)]
pub use cli_levels::set_override_levels;
pub use view::CampUpgradeView;

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use physics::PhysicsWorld;
    use world::{CampLevels, CampNightLook, SettlementSite};

    fn dummy_site() -> SettlementSite {
        SettlementSite::new("camp_0", Vec3::new(100.0, 5.0, -100.0), 0.0)
    }

    #[test]
    fn test_level_0_has_no_props() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let changed = view.sync_props(&site, CampLevels::default());
        assert!(changed);
        // Level 0 has no upgrade props; only the two pens stand there (R59-08)
        assert!(
            view.props().iter().all(|p| p.model == "camp_stable" || p.model == "camp_kennel"),
            "level 0 must have no upgrade props"
        );
        assert_eq!(view.current_levels(), Some(CampLevels::default()));
    }

    #[test]
    fn test_level_change_produces_new_list() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();

        // Level 0 -> only the two pens (R59-08)
        view.sync_props(&site, CampLevels::default());
        assert_eq!(view.props().len(), 2);

        // Level 1 walls -> generates walls + gate
        let lvl1 = CampLevels {
            walls: 1,
            ..Default::default()
        };
        let changed = view.sync_props(&site, lvl1);
        assert!(changed);
        assert!(!view.props().is_empty());
        let count_lvl1 = view.props().len();
        assert_eq!(view.current_levels(), Some(lvl1));

        // Level 2 with guards and workshop -> different props list
        let lvl2 = CampLevels {
            walls: 2,
            guards: 1,
            workshop: 1,
            traders: 2,
            gunsmith: 0,
        };
        let changed2 = view.sync_props(&site, lvl2);
        assert!(changed2);
        assert_ne!(view.props().len(), count_lvl1);
        assert_eq!(view.current_levels(), Some(lvl2));
    }

    #[test]
    fn test_same_levels_produce_no_rebuild() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();

        let lvl = CampLevels {
            walls: 1,
            guards: 1,
            workshop: 0,
            traders: 0,
            gunsmith: 0,
        };
        let changed1 = view.sync_props(&site, lvl);
        assert!(changed1);
        let ptr1 = view.props().as_ptr();

        let changed2 = view.sync_props(&site, lvl);
        assert!(!changed2);
        let ptr2 = view.props().as_ptr();
        assert_eq!(ptr1, ptr2, "props slice should not be reallocated");
    }

    #[test]
    fn test_sync_colliders_and_clear() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let mut physics = PhysicsWorld::new();

        let cube = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 2.0, -1.0],
            [-1.0, 2.0, -1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
            [-1.0, 2.0, 1.0],
        ];

        let lvl = CampLevels {
            walls: 1,
            ..Default::default()
        };
        view.sync_props(&site, lvl);
        view.sync_colliders(&mut physics, |_| vec![cube.clone()]);
        assert_eq!(view.colliders().len(), view.props().len());

        view.clear_colliders(&mut physics);
        assert_eq!(view.colliders().len(), 0);
    }

    #[test]
    fn camp_pose_levels_max_word() {
        let max = parse_camp_levels("Max").expect("max parses");
        assert_eq!(parse_camp_levels(" max "), Some(max));
        let cfg = game::camp_upgrades::CampUpgradesConfig::load_default().expect("camp config loads");
        use game::camp_upgrades::UpgradeLine;
        assert_eq!(max.walls, cfg.max_level(UpgradeLine::Walls));
        assert_eq!(max.guards, cfg.max_level(UpgradeLine::Guards));
        assert_eq!(max.workshop, cfg.max_level(UpgradeLine::Workshop));
        assert_eq!(max.traders, cfg.max_level(UpgradeLine::Traders));
        assert_eq!(max.gunsmith, cfg.max_level(UpgradeLine::Gunsmith));
        assert!(parse_camp_levels("maximum").is_none());
    }

    #[test]
    fn test_parse_camp_levels() {
        assert_eq!(
            parse_camp_levels("1,2,3,4"),
            Some(CampLevels {
                walls: 1,
                guards: 2,
                workshop: 3,
                traders: 4,
                gunsmith: 0,
            })
        );
        assert_eq!(
            parse_camp_levels("0, 1, 0, 2"),
            Some(CampLevels {
                walls: 0,
                guards: 1,
                workshop: 0,
                traders: 2,
                gunsmith: 0,
            })
        );
        assert_eq!(
            parse_camp_levels("1,2,3,4,2"),
            Some(CampLevels {
                walls: 1,
                guards: 2,
                workshop: 3,
                traders: 4,
                gunsmith: 2,
            })
        );
        assert_eq!(parse_camp_levels("invalid"), None);
        assert_eq!(parse_camp_levels("1,2,3"), None);
        assert_eq!(parse_camp_levels("1,2,3,4,5,6"), None);

        set_override_levels(parse_camp_levels("3,2,1,0"));
        assert_eq!(
            override_levels(),
            Some(CampLevels {
                walls: 3,
                guards: 2,
                workshop: 1,
                traders: 0,
                gunsmith: 0,
            })
        );
        set_override_levels(None);
    }

    #[test]
    fn night_look_wiring_sync_caches_levels_and_look() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let damaged = CampNightLook { wall: world::WallLook::Damaged, red_smoke: false };
        assert!(view.sync_props_night(&site, lvl, damaged));
        assert!(!view.sync_props_night(&site, lvl, damaged));
        let breached = CampNightLook { wall: world::WallLook::Breached, red_smoke: false };
        assert!(view.sync_props_night(&site, lvl, breached));
    }

    #[test]
    fn night_look_wiring_breached_has_fewer_props_than_whole() {
        let site = dummy_site();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let mut view = CampUpgradeView::new();
        view.sync_props_night(&site, lvl, CampNightLook::default());
        let whole_count = view.props().len();
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Breached, red_smoke: false });
        assert!(view.props().len() < whole_count);
    }

    #[test]
    fn pen_wiring_level_zero_has_both_pens_with_colliders() {
        let site = dummy_site();
        let mut view = CampUpgradeView::new();
        view.sync_props(&site, CampLevels::default());
        for model in ["camp_stable", "camp_kennel"] {
            assert_eq!(view.props().iter().filter(|p| p.model == model).count(), 1, "{model} at level 0");
        }
        let cube = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 2.0, -1.0],
            [-1.0, 2.0, -1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 2.0, 1.0],
            [-1.0, 2.0, 1.0],
        ];
        let mut physics = PhysicsWorld::new();
        view.sync_colliders(&mut physics, |_| vec![cube.clone()]);
        assert_eq!(view.colliders().len(), view.props().len(), "the pens collide like the walls");
    }

    #[test]
    fn night_look_wiring_red_smoke_adds_one_prop() {
        let site = dummy_site();
        let lvl = CampLevels { walls: 1, ..Default::default() };
        let mut view = CampUpgradeView::new();
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Whole, red_smoke: false });
        assert_eq!(view.props().iter().filter(|p| p.model == "camp_red_smoke").count(), 0);
        view.sync_props_night(&site, lvl, CampNightLook { wall: world::WallLook::Whole, red_smoke: true });
        assert_eq!(view.props().iter().filter(|p| p.model == "camp_red_smoke").count(), 1);
    }
}
