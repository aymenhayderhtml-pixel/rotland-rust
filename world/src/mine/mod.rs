//! The mineral mine: a cave rock generator (pure logic, no GPU). Layout and look numbers live in
//! `data/mine.json`; see docs/PLAN_MINE.md.

mod bake;
mod config;
mod dress;
mod dress_clutter;
mod dress_detail;
mod dress_hall;
#[cfg(test)]
mod dress_tests;
mod lamps;
mod layout;
mod mesh;
mod sdf;
mod shade;
mod site;
mod site_hill;
#[cfg(test)]
mod site_tests;
mod surface;
#[cfg(test)]
mod tests;

pub use bake::{decode as decode_baked, encode as encode_baked};
pub use config::{MineConfig, NodeKind, Ore, SiteConfig, TunnelStyle};
pub use dress::{dress, DressConfig, MineProp, LADDER};
pub use lamps::{hall_lamps, local_lamps, tunnel_lamps, LampConfig};
pub use layout::{
    all_bounds, hops_from, part_at, part_bounds, part_count, part_index, part_name, passage_length, reachable_from,
    tunnel_ends,
};
pub use mesh::{blocks_near_mine, build_block, build_collider_block, MineBlockMesh, MineColliderMesh};
pub use sdf::{CarvedShape, Sample};
pub use site::{cover_margins, find_site, pad_height, MinePlacement, MineSite, SiteInputs, SiteSearch};
pub use surface::{cell_is_cut, trim_above_ground, world_blocks, Ground};

/// The mine layout through the generic inside-world interface (V10 W3): the mine is entry #1 of
/// `data/inside_worlds.json`.
pub struct MineLayout<'a> {
    cfg: &'a MineConfig,
    seed: i32,
}

impl<'a> MineLayout<'a> {
    pub fn new(cfg: &'a MineConfig, seed: i32) -> Self {
        Self { cfg, seed }
    }
}

impl crate::inside_world::InsideLayout for MineLayout<'_> {
    fn part_at(&self, local: glam::Vec3) -> Option<usize> {
        part_at(self.cfg, self.seed, local)
    }

    fn part_index(&self, name: &str) -> Option<usize> {
        part_index(self.cfg, name)
    }

    fn part_name(&self, part: usize) -> String {
        part_name(self.cfg, part)
    }

    fn hops_from(&self, part: usize) -> Vec<usize> {
        hops_from(self.cfg, part)
    }
}

/// Union of two ground cut masks (32 x 32 cells each, None = no cut). None when neither cuts.
pub fn merge_cut_masks(a: Option<Vec<bool>>, b: Option<Vec<bool>>) -> Option<Vec<bool>> {
    match (a, b) {
        (None, None) => None,
        (Some(m), None) | (None, Some(m)) => Some(m),
        (Some(mut a), Some(b)) => {
            for (x, y) in a.iter_mut().zip(b) {
                *x |= y;
            }
            Some(a)
        }
    }
}

use crate::random::DotnetRandom;

/// Random unit direction (rejection sampling in the unit cube).
fn random_direction(rng: &mut DotnetRandom) -> glam::Vec3 {
    loop {
        let mut axis = || (rng.next_double() * 2.0 - 1.0) as f32;
        let v = glam::Vec3::new(axis(), axis(), axis());
        let len2 = v.length_squared();
        if len2 > 1e-4 && len2 <= 1.0 {
            return v / len2.sqrt();
        }
    }
}

/// Points on the rock surface of the named nodes, one list entry per ore spot in `data/mine.json`.
/// A candidate is taken on the node's own boundary and kept when it really is on the rock surface.
pub fn ore_spot_positions(cfg: &MineConfig, seed: i32) -> Vec<(Ore, glam::Vec3)> {
    let shape = CarvedShape::new(cfg, seed);
    let tol = cfg.voxel_m * 2.0;
    let mut rng = DotnetRandom::new(seed);
    let mut out = Vec::new();
    for spot in &cfg.ore_spots {
        let Some(node) = cfg.nodes.iter().find(|n| n.id == spot.node) else {
            continue;
        };
        let c = glam::Vec3::from_array(node.pos);
        let half = glam::Vec3::from_array(node.size);
        let ellipsoid = matches!(node.kind, NodeKind::Hall | NodeKind::Cavern);
        let mut placed = 0;
        let mut tries = 0;
        while placed < spot.count && tries < spot.count * cfg.ore_tries {
            tries += 1;
            let dir = random_direction(&mut rng);
            // Boundary point of the node in this direction (ellipsoid or box).
            let p = if ellipsoid {
                c + dir * half
            } else {
                c + dir / (dir.abs() / half).max_element()
            };
            if shape.distance(p).abs() <= tol {
                out.push((spot.ore, p));
                placed += 1;
            }
        }
    }
    out
}
