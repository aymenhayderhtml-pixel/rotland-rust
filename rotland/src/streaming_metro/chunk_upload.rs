use glam::{IVec2, Vec3};
use physics::{ColliderHandle, PhysicsWorld};
use world::{PropInstance, WorldGenerator};
use world::metro::subway_walk::{pillar_colliders, station_colliders_open};
use world::metro::subway_wall_solids::wall_colliders;
use world::metro::tunnel::subway_tunnels;
use world::metro::tunnel_path::open_ends_for;
use world::metro::tunnel_walk::tunnel_colliders;

use crate::props::{Placed, PropLibrary};

use super::camp_model::camp_model_name;
use crate::streaming::{Built, LoadedChunk, Streamer, TreeSlot};

/// Tag on every subway collider (non-zero, so `raycast_except` can skip a parked car's own box).
const SUBWAY_TAG: u128 = 0x5A6B_0046; // new: DECISIONS 2026-11-28 (R46a tag value, any non-zero)

/// The chunk that holds the centre of a convex point set.
fn set_chunk(set: &[[f32; 3]]) -> IVec2 {
    let n = set.len().max(1) as f32;
    let (sx, sz) = set.iter().fold((0.0f32, 0.0f32), |(x, z), p| (x + p[0], z + p[2]));
    let (cx, cz) = (sx / n, sz / n);
    IVec2::new(
        (cx / WorldGenerator::CHUNK_SIZE).floor() as i32,
        (cz / WorldGenerator::CHUNK_SIZE).floor() as i32,
    )
}

impl Streamer {
    pub(crate) fn upload(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        physics: &mut PhysicsWorld,
        b: Built,
    ) -> LoadedChunk {
        let mut colliders = self.base_colliders(physics, b.coord, &b.heights);
        let camp_model = camp_model_name();
        let models = self.chunk_models(&b, &camp_model);
        let mut placed = Vec::with_capacity(b.props.len() + b.pois.len() + 1);
        let mut ladders = Vec::new();
        let mut trees = Vec::new();
        let mut static_props = Vec::new();
        self.place_models(
            device,
            pack,
            library,
            physics,
            b.coord,
            &b.props,
            models,
            &mut placed,
            &mut ladders,
            &mut trees,
            &mut static_props,
        );
        self.add_static_prop_collider(physics, &static_props, &mut colliders);
        let curbs = self.load_metro_chunk(
            device,
            pack,
            library,
            physics,
            b.coord,
            &mut placed,
            &mut colliders,
            &mut ladders,
        );
        let origin = Vec3::new(b.coord.x as f32, 0.0, b.coord.y as f32) * WorldGenerator::CHUNK_SIZE;
        let cells = crate::props::PropCells::build(&placed, &*library, crate::props::cells::cell_size_m());
        LoadedChunk {
            ground: engine::render::GpuMesh::new(device, "ground", &b.ground),
            curbs,
            origin,
            placed,
            cells,
            cells_dirty: false,
            crates: b.crates,
            ladders,
            trees,
            pois: b.pois,
            colliders,
        }
    }

    /// The ground collider (with subway holes) and the subway convex sets that belong to `coord`.
    fn base_colliders(
        &self,
        physics: &mut PhysicsWorld,
        coord: IVec2,
        heights: &[f32],
    ) -> Vec<ColliderHandle> {
        // Subway shafts leave holes in the ground collider (same cells as the render cut).
        let mut colliders = vec![match self.world_gen.chunk_subway_holes(coord) {
            Some(holes) => physics.add_ground_chunk_with_holes_deferred(coord, heights, &holes),
            None => physics.add_ground_chunk_deferred(coord, heights),
        }];
        // Subway station walls, floors, ramps and the train, then the tunnels (R46b): one convex set
        // each, kept by the chunk of its centre. Open platform ends (tunnel mouths) have no rubble plug.
        let stations = self.world_gen.subway_stations();
        let tunnels = subway_tunnels(&stations);
        let sets = stations
            .iter()
            .flat_map(|st| station_colliders_open(st, open_ends_for(st, &stations)))
            .chain(stations.iter().flat_map(|st| wall_colliders(st, open_ends_for(st, &stations))))
            .chain(stations.iter().flat_map(pillar_colliders))
            .chain(tunnels.iter().flat_map(tunnel_colliders));
        for set in sets {
            if set_chunk(&set) == coord {
                let h = physics.add_static_tagged_deferred(&[set], Vec3::ZERO, 0.0, 1.0, SUBWAY_TAG);
                if h != ColliderHandle::invalid() {
                    colliders.push(h);
                }
            }
        }
        colliders
    }

