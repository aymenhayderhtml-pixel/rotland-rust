//! The steps of `GroundDetailLayer::update`: near-cell culling, building sync, filling and collecting.

use super::*;

impl GroundDetailLayer {
    /// Applies the density scale, drops far cells, and returns the cell size, radius, centre and range.
    pub(super) fn retain_near_cells(
        &mut self,
        scale: Option<f32>,
        player_pos: Vec3,
    ) -> Option<(f32, f32, IVec2, i32)> {
        let cfg = self.config.as_mut()?;
        if let Some(s) = scale {
            cfg.density_scale = s;
        }
        let cfg = &*cfg;

        let cell_m = cfg.cell_m.max(1.0); // new: DECISIONS 2026-11-25
        let radius_m = cfg.radius_m.max(cell_m);
        let center_cell = IVec2::new(
            (player_pos.x / cell_m).floor() as i32,
            (player_pos.z / cell_m).floor() as i32,
        );
        let cell_range = (radius_m / cell_m).ceil() as i32 + 1;
        let max_cell_dist_sq = (radius_m + cell_m * std::f32::consts::SQRT_2).powi(2);

        self.cells.retain(|&cell, _| {
            let cx = (cell.x as f32 + 0.5) * cell_m;
            let cz = (cell.y as f32 + 0.5) * cell_m;
            let dx = cx - player_pos.x;
            let dz = cz - player_pos.z;
            dx * dx + dz * dz <= max_cell_dist_sq
        });
        Some((cell_m, radius_m, center_cell, cell_range))
    }

    /// Rebuilds the building outlines when the streamed chunks changed.
    pub(super) fn sync_buildings(
        &mut self,
        streamer: &Streamer,
        world_gen: &WorldGenerator,
        cell_m: f32,
    ) {
        // R50-12: no tuft inside a building's floor. The outlines come from the chunks' own POI lists;
        // cells made before a chunk changed are made again (tufts are deterministic, so only the new ones move).
        if self.buildings_generation != Some(streamer.generation) {
            let next = footprints(streamer.chunks.values().flat_map(|c| c.pois.iter()), world_gen.poi_config());
            // Only the cells near a building that came in or went out are made again (tufts are deterministic).
            let changed = buildings::changed(&self.buildings, &next);
            if !changed.is_empty() {
                self.cells.retain(|cell, _| {
                    let min = Vec2::new(cell.x as f32 * cell_m, cell.y as f32 * cell_m);
                    !buildings::near_any(&changed, min, cell_m)
                });
            }
            self.buildings = next;
            self.buildings_generation = Some(streamer.generation);
            // v2.2: no `cells.clear()` here any more: it threw away every cell (~70 ms to remake) each
            // time a chunk loaded, which made walking into new ground stutter.
        }
    }

    /// Makes the clutter for every near cell that has none yet.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn fill_cells(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        world_gen: &WorldGenerator,
        player_pos: Vec3,
        cell_m: f32,
        radius_m: f32,
        center_cell: IVec2,
        cell_range: i32,
    ) {
        let Some(cfg) = self.config.as_ref() else {
            return;
        };
        let buildings = &self.buildings;
        let biome_at = |p: Vec2| world_gen.biome(p.x, p.y);
        let height_at = |p: Vec2| world_gen.height(p.x, p.y);
        // No tufts in the underground station rooms (their roof is the terrain above them)
        let stations = world_gen.subway_stations();
        let blocked = |p: Vec2| {
            is_blocked(world_gen, p)
                || inside_any(buildings, p)
                || world::metro::subway::in_station_rooms(&stations, p)
        };

        for dz in -cell_range..=cell_range {
            for dx in -cell_range..=cell_range {
                let cell = IVec2::new(center_cell.x + dx, center_cell.y + dz);
                if self.cells.contains_key(&cell) {
                    continue;
                }
                if !cell_in_radius(cell, cell_m, player_pos, radius_m) {
                    continue;
                }
                let raw = world::ground_detail::place(
                    cell,
                    cfg,
                    &biome_at,
                    &height_at,
                    &blocked,
                    world_gen.seed(),
                );
                let mut items = Vec::with_capacity(raw.len());
                for inst in raw {
                    let Some(slot) = library.get(device, pack, &inst.model, false) else {
                        continue;
                    };
                    let placed = library.place(slot, inst.position, inst.yaw, inst.scale);
                    items.push(DetailItem {
                        slot,
                        position: inst.position,
                        yaw: inst.yaw,
                        scale: inst.scale,
                        radius_m: inst.radius_m,
                        placed,
                    });
                }
                self.cells.insert(cell, items);
            }
        }
    }

    /// Collects the instances to draw this frame, fading out the ones near their radius edge.
    pub(super) fn collect_active(
        &mut self,
        library: &mut PropLibrary,
        player_pos: Vec3,
        radius_m: f32,
    ) {
        let Some(cfg) = self.config.as_ref() else {
            return;
        };
        self.active_placed.clear();
        let fade_m = cfg.fade_m;
        let fade_sq = fade_m * fade_m;
        // Nearest cells first: when `max_instances` is reached only the farthest clutter is left out
        // (in map order it was random squares, often bare ground right beside the player)
        self.cell_order.clear();
        self.cell_order.extend(self.cells.keys());
        self.cell_order.sort_unstable_by_key(|&cell| cell_order_key(cell, cfg.cell_m.max(1.0), player_pos));
        'outer: for cell in &self.cell_order {
            for item in &self.cells[cell] {
                if self.active_placed.len() >= cfg.max_instances {
                    break 'outer;
                }
                let eff_radius = item.radius_m.min(radius_m);
                let dx = item.position.x - player_pos.x;
                let dz = item.position.z - player_pos.z;
                let dist_sq = dx * dx + dz * dz;
                if dist_sq >= eff_radius * eff_radius {
                    continue;
                }
                if dist_sq > fade_sq && eff_radius > fade_m {
                    let dist = dist_sq.sqrt();
                    let t = ((eff_radius - dist) / (eff_radius - fade_m)).clamp(0.0, 1.0);
                    if t <= MIN_FADE_SCALE {
                        continue;
                    }
                    self.active_placed.push(library.place(
                        item.slot,
                        item.position,
                        item.yaw,
                        item.scale * t,
                    ));
                } else {
                    self.active_placed.push(item.placed);
                }
            }
        }
    }
}
