//! Props on the island: cabin yard, scattered trees, bushes, rocks and reeds, and the wrecks.

use std::f32::consts::TAU;

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::lake::island::Island;
use crate::lake::island_content::IslandContent;
use crate::lake::island_spots::{
    cabin_placement, chunk_of, local_to_world, wreck_sites, Keepout,
};
use crate::lake::layout::LakeLayout;
use crate::random::DotnetRandom;
use crate::scatter::{PropInstance, ScatterPlacer};

/// Random placement tries per prop before giving up on that prop.
// new: DECISIONS 2026-11-30 (enough tries to fill the island at these counts)
const ATTEMPTS_PER_PROP: usize = 200;
/// Salt for the island's own random stream (the seed is the world seed).
const SALT: IVec2 = IVec2::new(9421, 15); // new: DECISIONS 2026-11-30 (stream id for the island props)

/// Props on the island that belong to one chunk, for a world generator.
pub fn island_props(
    generator: &WorldGenerator,
    lake: &LakeLayout,
    island: &Island,
    content: &IslandContent,
    coord: IVec2,
) -> Vec<PropInstance> {
    island_props_with(generator.seed(), lake, island, content, |p| generator.height(p.x, p.y), coord)
}

/// The same as `island_props`, with the world seed and the ground height as inputs (for tests).
pub fn island_props_with(
    seed: i32,
    lake: &LakeLayout,
    island: &Island,
    content: &IslandContent,
    height: impl Fn(Vec2) -> f32,
    coord: IVec2,
) -> Vec<PropInstance> {
    let mut props = Vec::new();
    let (cabin, cabin_yaw) = cabin_placement(lake, island);

    // Fixed props: the cabin yard and the wrecks.
    let mut fixed: Vec<Vec2> = Vec::new();
    for yard in &content.cabin_yard {
        let p = local_to_world(cabin, cabin_yaw, Vec2::from(yard.local_m));
        fixed.push(p);
        push_in_chunk(&mut props, &height, coord, &yard.model, p, cabin_yaw + yard.yaw_deg.to_radians());
    }
    let wrecks = wreck_sites(lake, island, content);
    for w in &wrecks {
        fixed.push(w.position);
        push_in_chunk(&mut props, &height, coord, &w.model, w.position, w.yaw);
    }

    // Scattered props, decided once for the whole island (so each chunk takes its share).
    let keep = Keepout::new(lake, island, content);
    let wreck_points: Vec<Vec2> = wrecks.iter().map(|w| w.position).collect();
    for (model, p, yaw) in scattered(seed, island, content, &keep, &fixed, &wreck_points) {
        push_in_chunk(&mut props, &height, coord, &model, p, yaw);
    }
    props
}

fn push_in_chunk(
    props: &mut Vec<PropInstance>,
    height: &impl Fn(Vec2) -> f32,
    coord: IVec2,
    model: &str,
    p: Vec2,
    yaw: f32,
) {
    if chunk_of(p) == coord {
        props.push(PropInstance::new(model, Vec3::new(p.x, height(p), p.y), yaw, 1.0));
    }
}

/// Trees, bushes, rocks and reeds on the island land: (model, position, yaw) for the whole island.
fn scattered(
    seed: i32,
    island: &Island,
    content: &IslandContent,
    keep: &Keepout,
    fixed: &[Vec2],
    wrecks: &[Vec2],
) -> Vec<(String, Vec2, f32)> {
    let mut rng = DotnetRandom::new(ScatterPlacer::stable_seed(seed, SALT));
    let mut taken: Vec<Vec2> = fixed.to_vec();
    let mut out = Vec::new();
    let land = content.land_margin_m;
    let groups: [(&[String], usize, f32, f32); 4] = [
        (&content.tree_models, content.tree_count, land, f32::INFINITY),
        (&content.bush_models, content.bush_count, land, f32::INFINITY),
        (&content.rock_models, content.rock_count, land, f32::INFINITY),
        (&content.reed_models, content.reed_count, content.reed_shore_min_m, content.reed_shore_max_m),
    ];
    for (models, count, min_sd, max_sd) in groups {
        if models.is_empty() {
            continue;
        }
        let mut placed = 0;
        for _ in 0..count * ATTEMPTS_PER_PROP {
            if placed >= count {
                break;
            }
            let angle = rng.next_double() as f32 * TAU;
            let radius = island.ground_radius * (rng.next_double() as f32).sqrt();
            let p = island.centre + Vec2::new(angle.cos(), angle.sin()) * radius;
            let sd = island.shore_distance(p);
            if sd < min_sd || sd > max_sd || keep.blocks(p) {
                continue;
            }
            if wrecks.iter().any(|w| w.distance(p) < content.clear_radius_m) {
                continue;
            }
            if taken.iter().any(|t| t.distance(p) < content.min_spacing_m) {
                continue;
            }
            let model = models[rng.next(models.len() as i32) as usize].clone();
            let yaw = rng.next_double() as f32 * TAU;
            taken.push(p);
            out.push((model, p, yaw));
            placed += 1;
        }
    }
    out
}
