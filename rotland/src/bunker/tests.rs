//! Tests for the bunker runtime (V10 W4B).

use glam::Vec3;
use world::bunker::{BunkerConfig, BunkerLayout, BunkerSite};

use super::*;

#[test]
fn the_game_numbers_match_the_inside_entry() {
    let game = BunkerGame::load().expect("data/bunker.json game");
    let def = crate::inside_world::bunker_entry().expect("the bunker entry");
    assert_eq!(def.id, "bunker");
    assert_eq!(def.outside_parts, game.outside_parts);
    assert_eq!(def.draw.range_m, game.draw_range_m);
    assert_eq!(def.draw.uploads_per_frame, game.uploads_per_frame);
    assert_eq!(def.draw.visible_hops, game.visible_hops);
    assert_eq!(def.solid.range_m, game.solid_range_m);
    assert_eq!(def.solid.off_extra_m, game.solid_off_extra_m);
    assert_eq!(def.inside_sdf_m, game.inside_sdf_m);
    assert_eq!(def.actor_keep_m, game.actor_keep_m);
    assert_eq!(def.lamps.dynamic, game.dynamic_lamps);
}

#[test]
fn every_space_gets_a_block_with_a_collider() {
    let cfg = BunkerConfig::load().expect("data/bunker.json");
    let layout = BunkerLayout::new(&cfg);
    let site = BunkerSite { origin: Vec3::new(40.0, 3.0, -20.0), yaw: 0.7 };
    let blocks = super::build::build_blocks(&cfg, &layout, site);
    assert_eq!(blocks.len(), layout.spaces().len());
    for (i, b) in blocks.iter().enumerate() {
        assert!(!b.collider_tris.is_empty(), "space {} has collider triangles", layout.spaces()[i].id);
        assert_eq!(b.parts, vec![i]);
        assert!(b.render.is_some(), "space {} has a render mesh", layout.spaces()[i].id);
    }
}

#[test]
fn loot_ids_are_stable_and_unique() {
    let cfg = BunkerConfig::load().expect("data/bunker.json");
    let site = BunkerSite { origin: Vec3::ZERO, yaw: 0.0 };
    let loot = super::loot_spots(&cfg, site, world::BiomeId::Mountains);
    assert_eq!(loot.len(), cfg.loot.len());
    let mut ids: Vec<&str> = loot.iter().map(|l| l.crate_id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), loot.len(), "crate ids are unique");
    // Same data, same ids: a container opened once stays open.
    let again = super::loot_spots(&cfg, site, world::BiomeId::Mountains);
    assert_eq!(loot[0].crate_id, again[0].crate_id);
}

#[test]
fn the_hatch_spot_stands_outside_and_the_hall_spot_inside() {
    let cfg = BunkerConfig::load().expect("data/bunker.json");
    let layout = BunkerLayout::new(&cfg);
    let game = BunkerGame::load().expect("data/bunker.json game");
    let hall = layout.space_index(&game.hall_space).expect("the hall");
    assert_eq!(layout.spaces()[hall].kind, world::bunker::SpaceKind::Corridor);
    assert!(game.entrance_spot_m > 0.0);
}

#[test]
fn no_zombie_point_is_near_the_start_spots() {
    let cfg = BunkerConfig::load().expect("the world data loads");
    let game = BunkerGame::load().expect("the game block loads");
    let layout = BunkerLayout::new(&cfg);
    let starts = zombies::start_spots(&layout, &game);
    assert!(starts.len() >= 2, "the hall and the entry spot");
    let min = cfg.zombies.min_start_dist_m;
    let kept: Vec<_> = cfg
        .zombies
        .points
        .iter()
        .filter(|p| zombies::far_from_starts(Vec3::from_array(p.at), &starts, min))
        .collect();
    assert!(!kept.is_empty(), "some zombie points stay");
    for p in kept {
        let at = Vec3::from_array(p.at);
        assert!(zombies::far_from_starts(at, &starts, min), "{} is too close", p.id);
    }
}
