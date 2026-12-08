//! The mineral mine: a cave rock generator (pure logic, no GPU). Layout and look numbers live in
//! `data/mine.json`; see docs/PLAN_MINE.md.

mod config;
mod layout;
mod mesh;
mod sdf;
mod shade;
#[cfg(test)]
mod tests;

pub use config::{MineConfig, NodeKind, Ore, TunnelStyle};
pub use layout::{all_bounds, part_bounds, part_count, passage_length, reachable_from};
pub use mesh::{blocks_near_mine, build_block, build_collider_block, MineBlockMesh, MineColliderMesh};
pub use sdf::{CarvedShape, Sample};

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
