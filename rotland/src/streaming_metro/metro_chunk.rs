use glam::{IVec2, Vec3};
use physics::{ColliderHandle, PhysicsWorld};

use crate::metro_render::{
    curb_mesh::curb_chunk_mesh,
    hulls::{aabb_points, tower_bases, tower_hulls_with_climb},
    near::{place_chunk_towers, tower_chunk},
    parts::tower_parts_for_index,
};
use crate::props::{Placed, PropLibrary};

use crate::streaming::Streamer;

impl Streamer {
    /// New Halden: instanced tower parts (`placed`), raised curbs, and colliders (walk-in base + upper box).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn load_metro_chunk(
        &mut self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
        physics: &mut PhysicsWorld,
        coord: IVec2,
        placed: &mut Vec<Placed>,
        colliders: &mut Vec<ColliderHandle>,
        ladders: &mut Vec<game::LadderRail>,
    ) -> Option<engine::render::GpuMesh> {
        // R46a-07: the pavement is open over the stair shafts (same cells as the terrain cut).
        let shaft_holes = self.world_gen.chunk_subway_holes(coord);
        let metro_data = self.world_gen.metro_world().map(|m| {
            let ground_y = m.layout.site.ground_y;
            let styles = world::metro::default_styles();
            let curbs = curb_chunk_mesh(device, &m.layout, &m.look, coord, shaft_holes.as_deref());
            let tower_placed = place_chunk_towers(device, pack, library, m, coord, styles);
            let bases = tower_bases(&m.towers, coord, ground_y, &m.damage);
            let climb_plans = world::metro::climb_towers(m);
            let hulls = tower_hulls_with_climb(&m.towers, coord, ground_y, styles, &m.damage, &climb_plans);
            let mut fe_parts = Vec::new();
            for idx in world::metro::fire_escape_towers(m) {
                if m.towers.get(idx).is_some_and(|t| tower_chunk(t.pos) == coord) {
                    fe_parts.extend(tower_parts_for_index(
                        &m.towers,
                        idx,
                        ground_y,
                        styles,
                        &m.config,
                        &m.damage,
                    ));
                }
            }
            (curbs, tower_placed, bases, hulls, fe_parts)
        });
        let (curbs, tower_placed, bases, hulls, fe_parts) = metro_data?;
        placed.extend(tower_placed);
        for (id, _, _) in &bases {
            self.shapes_of(pack, id);
        }
        for part in &fe_parts {
            if matches!(part.kind, world::metro::PartKind::Base | world::metro::PartKind::Crown)
                && let Some(model) = pack.find(&part.model)
                && !model.markers.is_empty()
            {
                let matrix = glam::Mat4::from_translation(part.pos) * glam::Mat4::from_rotation_y(part.yaw);
                ladders.extend(game::ladders_from_markers(&model.markers, matrix));
            }
            if part.kind != world::metro::PartKind::Base {
                self.shapes_of(pack, &part.model);
            }
        }
        let (climb_ladders, climb_boxes) = self.world_gen.metro_climb_extras(coord);
        for cl in climb_ladders {
            ladders.push(game::LadderRail::new(cl.foot, cl.deck, cl.id));
        }
        type BoxShapeEntry = (Vec<Vec<[f32; 3]>>, Vec3, f32);
        let climb_box_shapes: Vec<BoxShapeEntry> = climb_boxes
            .into_iter()
            .map(|b| (vec![aabb_points(-b.half, b.half)], b.centre, b.yaw))
            .collect();

        let base_items = bases.iter().filter_map(|(id, pos, yaw)| {
            self.shapes
                .get(id.as_str())
                .filter(|s| !s.is_empty())
                .map(|s| (s.as_slice(), *pos, *yaw, 1.0))
        });
        let hull_items = hulls
            .iter()
            .map(|(p, yaw, pts)| (std::slice::from_ref(pts), *p, *yaw, 1.0));
        let fe_items = fe_parts
            .iter()
            .filter(|p| p.kind != world::metro::PartKind::Base)
            .filter_map(|p| {
                self.shapes
                    .get(p.model.as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| (s.as_slice(), p.pos, p.yaw, 1.0))
            });
        let climb_box_items = climb_box_shapes
            .iter()
            .map(|(shapes, centre, yaw)| (shapes.as_slice(), *centre, *yaw, 1.0));

        let h = physics.add_static_compound_deferred(
            base_items
                .chain(hull_items)
                .chain(fe_items)
                .chain(climb_box_items),
        );
        if h != ColliderHandle::invalid() {
            colliders.push(h);
        }
        curbs
    }
}
