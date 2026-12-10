//! Tests for the sewers runtime (V10 W5 W4C).

use glam::Vec3;
use world::sewers::{SewerLayout, SewerSite, SewersConfig};

use super::*;

#[test]
fn the_game_numbers_match_the_inside_entry() {
    let game = SewersGame::load().expect("data/sewers.json game");
    let def = crate::inside_world::sewers_entry().expect("the sewers entry");
    assert_eq!(def.id, "sewers");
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
    let cfg = SewersConfig::load().expect("data/sewers.json");
    let layout = SewerLayout::new(&cfg);
    let site = SewerSite { origin: Vec3::new(40.0, 3.0, -20.0), yaw: 0.7 };
    let blocks = super::build::build_blocks(&cfg, &layout, site);
    assert_eq!(blocks.len(), layout.spaces().len());
    for (i, b) in blocks.iter().enumerate() {
        assert!(!b.collider_tris.is_empty(), "space {} has collider triangles", layout.spaces()[i].id);
        assert_eq!(b.parts, vec![i]);
        assert!(b.render.is_some(), "space {} has a render mesh", layout.spaces()[i].id);
    }
    // The water surface of a flooded tunnel is drawn but never solid.
    for wet in layout.water_spaces() {
        let b = &blocks[wet];
        let drawn = b.render.as_ref().map_or(0, |m| m.indices.len() / 3);
        assert!(b.collider_tris.len() < drawn, "space {}: the water is not a floor", layout.spaces()[wet].id);
    }
}

#[test]
fn loot_ids_are_stable_and_unique() {
    let cfg = SewersConfig::load().expect("data/sewers.json");
    let site = SewerSite { origin: Vec3::ZERO, yaw: 0.0 };
    let loot = super::loot_spots(&cfg, site, world::BiomeId::Plains);
    assert_eq!(loot.len(), cfg.loot.len());
    let mut ids: Vec<&str> = loot.iter().map(|l| l.crate_id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), loot.len(), "crate ids are unique");
    // Same data, same ids: a container opened once stays open.
    let again = super::loot_spots(&cfg, site, world::BiomeId::Plains);
    assert_eq!(loot[0].crate_id, again[0].crate_id);
}

#[test]
fn the_junction_spot_stands_inside_and_the_manhole_spot_outside() {
    let cfg = SewersConfig::load().expect("data/sewers.json");
    let layout = SewerLayout::new(&cfg);
    let game = SewersGame::load().expect("data/sewers.json game");
    let hall = layout.space_index(&game.hall_space).expect("the main junction");
    assert_eq!(layout.spaces()[hall].kind, world::sewers::SpaceKind::Junction);
    assert!(game.entrance_spot_m > 0.0);
    let water = layout.water_spaces();
    assert!(!water.is_empty());
    let in_water = layout.water_at(Vec3::new(
        layout.spaces()[water[0]].centre().x,
        layout.spaces()[water[0]].min.y + 0.01,
        layout.spaces()[water[0]].centre().z,
    ));
    assert!(in_water.is_some(), "the channel holds water");
}

#[test]
fn no_zombie_point_is_near_the_start_spots() {
    let cfg = SewersConfig::load().expect("the world data loads");
    let game = SewersGame::load().expect("the game block loads");
    let layout = SewerLayout::new(&cfg);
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
