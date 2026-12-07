//! Tests for `damage.rs` and `state.rs` damage integration.

use std::collections::HashSet;

use glam::Vec2;

use super::*;
use crate::metro::config::MetroConfig;
use crate::metro::highway::{Highway, HighwayHeightField};
use crate::metro::paint::MetroLook;
use crate::metro::place::MetroSite;
use crate::metro::state::MetroWorld;
use crate::metro::towers::plan_towers;
use crate::scatter::PropInstance;

fn cfg() -> MetroConfig {
    MetroConfig::load_from_file(paths::repo_path("data/metro.json")).expect("metro.json loads")
}

fn site(cfg: &MetroConfig) -> MetroSite {
    MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(1000.0, -2000.0),
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        yaw: 0.6,
        ground_y: 10.0,
    }
}

fn highway_for(layout: &MetroLayout, cfg: &MetroConfig) -> Highway {
    let avenue = layout
        .streets
        .iter()
        .find(|s| s.avenue && layout.contains((s.a + s.b) * 0.5))
        .expect("layout has an avenue");
    let entrance = layout.site.to_world(avenue.a);
    let out = (entrance - layout.site.center).normalize();
    let points = (0..=10)
        .map(|i| entrance + out * 500.0 * (1.0 - i as f32 / 10.0))
        .collect();
    Highway { from_town: "blackwater".into(), points, width: cfg.highway.highway_width }
}

fn setup_world() -> (MetroConfig, DamageConfig, MetroWorld) {
    let mcfg = cfg();
    let dcfg = DamageConfig::default();
    let layout = MetroLayout::generate(site(&mcfg), &mcfg);
    let towers = plan_towers(&layout, &mcfg);
    let highway = highway_for(&layout, &mcfg);
    let highway_field = HighwayHeightField::build(&highway, layout.site.ground_y, &|_, _| 10.0, &mcfg);
    let look = MetroLook::load_from_file(paths::repo_path("data/metro.json")).expect("look loads");
    let towers_by_block = index_towers_by_block(&towers);
    let damage = damage_sites(&layout, &towers, &dcfg);
    let world = MetroWorld {
        config: mcfg.clone(),
        layout,
        towers,
        highway,
        highway_field,
        jam: Vec::new(),
        look,
        towers_by_block,
        damage,
        car_walls: Default::default(), wire_lines: Default::default(),
    };
    (mcfg, dcfg, world)
}

fn all_props(world: &MetroWorld, dcfg: &DamageConfig, height: &dyn Fn(f32, f32) -> f32) -> Vec<PropInstance> {
    let mut chunks = HashSet::new();
    for b in &world.layout.blocks {
        let c = world.layout.site.to_world((b.rect.0 + b.rect.1) * 0.5);
        let cx = (c.x / CHUNK_SIZE_M).floor() as i32;
        let cz = (c.y / CHUNK_SIZE_M).floor() as i32;
        for dx in -1..=1 {
            for dz in -1..=1 {
                chunks.insert((cx + dx, cz + dz));
            }
        }
    }
    let mut out = Vec::new();
    for chunk in chunks {
        out.extend(damage_props_in_chunk_with_config(world, chunk, height, dcfg));
    }
    out
}

#[path = "damage_tests/collider_tests.rs"]
mod collider_tests;
#[path = "damage_tests/damage_props_tests.rs"]
mod damage_props_tests;
#[path = "damage_tests/damage_sites_tests.rs"]
mod damage_sites_tests;
