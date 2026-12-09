//! Mine colliders (MINE-2B): a block is solid (walls, floor, ceiling for the player, zombies,
//! bullets and flashlight rays) while the player is within `solidRangeM` of it. It is removed only
//! beyond `solidRangeM + solidOffExtraM`, so a block does not flicker at the edge of the range.

use glam::Vec3;
use physics::PhysicsWorld;

use super::{dist_to_box, MineWorld};

/// What to do with a block's collider this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolidAction {
    Add,
    Remove,
    Keep,
}

/// Adds the collider once the distance is within `on_m`; removes it only beyond `off_m`.
pub fn solid_action(has_collider: bool, dist: f32, on_m: f32, off_m: f32) -> SolidAction {
    match (has_collider, dist <= on_m, dist > off_m) {
        (false, true, _) => SolidAction::Add,
        (true, _, true) => SolidAction::Remove,
        _ => SolidAction::Keep,
    }
}

impl MineWorld {
    /// Adds and removes the block colliders around `player` (one broad-phase refresh when anything
    /// changed).
    pub fn sync_solid(&mut self, physics: &mut PhysicsWorld, player: Vec3) {
        let on = self.inside().def.solid.range_m;
        let off = on + self.inside().def.solid.off_extra_m;
        let mut changed = false;
        for block in self.blocks_mut() {
            let dist = dist_to_box(player, block.bounds);
            match solid_action(block.handle.is_some(), dist, on, off) {
                SolidAction::Add => {
                    let pos = block.collider_pos.clone();
                    let tris = block.collider_tris.clone();
                    block.handle = Some(physics.add_static_trimesh_deferred(pos, tris));
                    changed = true;
                }
                SolidAction::Remove => {
                    if let Some(handle) = block.handle.take() {
                        physics.remove_deferred(handle);
                    }
                    changed = true;
                }
                SolidAction::Keep => {}
            }
        }
        // MINE-4C: the furniture's colliders follow the same rule.
        changed |= self.props.sync_solid(physics, player, on, off);
        if changed {
            physics.update_broad_phase();
        }
    }

    /// The floor under `at` (the first solid surface straight down, within `floorRayM`), or None.
    pub fn floor_under(&self, physics: &PhysicsWorld, at: Vec3) -> Option<f32> {
        physics
            .raycast(at, Vec3::NEG_Y, self.game().floor_ray_m)
            .map(|hit| hit.point.y)
    }
}