    /// Every model on the chunk: props, POI buildings, crates and the camp itself.
    fn chunk_models<'a>(
        &self,
        b: &'a Built,
        camp_model: &'a str,
    ) -> Vec<(&'a str, Vec3, f32, f32, bool)> {
        // (model, position, yaw, scale, is a building)
        let mut models: Vec<(&str, Vec3, f32, f32, bool)> = b
            .props
            .iter()
            .map(|p| (p.model.as_str(), p.position, p.yaw, p.scale, false))
            .collect();
        models.extend(b.pois.iter().map(|p| (p.building_id.as_str(), p.position, p.yaw, 1.0, true)));
        let site = self.world_gen.settlements().first().cloned();
        models.extend(b.crates.iter().filter_map(|c| {
            crate::crates::crate_model(c).map(|m| (m, c.position, c.yaw, 1.0, false))
        }));
        if let (true, Some(site)) = (b.coord == self.camp_chunk, site.as_ref()) {
            models.push((camp_model, site.center, site.yaw, 1.0, true));
        }
        models
    }

    /// Draws every model and collects the placed props, ladders, trees and static prop shapes.
    #[allow(clippy::too_many_arguments)]
    fn place_models<'a>(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        physics: &mut PhysicsWorld,
        coord: IVec2,
        props: &[PropInstance],
        models: Vec<(&'a str, Vec3, f32, f32, bool)>,
        placed: &mut Vec<Placed>,
        ladders: &mut Vec<game::LadderRail>,
        trees: &mut Vec<TreeSlot>,
        static_props: &mut Vec<(&'a str, Vec3, f32, f32)>,
    ) {
        for (i, (id, position, yaw, scale, building)) in models.into_iter().enumerate() {
            // Props come first in `models`, so i is the prop index for them.
            // `PropInstance::is_tree` checks `tree*` / `pine_*`; cacti (`cactus_*`) stay non-tree
            // static props and receive compound colliders like rocks.
            let tree = i < props.len() && props[i].is_tree();
            if tree && self.felled.contains(&(coord, i)) {
                continue;
            }
            if building && let Some(m) = pack.find(id) {
                let matrix = glam::Mat4::from_translation(position)
                    * glam::Mat4::from_rotation_y(yaw)
                    * glam::Mat4::from_scale(Vec3::splat(scale));
                ladders.extend(game::ladders_from_markers(&m.markers, matrix));
            }
            let mut placed_at = None;
            // Big damage set pieces (fallen section, leaning tower) use the tower LOD distances,
            // not the small-prop ones, so their full model shows from the street.
            let set_piece_lod0 = id
                .starts_with("tw_")
                .then(|| self.world_gen.metro_world().map(|m| m.config.towers.lod0_distance))
                .flatten();
            let slot = match set_piece_lod0 {
                Some(lod0) => library.get_tower(
                    device,
                    pack,
                    id,
                    lod0,
                    crate::metro_render::parts::tower_load_ring_range(),
                ),
                None => library.get(device, pack, id, building),
            };
            if let Some(slot) = slot {
                placed_at = Some(placed.len());
                placed.push(library.place(slot, position, yaw, scale));
            }
            if tree {
                let shapes = self.shapes_of(pack, id).clone();
                let collider = if !shapes.is_empty() {
                    Some(physics.add_static_deferred(&shapes, position, yaw, scale))
                } else {
                    None
                };
                trees.push(TreeSlot {
                    index: i,
                    model: id.to_string(),
                    position,
                    yaw,
                    scale,
                    placed: placed_at,
                    collider,
                });
            } else {
                self.shapes_of(pack, id);
                static_props.push((id, position, yaw, scale));
            }
        }
    }

    /// One compound collider for every non-tree static prop.
    fn add_static_prop_collider(
        &self,
        physics: &mut PhysicsWorld,
        static_props: &[(&str, Vec3, f32, f32)],
        colliders: &mut Vec<ColliderHandle>,
    ) {
        if !static_props.is_empty() {
            let h = physics.add_static_compound_deferred(static_props.iter().filter_map(
                |&(id, pos, yaw, scale)| {
                    self.shapes
                        .get(id)
                        .filter(|s| !s.is_empty())
                        .map(|s| (s.as_slice(), pos, yaw, scale))
                },
            ));
            if h != ColliderHandle::invalid() {
                colliders.push(h);
            }
        }
    }
}
