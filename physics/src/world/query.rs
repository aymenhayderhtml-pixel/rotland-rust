use super::*;

impl PhysicsWorld {
    /// Remove a collider by handle. Returns true if removed, false if handle was invalid.
    pub fn remove(&mut self, handle: ColliderHandle) -> bool {
        let removed = self.remove_deferred(handle);
        if removed {
            self.update_broad_phase();
        }
        removed
    }

    /// Remove a collider by handle without refreshing the broad-phase yet.
    /// Caller must call `update_broad_phase()` before running queries.
    pub fn remove_deferred(&mut self, handle: ColliderHandle) -> bool {
        if handle == ColliderHandle::invalid() {
            return false;
        }
        self.raw.remove_collider(handle).is_some()
    }

    /// Number of active colliders in the physics world.
    pub fn collider_count(&self) -> usize {
        self.raw.colliders.len()
    }

    /// True if there are no colliders in the world.
    pub fn is_empty(&self) -> bool {
        self.raw.colliders.is_empty()
    }

    /// Cast a ray down from above to find the ground height at (x, z).
    pub fn ground_height(&self, x: f32, z: f32) -> Option<f32> {
        let origin = Vec3::new(x, 1000.0, z);
        let dir = Vec3::NEG_Y;
        let hit = self.raycast(origin, dir, 2000.0)?;
        Some(hit.point.y)
    }

    /// General raycast against static world geometry.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_distance: f32) -> Option<Hit> {
        self.raycast_except(origin, dir, max_distance, 0)
    }

    /// Raycast that ignores colliders added with this tag (0 ignores nothing).
    pub fn raycast_except(&self, origin: Vec3, dir: Vec3, max_distance: f32, skip_tag: u128) -> Option<Hit> {
        let ray = Ray::new(
            Vector::new(origin.x, origin.y, origin.z),
            Vector::new(dir.x, dir.y, dir.z),
        );
        let filter = QueryFilter::default().groups(
            InteractionGroups::none()
                .with_memberships(GROUP_CHARACTER | GROUP_WORLD)
                .with_filter(GROUP_WORLD),
        );
        let skip = |_: ColliderHandle, c: &Collider| c.user_data != skip_tag;
        let filter = if skip_tag == 0 { filter } else { filter.predicate(&skip) };

        let (handle, intersection) =
            self.raw
                .query_pipeline_with_filter(filter)
                .cast_ray_and_get_normal(&ray, max_distance, true)?;

        let toi = intersection.time_of_impact;
        let hit_point = origin + dir * toi;
        let hit_normal = Vec3::new(
            intersection.normal.x,
            intersection.normal.y,
            intersection.normal.z,
        );

        let _ = handle;
        Some(Hit {
            point: hit_point,
            normal: hit_normal.normalize_or_zero(),
            distance: toi,
        })
    }
}
