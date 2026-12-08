//! Collects tile terrain, water masks, subway holes, and solid colliders for `rerecast`.

use std::collections::{HashMap, HashSet};

use game::nav::{tile_bounds, NavConfig, NavInputMesh, NavTileCoord};
use glam::{IVec2, Vec2};
use physics::{ColliderHandle, PhysicsWorld, CHUNK_CELL, CHUNK_CELLS, CHUNK_SIZE};
use world::WorldGenerator;

/// Gathers terrain triangles (excluding water & subway holes) + static physics colliders for `coord`.
pub fn gather_tile_input(
    coord: NavTileCoord,
    cfg: &NavConfig,
    world_gen: Option<&WorldGenerator>,
    physics: &PhysicsWorld,
    skip_handles: &HashSet<ColliderHandle>,
) -> NavInputMesh {
    let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, cfg);
    let pad = cfg.border_margin_m();
    let pmin = [min_x - pad, min_z - pad];
    let pmax = [max_x + pad, max_z + pad];
    let mut input = NavInputMesh::default();

    if let Some(wg) = world_gen {
        let mut hole_masks: HashMap<IVec2, Vec<bool>> = HashMap::new();
        let cmin_x = (pmin[0] / CHUNK_SIZE).floor() as i32;
        let cmax_x = (pmax[0] / CHUNK_SIZE).floor() as i32;
        let cmin_z = (pmin[1] / CHUNK_SIZE).floor() as i32;
        let cmax_z = (pmax[1] / CHUNK_SIZE).floor() as i32;
        for cz in cmin_z..=cmax_z {
            for cx in cmin_x..=cmax_x {
                if let Some(mask) = wg.chunk_subway_holes(IVec2::new(cx, cz)) {
                    hole_masks.insert(IVec2::new(cx, cz), mask);
                }
            }
        }
        let hole_fn = |x: f32, z: f32| -> bool {
            if hole_masks.is_empty() {
                return false;
            }
            let cx = (x / CHUNK_SIZE).floor() as i32;
            let cz = (z / CHUNK_SIZE).floor() as i32;
            let Some(mask) = hole_masks.get(&IVec2::new(cx, cz)) else {
                return false;
            };
            let lx = ((x - cx as f32 * CHUNK_SIZE) / CHUNK_CELL).floor() as isize;
            let lz = ((z - cz as f32 * CHUNK_SIZE) / CHUNK_CELL).floor() as isize;
            let n = CHUNK_CELLS as isize;
            if lx < 0 || lz < 0 || lx >= n || lz >= n {
                return false;
            }
            mask[(lz * n + lx) as usize]
        };

        input.push_terrain_grid(
            pmin,
            pmax,
            // new: DECISIONS 2026-12-06 (1.0 m grid preserves shoreline and riverbank contours)
            1.0,
            &|x, z| wg.sample(x, z).0,
            &|x, z| is_water_at(wg, x, z),
            Some(&hole_fn),
        );
    } else {
        input.push_terrain_grid(
            pmin,
            pmax,
            1.0,
            &|x, z| physics.ground_height(x, z).unwrap_or(0.0),
            &|_, _| false,
            None,
        );
    }

    for shape in physics.collect_static_nav_shapes(pmin[0], pmin[1], pmax[0], pmax[1], skip_handles) {
        input.push_mesh(&shape.vertices, &shape.triangles, shape.walkable_surface);
    }
    input
}

fn is_water_at(wg: &WorldGenerator, x: f32, z: f32) -> bool {
    let p = Vec2::new(x, z);
    if let Some(lake) = wg.lake()
        && lake.depth_at(p) > 0.0
    {
        return true;
    }
    if let Some(river_y) = wg.rivers().water_at(x, z) {
        let terrain_y = wg.sample(x, z).0;
        // new: DECISIONS 2026-12-06 (riverbed deep enough to flood ground surface)
        return river_y > terrain_y + 0.05;
    }
    false
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::time::Instant;

    use world::{SettlementConfig, WorldGenerator};

    use super::*;

    fn box_points() -> Vec<[f32; 3]> {
        vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 0.0, 1.0],
            [-1.0, 0.0, 1.0],
            [-1.0, 2.0, -1.0],
            [1.0, 2.0, -1.0],
            [1.0, 2.0, 1.0],
            [-1.0, 2.0, 1.0],
        ]
    }

    /// Bench-style timing report (no hard assert) for one nav tile gather.
    #[test]
    fn nav_gather_timing() {
        let cfg = NavConfig::default();
        let settlements = SettlementConfig::load_from_file(paths::repo_path("data/settlements.json"))
            .expect("settlements.json");
        let wg = WorldGenerator::new(42, settlements);

        let mut physics = PhysicsWorld::new();
        physics.add_ground_chunk(
            IVec2::ZERO,
            &vec![0.0; physics::CHUNK_SAMPLES * physics::CHUNK_SAMPLES],
        );
        let pts = box_points();
        for i in 0..2000 {
            let x = (i % 50) as f32 * 4.0;
            let z = (i / 50) as f32 * 4.0;
            physics.add_static_deferred(
                std::slice::from_ref(&pts),
                glam::Vec3::new(x, 0.0, z),
                0.0,
                1.0,
            );
        }
        physics.update_broad_phase();

        let skip = HashSet::new();
        let empty = PhysicsWorld::new();
        let t0 = Instant::now();
        let terrain = gather_tile_input((0, 0), &cfg, Some(&wg), &empty, &skip);
        let terrain_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        let full = gather_tile_input((0, 0), &cfg, Some(&wg), &physics, &skip);
        let full_ms = t1.elapsed().as_secs_f64() * 1000.0;
        println!(
            "gather tile: terrain-only {terrain_ms:.3} ms ({} verts), full {full_ms:.3} ms ({} verts)",
            terrain.vertices.len(),
            full.vertices.len()
        );
    }
}
