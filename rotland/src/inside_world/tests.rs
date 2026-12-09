//! Tests that the mine is entry #1 and its entry matches the mine's own numbers (V10 W3).

use glam::Vec3;
use world::mine::{MineConfig, MineSite};

use super::mine::MINE_INSIDE_ID;
use super::*;

#[test]
fn the_mine_entry_matches_the_mine_numbers() {
    let game = crate::mine::MineGame::load().expect("data/mine.json game");
    let cfg = MineConfig::load().expect("data/mine.json");
    let site = MineSite { origin: Vec3::ZERO, yaw: 0.0 };
    let inside = mine_inside(&cfg, site, 1234).expect("the mine inside world");
    assert_eq!(inside.def.id, MINE_INSIDE_ID);
    assert_eq!(inside.def.outside_parts, game.outside_parts);
    assert_eq!(inside.outside.len(), game.outside_parts.len(), "every outside part name exists");
    assert_eq!(inside.def.draw.range_m, game.draw_range_m);
    assert_eq!(inside.def.draw.uploads_per_frame, game.uploads_per_frame);
    assert_eq!(inside.def.draw.visible_hops, game.visible_hops);
    assert_eq!(inside.def.solid.range_m, game.solid_range_m);
    assert_eq!(inside.def.solid.off_extra_m, game.solid_off_extra_m);
    assert_eq!(inside.def.inside_sdf_m, game.inside_sdf_m);
    assert_eq!(inside.def.actor_keep_m, game.actor_keep_m);
    assert_eq!(inside.def.lamps.dynamic, game.dynamic_lamps);
    assert_eq!(inside.def.lamps.rgb, cfg.lamps.rgb);
    assert_eq!(inside.def.lamps.range_m, cfg.lamps.range_m);
    assert_eq!(inside.def.lamps.energy, cfg.lamps.energy);
    assert_eq!(inside.def.lamps.angle_deg, cfg.lamps.angle_deg);
}

#[test]
fn the_portal_is_the_mouth() {
    let cfg = MineConfig::load().expect("data/mine.json");
    let site = MineSite { origin: Vec3::new(120.0, 7.5, -60.0), yaw: 1.1 };
    let inside = mine_inside(&cfg, site, 1234).expect("the mine inside world");
    assert!(inside.portal.abs_diff_eq(site.origin, 1e-4), "portal {:?} is the mouth {:?}", inside.portal, site.origin);
}
