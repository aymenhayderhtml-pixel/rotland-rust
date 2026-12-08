//! Falling tree animation updates for the camp frame.

use super::super::state::WorldState;
use glam::{Mat4, Vec3};

pub(super) fn update_falling_trees(world: &mut WorldState, dt: f32) {
    // Felled trees tip over away from the player, then vanish
    for f in world.trees.update(dt) {
        if let (Some((coord, slot)), Some(st)) = (world.falling.get(&f.id), world.streamer.as_mut())
            && let Some(ch) = st.chunks.get_mut(coord)
        {
            if let Some(pl) = slot.placed.and_then(|i| ch.placed.get_mut(i)) {
                let scale = if f.finished { 0.0001 } else { slot.scale };
                let axis = Vec3::Y.cross(f.fall_dir).normalize_or(Vec3::X);
                pl.matrix = Mat4::from_translation(slot.position)
                    * Mat4::from_axis_angle(axis, f.tilt_angle)
                    * Mat4::from_rotation_y(slot.yaw)
                    * Mat4::from_scale(Vec3::splat(scale));
            }
            // The placed list changed: the chunk's view-culling cells are rebuilt on the next stream update.
            ch.cells_dirty = true;
        }
        if f.finished {
            world.falling.remove(&f.id);
        }
    }
}
