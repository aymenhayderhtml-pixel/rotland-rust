//! Guard tower posts for each guard upgrade level (pure, no world state).
//!
//! The tower corner rule (which corners get a tower at each level) is copied from
//! `world/src/camp_layout/buildings.rs` `place_towers`. The world crate is not changed here.

use glam::Vec3;
use world::{CampLayoutConfigData, SettlementSite};

/// Id prefix of the guards that stand on the guard towers (ground guards keep `npc_guard_1/2`).
pub const TOWER_GUARD_PREFIX: &str = "npc_guard_tower_";

/// Corner indices that hold a guard tower at this guard level (level 0 has none).
// Same fallbacks as world `place_towers`: level 1 and 2 use "1" or [1], level 3+ uses "3" or [1, 3].
pub fn tower_indices_for_level(layout: &CampLayoutConfigData, guards_level: u8) -> Vec<usize> {
    let (key, fallback): (&str, Vec<usize>) = match guards_level {
        0 => return Vec::new(),
        1 => ("1", vec![1]),
        2 => ("2", vec![1]),
        _ => ("3", vec![1, 3]),
    };
    layout
        .guard_tower_corners
        .get(key)
        .cloned()
        .unwrap_or(fallback)
}

/// Position (feet) and yaw of each tower guard at this guard level.
// The guard stands on the tower platform: metal height at level 3+, wood height below.
pub fn tower_guard_positions(
    site: &SettlementSite,
    layout: &CampLayoutConfigData,
    guards_level: u8,
    wood_y: f32,
    metal_y: f32,
) -> Vec<(Vec3, f32)> {
    let y = if guards_level >= 3 { metal_y } else { wood_y };
    let mut out = Vec::new();
    for idx in tower_indices_for_level(layout, guards_level) {
        let Some(corner) = layout.tower_corners.get(idx) else {
            continue;
        };
        let pos = site.center + site.local(corner.x, y, corner.z);
        let yaw = site.yaw + corner.yaw;
        out.push((pos, yaw));
    }
    out
}

/// True when an NPC id belongs to a guard tower.
pub fn is_tower_guard_id(id: &str) -> bool {
    id.starts_with(TOWER_GUARD_PREFIX)
}
