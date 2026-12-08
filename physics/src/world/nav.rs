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
    ///
    /// Only colliders whose broad-phase AABB overlaps the box are visited (a full collider walk
    /// cost 25-45 ms per nav tile in dense scenes). Caller must keep the broad-phase updated
    /// (`update_broad_phase`) before gathering, as every other scene query already requires.
    pub fn collect_static_nav_shapes(
        &self,
        min_x: f32,
        min_z: f32,
        max_x: f32,
        max_z: f32,
        skip_handles: &std::collections::HashSet<ColliderHandle>,
    ) -> Vec<StaticNavShape> {
        // Vertical extent is irrelevant here: the old walk only compared XZ against the
        // collider AABB, so the query box is unbounded vertically.
        let query_aabb = Aabb::new(
            Vector::new(min_x, f32::NEG_INFINITY, min_z),
            Vector::new(max_x, f32::INFINITY, max_z),
        );
        let groups = InteractionGroups::none()
            .with_memberships(GROUP_CHARACTER)
            .with_filter(GROUP_WORLD);
        let mut out = Vec::new();
        for (handle, col) in self
            .raw
            .query_pipeline_with_filter(QueryFilter::default().groups(groups))
            .intersect_aabb_conservative(query_aabb)
        {
            if skip_handles.contains(&handle) {
                continue;
            }
            if !col.collision_groups().memberships.contains(GROUP_WORLD) {
                continue;
            }
            // The broad-phase AABB can be conservative/stale; keep the exact XZ test.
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// The pre-optimization implementation: walk every collider in the world.
    fn all_collider_walk(
        world: &PhysicsWorld,
        min_x: f32,
        min_z: f32,
        max_x: f32,
        max_z: f32,
        skip_handles: &HashSet<ColliderHandle>,
    ) -> Vec<StaticNavShape> {
        let mut out = Vec::new();
        for (handle, col) in world.raw.colliders.iter() {
            if skip_handles.contains(&handle) {
                continue;
            }
            if !col.collision_groups().memberships.contains(GROUP_WORLD) {
                continue;
            }
            let aabb = col.compute_aabb();
            if aabb.maxs.x < min_x
                || aabb.mins.x > max_x
                || aabb.maxs.z < min_z
                || aabb.mins.z > max_z
            {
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

    fn canonical(shapes: &[StaticNavShape]) -> Vec<String> {
        let mut v: Vec<String> = shapes
            .iter()
            .map(|s| format!("{:?}|{:?}|{}", s.vertices, s.triangles, s.walkable_surface))
            .collect();
        v.sort();
        v
    }

    fn unit_box() -> Vec<[f32; 3]> {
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

    fn test_world() -> (PhysicsWorld, ColliderHandle) {
        let mut world = PhysicsWorld::new();
        world.add_ground_chunk(IVec2::ZERO, &vec![0.0; CHUNK_SAMPLES * CHUNK_SAMPLES]);
        let pts = unit_box();
        // Inside the query box.
        let inside =
            world.add_static_deferred(std::slice::from_ref(&pts), Vec3::new(5.0, 0.0, 5.0), 0.0, 1.0);
        // Straddling the query box edge.
        world.add_static_deferred(std::slice::from_ref(&pts), Vec3::new(24.0, 0.0, 12.0), 0.5, 1.0);
        // Outside (east) and outside (north).
        world.add_static_deferred(std::slice::from_ref(&pts), Vec3::new(40.0, 0.0, 5.0), 0.0, 1.0);
        world.add_static_deferred(&[pts], Vec3::new(5.0, 0.0, 40.0), 0.0, 1.0);
        world.update_broad_phase();
        (world, inside)
    }

    #[test]
    fn nav_aabb_query_matches_all_collider_walk() {
        let (world, inside) = test_world();
        let (min_x, min_z, max_x, max_z) = (0.0, 0.0, 24.0, 24.0);

        let mut skip = HashSet::new();
        let queried = world.collect_static_nav_shapes(min_x, min_z, max_x, max_z, &skip);
        let walked = all_collider_walk(&world, min_x, min_z, max_x, max_z, &skip);
        assert!(!queried.is_empty(), "the test box must produce nav shapes");
        assert_eq!(canonical(&queried), canonical(&walked));

        skip.insert(inside);
        let queried = world.collect_static_nav_shapes(min_x, min_z, max_x, max_z, &skip);
        let walked = all_collider_walk(&world, min_x, min_z, max_x, max_z, &skip);
        assert_eq!(canonical(&queried), canonical(&walked));
        assert!(
            !queried.iter().any(|s| s.vertices.iter().any(|v| (v[0] - 4.0).abs() < 0.01)),
            "the skipped collider's geometry must not be collected"
        );
    }

    /// Bench-style timing report (no hard assert): a dense world is walked both ways.
    #[test]
    fn nav_aabb_query_timing() {
        let mut world = PhysicsWorld::new();
        let pts = unit_box();
        for i in 0..2000 {
            let x = (i % 50) as f32 * 4.0;
            let z = (i / 50) as f32 * 4.0;
            world.add_static_deferred(std::slice::from_ref(&pts), Vec3::new(x, 0.0, z), 0.0, 1.0);
        }
        world.update_broad_phase();
        let skip = HashSet::new();

        let t0 = std::time::Instant::now();
        let walked = all_collider_walk(&world, 0.0, 0.0, 26.0, 26.0, &skip);
        let old_ms = t0.elapsed().as_secs_f64() * 1000.0;

        let t1 = std::time::Instant::now();
        let queried = world.collect_static_nav_shapes(0.0, 0.0, 26.0, 26.0, &skip);
        let new_ms = t1.elapsed().as_secs_f64() * 1000.0;

        assert_eq!(canonical(&walked), canonical(&queried));
        println!(
            "nav gather colliders (2000 total, {} near): all-collider walk {old_ms:.3} ms -> aabb query {new_ms:.3} ms",
            walked.len()
        );
    }
}
