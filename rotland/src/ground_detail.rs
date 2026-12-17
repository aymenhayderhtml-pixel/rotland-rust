//! Short-range ground detail ring around the player (R35-01).

use std::collections::HashMap;

use glam::{IVec2, Vec2, Vec3};
use world::ground_detail::{GroundDetailConfig, GroundDetailConfigData};
use world::{District, RoadKind, SettlementGround, WorldGenerator};

use crate::props::{Placed, PropLibrary};
use crate::streaming::Streamer;

mod buildings;
mod update;
use buildings::{footprints, inside_any, BuildingFootprint};

// data: roads.json highway_width
const HIGHWAY_HALF_WIDTH_M: f32 = 4.0;
// data: roads.json trail_width
const TRAIL_HALF_WIDTH_M: f32 = 2.0;
// new: DECISIONS 2026-11-25
const ROAD_CLEAR_M: f32 = 2.0;
// new: DECISIONS 2026-11-25
const TOWN_STREET_CLEAR_M: f32 = 6.0;
// new: DECISIONS 2026-11-25
const MIN_FADE_SCALE: f32 = 0.05;

struct DetailItem {
    slot: usize,
    position: Vec3,
    yaw: f32,
    scale: f32,
    radius_m: f32,
    placed: Placed,
}

#[derive(Default)]
pub struct GroundDetailLayer {
    loaded: bool,
    config: Option<GroundDetailConfigData>,
    cells: HashMap<IVec2, Vec<DetailItem>>,
    active_placed: Vec<Placed>,
    /// The cells nearest first, remade each frame.
    cell_order: Vec<IVec2>,
    /// Floor outlines of the loaded POI buildings, rebuilt when the loaded chunks change (R50-12).
    buildings: Vec<BuildingFootprint>,
    buildings_generation: Option<u64>,
    /// Clutter density from the graphics preset (R54-01). None = 1.0 (today) until a preset sets it.
    density_scale: Option<f32>,
}

impl GroundDetailLayer {
    /// Sets the clutter density from the graphics preset (R54-01). A change drops the made cells.
    pub fn set_density_scale(&mut self, scale: f32) {
        if self.density_scale == Some(scale) {
            return;
        }
        self.density_scale = Some(scale);
        self.cells.clear();
    }

    pub fn update(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        world_gen: &WorldGenerator,
        streamer: &Streamer,
        player_pos: Vec3,
    ) {
        if !self.loaded {
            self.loaded = true;
            match GroundDetailConfig::load_from_file(paths::repo_path("data/ground_detail.json")) {
                Ok(cfg) => self.config = Some(cfg),
                Err(e) => log::warn!("ground_detail: failed to load config: {e}"),
            }
        }
        let scale = self.density_scale;
        let Some((cell_m, radius_m, center_cell, cell_range)) = self.retain_near_cells(scale, player_pos) else {
            return;
        };
        self.sync_buildings(streamer, world_gen, cell_m);
        self.fill_cells(
            device,
            pack,
            library,
            world_gen,
            player_pos,
            cell_m,
            radius_m,
            center_cell,
            cell_range,
        );
        self.collect_active(library, player_pos, radius_m);
    }

    pub fn placed(&self) -> &[Placed] {
        &self.active_placed
    }
}

/// Sort key of a cell: squared distance from the player to its middle in cm2 (then the cell itself, so the order is fixed).
fn cell_order_key(cell: IVec2, cell_m: f32, player_pos: Vec3) -> (i64, i32, i32) {
    let middle = (cell.as_vec2() + 0.5) * cell_m;
    let d2 = middle.distance_squared(Vec2::new(player_pos.x, player_pos.z));
    ((d2 * 10_000.0) as i64, cell.x, cell.y)
}

fn cell_in_radius(cell: IVec2, cell_m: f32, player_pos: Vec3, radius_m: f32) -> bool {
    let min_x = cell.x as f32 * cell_m;
    let max_x = min_x + cell_m;
    let min_z = cell.y as f32 * cell_m;
    let max_z = min_z + cell_m;
    let cx = player_pos.x.clamp(min_x, max_x);
    let cz = player_pos.z.clamp(min_z, max_z);
    let dx = cx - player_pos.x;
    let dz = cz - player_pos.z;
    dx * dx + dz * dz <= radius_m * radius_m
}

fn is_blocked(world_gen: &WorldGenerator, p: Vec2) -> bool {
    if SettlementGround::in_clear_zone(
        world_gen.settlements(),
        p.x,
        p.y,
        0.0,
        world_gen.config().clear_radius,
    ) {
        return true;
    }
    if let Some(city) = world_gen.city()
        && city.contains(p)
    {
        let is_park = city.district_at(p) == Some(District::Park);
        let on_street = city.street_at(p).is_some();
        if !is_park || on_street {
            return true;
        }
    }
    // The mine pad and its dirt border stay bare (MINE-2C)
    if let Some(mine) = world_gen.mine_placement()
        && mine.pad_border_contains(p.x, p.y)
    {
        return true;
    }
    // New Halden: no tufts on its streets or on the highway into it (lots keep them: overgrowth)
    if let Some(metro) = world_gen.metro_layout()
        && metro.contains(p)
        && metro.street_at(p).is_some()
    {
        return true;
    }
    // ...and none on tower floors (the walk-in lobbies) or the R42 place floors
    if let Some(metro) = world_gen.metro_world()
        && (metro.in_tower_footprint(p)
            || world::metro::places_floor::in_place_building(&metro.layout, p))
    {
        return true;
    }
    // ...and none in the stadium (its oval and the apron in front of the gates)
    if let Some(metro) = world_gen.metro_layout()
        && world::metro::stadium::in_stadium_clear(metro, p)
    {
        return true;
    }
    if let Some(highway) = world_gen.metro_highway_field()
        && highway.height_at(p).is_some()
    {
        return true;
    }
    if let Some(lake) = world_gen.lake()
        && lake.contains_region(p)
        && lake.shore_distance(p) < 0.0
    {
        return true;
    }
    if let Some((dist, kind)) = world_gen.roads().distance_to_road(p) {
        let half_w = match kind {
            RoadKind::Highway => HIGHWAY_HALF_WIDTH_M,
            RoadKind::Trail => TRAIL_HALF_WIDTH_M,
        };
        if dist < half_w + ROAD_CLEAR_M {
            return true;
        }
    }
    if world_gen.rivers().water_at(p.x, p.y).is_some() {
        return true;
    }
    if let Some(town) = world_gen.town_at(p.x, p.y) {
        if town.lots.iter().any(|lot| lot.contains_point(p)) {
            return true;
        }
        let right = Vec2::new(-town.street_dir.y, town.street_dir.x);
        if (p - town.center).dot(right).abs() < TOWN_STREET_CLEAR_M {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cell_under_the_player_comes_first_and_the_farthest_last() {
        let mut cells: Vec<IVec2> = (-3..=3).flat_map(|x| (-3..=3).map(move |y| IVec2::new(x, y))).collect();
        let player = Vec3::new(4.0, 0.0, 4.5);
        cells.sort_unstable_by_key(|&c| cell_order_key(c, 8.0, player));
        assert_eq!(cells[0], IVec2::ZERO);
        assert_eq!(*cells.last().unwrap(), IVec2::new(3, -3));
    }
}
