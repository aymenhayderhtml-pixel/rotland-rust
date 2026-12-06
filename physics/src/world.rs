use glam::{IVec2, Vec3};
use rapier3d::prelude::*;

use crate::types::{Hit, GROUP_CHARACTER, GROUP_WORLD};

/// Dimensions of world chunks, matching `world::WorldGenerator`.
pub const CHUNK_SIZE: f32 = 64.0;
pub const CHUNK_CELL: f32 = 2.0;
pub const CHUNK_SAMPLES: usize = 33;
pub const CHUNK_CELLS: usize = CHUNK_SAMPLES - 1;

mod groups;
mod ground;
mod nav;
mod query;
mod statics;

pub use nav::StaticNavShape;
use groups::{push_convex_parts, world_collision_groups, world_pose};
/// Physics simulation world managing static terrain, static props/buildings, and scene queries.
pub struct PhysicsWorld {
    /// Internal Rapier physics world bundle.
    pub raw: rapier3d::pipeline::PhysicsWorld,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsWorld {
    /// Create a new, empty physics world.
    pub fn new() -> Self {
        Self {
            raw: rapier3d::pipeline::PhysicsWorld::default(),
        }
    }

    /// Refresh broad-phase and narrow-phase structures so queries immediately see changes.
    pub fn update_broad_phase(&mut self) {
        self.raw.detect_collisions(&(), &());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deferred_colliders_match_immediate_after_broad_phase() {
        let mut world = PhysicsWorld::new();
        let heights = vec![2.0_f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
        let ground = world.add_ground_chunk_deferred(IVec2::ZERO, &heights);
        let box_pts = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 0.0, 1.0],
            [-1.0, 0.0, 1.0],
            [-1.0, 3.0, -1.0],
            [1.0, 3.0, -1.0],
            [1.0, 3.0, 1.0],
            [-1.0, 3.0, 1.0],
        ];
        let box_h = world.add_static_deferred(&[box_pts], Vec3::new(10.0, 2.0, 10.0), 0.0, 1.0);
        world.update_broad_phase();

        let h_ground = world.ground_height(4.0, 4.0);
        assert!(h_ground.is_some_and(|y| (y - 2.0).abs() < 1e-3));
        let h_box = world.ground_height(10.0, 10.0);
        assert!(h_box.is_some_and(|y| (y - 5.0).abs() < 1e-3));

        assert!(world.remove_deferred(box_h));
        assert!(world.remove_deferred(ground));
        world.update_broad_phase();
        assert!(world.is_empty());
    }

    #[test]
    fn compound_static_colliders_hit_each_part_and_remove_together() {
        let mut world = PhysicsWorld::new();
        let box_pts = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 0.0, 1.0],
            [-1.0, 0.0, 1.0],
            [-1.0, 3.0, -1.0],
            [1.0, 3.0, -1.0],
            [1.0, 3.0, 1.0],
            [-1.0, 3.0, 1.0],
        ];
        let shapes = [box_pts];
        let items = [
            (shapes.as_slice(), Vec3::new(10.0, 2.0, 10.0), 0.0, 1.0),
            (
                shapes.as_slice(),
                Vec3::new(25.0, 4.0, 15.0),
                std::f32::consts::FRAC_PI_2,
                2.0,
            ),
        ];
        let compound_h = world.add_static_compound_deferred(items);
        assert_ne!(compound_h, ColliderHandle::invalid());
        assert_eq!(world.collider_count(), 1);
        world.update_broad_phase();

        let h1 = world.ground_height(10.0, 10.0);
        assert!(h1.is_some_and(|y| (y - 5.0).abs() < 1e-3));
        let h2 = world.ground_height(25.0, 15.0);
        assert!(h2.is_some_and(|y| (y - 10.0).abs() < 1e-3));
        assert!(world.ground_height(17.0, 12.0).is_none());

        assert!(world.remove_deferred(compound_h));
        world.update_broad_phase();
        assert!(world.is_empty());
    }

    #[test]
    fn static_world_colliders_disable_static_vs_static_filter() {
        let mut world = PhysicsWorld::new();
        let heights = vec![0.0_f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
        let ground = world.add_ground_chunk_deferred(IVec2::ZERO, &heights);
        let box_pts = vec![
            [-1.0, 0.0, -1.0],
            [1.0, 0.0, -1.0],
            [1.0, 0.0, 1.0],
            [-1.0, 0.0, 1.0],
            [-1.0, 1.0, -1.0],
            [1.0, 1.0, -1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
        ];
        let prop = world.add_static_deferred(&[box_pts], Vec3::new(5.0, 0.0, 5.0), 0.0, 1.0);

        for h in [ground, prop] {
            let c = world.raw.colliders.get(h).unwrap();
            assert_eq!(c.collision_groups(), world_collision_groups());
            assert_eq!(c.active_events(), ActiveEvents::empty());
        }
    }
}
