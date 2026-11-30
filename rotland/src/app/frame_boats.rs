//! Rowing boats each frame. They float at the water line and move with the rower's controls
//! (nobody rows yet: R49-06b adds the rider). Quiet: no noise is made.

use super::state::{ActorsState, WorldState};

/// Steps every boat with zero controls. No lake in the world: nothing to do.
pub(super) fn step_boats(dt: f32, world: &WorldState, actors: &mut ActorsState) {
    let Some(lake) = world.world_gen.as_ref().and_then(|g| g.lake()) else {
        return;
    };
    // The motor boat is found once the player comes near it (R50-06a)
    if let Some(boats) = actors.boats.as_mut() {
        boats.update_found(glam::Vec2::new(actors.player.x, actors.player.z));
    }
    // While the player rows, boat_ride steps that boat with the rower's controls
    if actors.riding.boat_id().is_some() {
        return;
    }
    if let Some(boats) = actors.boats.as_mut() {
        boats.step(dt, lake, &[]);
    }
}
