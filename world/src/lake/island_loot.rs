//! Loot crates on the island: the cabin's containers and one dry crate per wreck.

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::lake::island_content::{island_content, IslandContent};
use crate::lake::island_spots::{cabin_placement, chunk_of, local_to_world, wreck_sites};
use crate::lake::layout::LakeLayout;
use crate::loot::LootSpot;

/// Crate model drawn for every island crate (same as the default crate model).
const CRATE_MODEL: &str = "crate_loot"; // data: loot crates use crate_loot (rotland/src/crates.rs)
/// Loot table of the cabin's containers (data/poi.json cabin lootTable).
const CABIN_TABLE: &str = "cabin"; // data: poi.json cabin lootTable

fn crate_spot(generator: &WorldGenerator, id: String, at: Vec3, yaw: f32, table: &str) -> LootSpot {
    let mut spot = LootSpot::with_tier(
        id,
        at,
        yaw,
        generator.biome(at.x, at.z),
        generator.tier(at.x, at.z),
    );
    spot.table = Some(table.to_string());
    spot.model = Some(CRATE_MODEL.to_string());
    spot
}

/// The cabin's containers (inside the cabin walls, one per entry of `cabinCrates`).
/// They stand on the cabin floor top (ground under the cabin centre + `cabinFloorM`), like the
/// POI's own floor, not on the ground under them.
pub fn island_cabin_loot(generator: &WorldGenerator, lake: &LakeLayout, content: &IslandContent) -> Vec<LootSpot> {
    let Some(island) = lake.island.as_ref() else {
        return Vec::new();
    };
    let (cabin, yaw) = cabin_placement(lake, island);
    let floor_y = generator.height(cabin.x, cabin.y) + content.cabin_floor_m;
    content
        .cabin_crates
        .iter()
        .enumerate()
        .map(|(i, local)| {
            let p = local_to_world(cabin, yaw, Vec2::from(*local));
            let at = Vec3::new(p.x, floor_y, p.y);
            crate_spot(generator, format!("island_cabin_{i}"), at, yaw, CABIN_TABLE)
        })
        .collect()
}

/// One loot crate per wreck, on dry ground by the nearest beach.
pub fn island_wreck_loot(generator: &WorldGenerator, lake: &LakeLayout, content: &IslandContent) -> Vec<LootSpot> {
    let Some(island) = lake.island.as_ref() else {
        return Vec::new();
    };
    wreck_sites(lake, island, content)
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let at = Vec3::new(w.crate_at.x, generator.height(w.crate_at.x, w.crate_at.y), w.crate_at.y);
            crate_spot(generator, format!("island_wreck_{i}"), at, w.yaw, &w.loot)
        })
        .collect()
}

/// The island's crates whose position lies in chunk `coord` (cabin and wrecks).
pub fn island_loot_in_chunk(generator: &WorldGenerator, lake: &LakeLayout, coord: IVec2) -> Vec<LootSpot> {
    let content = island_content();
    island_cabin_loot(generator, lake, content)
        .into_iter()
        .chain(island_wreck_loot(generator, lake, content))
        .filter(|spot| chunk_of(Vec2::new(spot.position.x, spot.position.z)) == coord)
        .collect()
}
