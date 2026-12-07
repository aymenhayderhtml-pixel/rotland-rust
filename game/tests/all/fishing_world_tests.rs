//! fishing world tests.

use crate::fishing_tests_common::*;

#[test]
fn can_fish_at_water() {
    let lake_cfg = world::LakeConfigData::load_from_file(repo_path("data/lake.json"))
        .unwrap_or_default();
    // new: DECISIONS 2026-11-23
    let seed = 42;
    let lake = world::LakeLayout::generate(seed, glam::Vec2::ZERO, None, &lake_cfg, |_| 0.0);
    // data: fishing.json maxWaterDistance
    let max_dist = 3.0;

    // Shore point facing toward lake center: can fish
    if let Some(&shore_pt) = lake.shore.first() {
        let to_center = (lake.center - shore_pt).normalize();
        let yaw = (-to_center.x).atan2(-to_center.y);
        let player_pos = Vec3::new(shore_pt.x, lake.water_level, shore_pt.y);
        assert!(can_fish_at(player_pos, yaw, &lake, max_dist));

        // Facing away from lake: cannot fish
        let opposite_yaw = yaw + std::f32::consts::PI;
        assert!(!can_fish_at(player_pos, opposite_yaw, &lake, max_dist));
    }

    // Swimming in deep water (lake center, not on dock): cannot fish
    let center_pos = Vec3::new(lake.center.x, lake.water_level, lake.center.y);
    assert!(!can_fish_at(center_pos, 0.0, &lake, max_dist));

    // Far away on land: cannot fish
    // new: DECISIONS 2026-11-23
    let far_land = Vec3::new(10000.0, 0.0, 10000.0);
    assert!(!can_fish_at(far_land, 0.0, &lake, max_dist));
}
