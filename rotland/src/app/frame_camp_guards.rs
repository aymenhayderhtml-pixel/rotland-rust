//! Tower guards for the camp's guards level: one guard per guard tower, kept in step with the upgrades.
//!
//! The director owns the guard posts (`game::CampLifeDirector::set_guard_level`). This file only
//! passes the current level and the cached layout and settlement data each frame.

use game::CampLifeDirector;
use world::{CampLayoutConfigData, SettlementConfigData};

use crate::camp_npcs::CampNpcs;

/// Syncs the tower guards with `guards_level`. Returns true when the guard list changed.
pub(super) fn sync_tower_guards(
    npcs: Option<&mut CampNpcs>,
    guards_level: u8,
    layout: &CampLayoutConfigData,
    cfg: &SettlementConfigData,
) -> bool {
    npcs.is_some_and(|n| set_tower_guards(&mut n.director, guards_level, layout, cfg))
}

/// The pure part: passes the tower platform heights from the layout to the director.
pub(super) fn set_tower_guards(
    director: &mut CampLifeDirector,
    guards_level: u8,
    layout: &CampLayoutConfigData,
    cfg: &SettlementConfigData,
) -> bool {
    director.set_guard_level(guards_level, layout, cfg, layout.tower_wood_platform_y, layout.tower_metal_platform_y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use world::{CampLayoutConfigData, SettlementConfig, SettlementSite};

    fn director() -> (CampLifeDirector, CampLayoutConfigData, SettlementConfigData) {
        let site = SettlementSite::new("camp_0", Vec3::new(100.0, 5.0, -100.0), 0.0);
        let d = CampLifeDirector::from_data_dir(site, paths::repo_path("data")).expect("camp life loads");
        let layout = CampLayoutConfigData::load_default();
        let cfg = SettlementConfig::load_from_file(paths::repo_path("data/settlements.json")).expect("settlements load");
        (d, layout, cfg)
    }

    #[test]
    fn guard_wiring_sync_reports_only_real_changes() {
        let (mut d, layout, cfg) = director();
        assert!(!set_tower_guards(&mut d, 0, &layout, &cfg), "level 0 adds no tower guard");
        assert!(set_tower_guards(&mut d, 1, &layout, &cfg));
        assert!(set_tower_guards(&mut d, 3, &layout, &cfg));
        assert!(!set_tower_guards(&mut d, 3, &layout, &cfg), "same level, same list");
        assert!(set_tower_guards(&mut d, 0, &layout, &cfg), "back to no towers");
    }

    #[test]
    fn guard_wiring_sync_without_npcs_is_no_change() {
        let (_d, layout, cfg) = director();
        assert!(!sync_tower_guards(None, 3, &layout, &cfg));
    }
}
