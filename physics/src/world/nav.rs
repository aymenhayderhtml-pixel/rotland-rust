use super::*;

/// Static world shape extracted directly from `PhysicsWorld` for navmesh rasterization (R48 lesson: single source of truth).
#[derive(Clone, Debug)]
pub struct StaticNavShape {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub walkable_surface: bool,
}

impl PhysicsWorld {
    /// Collects all non-heightfield static colliders overlapping `[min_x..max_x, min_z..max_z]`,
    /// omitting handles in `skip_handles` (such as closed unboarded door leaves that companions can open).
    pub fn collect_static_nav_shapes(
        &self,
        min_x: f32,
        min_z: f32,
        max_x: f32,
        max_z: f32,
        skip_handles: &std::collections::HashSet<ColliderHandle>,
    ) -> Vec<StaticNavShape> {
        let mut out = Vec::new();
        for (handle, col) in self.raw.colliders.iter() {
            if skip_handles.contains(&handle) {
                continue;
            }
            if !col.collision_groups().memberships.contains(GROUP_WORLD) {
                continue;
            }
            let aabb = col.compute_aabb();
            if aabb.maxs.x < min_x || aabb.mins.x > max_x || aabb.maxs.z < min_z || aabb.mins.z > max_z {
                continue;
            }
            let base_pose = *col.position();
            if let Some(compound) = col.shape().as_compound() {
                for (sub_pose, sub_shape) in compound.shapes() {
                    push_nav_subshape(base_pose * *sub_pose, sub_shape.as_ref(), &mut out);
                }
            } else {
                push_nav_subshape(base_pose, col.shape(), &mut out);
            }
        }
        out
    }
}

fn push_nav_subshape(pose: Pose, shape: &dyn Shape, out: &mut Vec<StaticNavShape>) {
    if shape.as_heightfield().is_some() {
        return;
    }
    let (local_verts, tris) = if let Some(poly) = shape.as_convex_polyhedron() {
        poly.to_trimesh()
    } else if let Some(cuboid) = shape.as_cuboid() {
        cuboid.to_trimesh()
    } else {
        return;
    };
    if local_verts.is_empty() || tris.is_empty() {
        return;
    }

    let local_aabb = shape.compute_local_aabb();
    let ext = local_aabb.extents();
    // Flat floor/bridge/dock/step slabs are thin vertically and wide horizontally; ramps have tilted top triangles.
    // new: DECISIONS 2026-12-06
    let flat_slab = ext.y <= 0.55 && ext.x.min(ext.z) >= 0.70 && ext.x.max(ext.z) >= 1.1;
    let world_verts: Vec<[f32; 3]> = local_verts
        .into_iter()
        .map(|v| {
            let w = pose * v;
            [w.x, w.y, w.z]
        })
        .collect();
    let has_ramp = ext.x.min(ext.z) >= 0.70
        && tris.iter().any(|&[a, b, c]| {
            let v0 = Vec3::from_array(world_verts[a as usize]);
            let v1 = Vec3::from_array(world_verts[b as usize]);
            let v2 = Vec3::from_array(world_verts[c as usize]);
            let ny = (v1 - v0).cross(v2 - v0).normalize_or_zero().y;
            ny > 0.68 && ny < 0.96
        });

    out.push(StaticNavShape {
        vertices: world_verts,
        triangles: tris,
        walkable_surface: flat_slab || has_ramp,
    });
}
