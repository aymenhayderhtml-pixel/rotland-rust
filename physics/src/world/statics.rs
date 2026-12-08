use super::*;

impl PhysicsWorld {
    /// Add a placed static model (props, rocks, trees, buildings) with convex colliders.
    ///
    /// If there are multiple convex shapes, they are combined into a single compound collider.
    /// Returns the handle of the created collider, or an invalid handle if no colliders exist.
    pub fn add_static(
        &mut self,
        colliders: &[Vec<[f32; 3]>],
        position: Vec3,
        yaw: f32,
        scale: f32,
    ) -> ColliderHandle {
        self.add_static_tagged(colliders, position, yaw, scale, 0)
    }

    /// Like `add_static`, without refreshing the broad-phase yet.
    pub fn add_static_deferred(
        &mut self,
        colliders: &[Vec<[f32; 3]>],
        position: Vec3,
        yaw: f32,
        scale: f32,
    ) -> ColliderHandle {
        self.add_static_tagged_deferred(colliders, position, yaw, scale, 0)
    }

    /// Like `add_static`, with a tag (non-zero) that `raycast_except` can skip: a parked car's box
    /// must not be seen by that same car's wheel rays.
    pub fn add_static_tagged(
        &mut self,
        colliders: &[Vec<[f32; 3]>],
        position: Vec3,
        yaw: f32,
        scale: f32,
        tag: u128,
    ) -> ColliderHandle {
        let handle = self.add_static_tagged_deferred(colliders, position, yaw, scale, tag);
        if handle != ColliderHandle::invalid() {
            self.update_broad_phase();
        }
        handle
    }

    /// A static triangle mesh (mine cave rock) with the ground's collision groups. Returns an invalid
    /// handle when the mesh is not valid. Caller must call `update_broad_phase()` before running queries.
    pub fn add_static_trimesh_deferred(
        &mut self,
        vertices: Vec<[f32; 3]>,
        indices: Vec<[u32; 3]>,
    ) -> ColliderHandle {
        let points: Vec<Vector> = vertices.into_iter().map(|v| Vector::new(v[0], v[1], v[2])).collect();
        let Ok(shape) = SharedShape::trimesh(points, indices) else {
            return ColliderHandle::invalid();
        };
        let collider = ColliderBuilder::new(shape).collision_groups(world_collision_groups()).build();
        self.raw.insert_collider(collider, None)
    }

    /// Like `add_static_tagged`, without refreshing the broad-phase yet.
    /// Caller must call `update_broad_phase()` before running queries.
    pub fn add_static_tagged_deferred(
        &mut self,
        colliders: &[Vec<[f32; 3]>],
        position: Vec3,
        yaw: f32,
        scale: f32,
        tag: u128,
    ) -> ColliderHandle {
        if colliders.is_empty() {
            return ColliderHandle::invalid();
        }

        let mut parts = Vec::new();
        push_convex_parts(&mut parts, colliders, Pose::IDENTITY, scale);

        if parts.is_empty() {
            return ColliderHandle::invalid();
        }

        let shared_shape = if parts.len() == 1 {
            parts.pop().unwrap().1
        } else {
            SharedShape::compound(parts)
        };

        let collider = ColliderBuilder::new(shared_shape)
            .position(world_pose(position, yaw))
            .collision_groups(world_collision_groups())
            .user_data(tag)
            .build();

        self.raw.insert_collider(collider, None)
    }

    /// Combine multiple placed static models into a single compound collider, without refreshing
    /// the broad-phase yet.
    /// Caller must call `update_broad_phase()` before running queries.
    pub fn add_static_compound_deferred<'a, I>(&mut self, items: I) -> ColliderHandle
    where
        I: IntoIterator<Item = (&'a [Vec<[f32; 3]>], Vec3, f32, f32)>,
    {
        let mut parts = Vec::new();
        for (colliders, position, yaw, scale) in items {
            if colliders.is_empty() {
                continue;
            }
            push_convex_parts(&mut parts, colliders, world_pose(position, yaw), scale);
        }

        if parts.is_empty() {
            return ColliderHandle::invalid();
        }

        let shared_shape = SharedShape::compound(parts);
        let collider = ColliderBuilder::new(shared_shape)
            .collision_groups(world_collision_groups())
            .build();

        self.raw.insert_collider(collider, None)
    }
}
